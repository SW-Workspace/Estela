use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
};

use estela_format::tracks::Recording;
use estela_media::recording::{RecordingConfig, RecordingFrame};
use estela_media_ffmpeg::mux::{self, Span};

use crate::{
    compose::{self, Composer, SourceFrame},
    frames::FrameReader,
    recording::{encoder, recorded_time},
    Error, Result,
};

/// The renderer refuses larger canvases.
const EXPORT_BOUNDS: (f64, f64) = (8192.0, 8192.0);
const PROGRESS_STEPS: u64 = 200;
const NANOS_PER_SECOND: f64 = 1e9;

#[derive(Debug)]
pub enum Event {
    /// Fraction of the frames written, from 0 to 1.
    Progress(f64),
    Finished(PathBuf),
    Cancelled,
    Failed(String),
}

/// A running export of an edited recording to a standalone MP4.
pub struct Export {
    cancel: Arc<AtomicBool>,
    pub events: Receiver<Event>,
}

impl Export {
    pub fn start(source: PathBuf, recording: Recording, output: PathBuf) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let (sender, events) = mpsc::channel();
        let flag = Arc::clone(&cancel);
        std::thread::spawn(move || {
            let job = Job {
                source: &source,
                recording: &recording,
                output: &output,
                cancel: &flag,
                sender: &sender,
            };
            let event = match job.run() {
                Ok(()) => Event::Finished(output.clone()),
                Err(Error::Cancelled) => Event::Cancelled,
                Err(error) => Event::Failed(error.to_string()),
            };
            let _ = sender.send(event);
        });
        Self { cancel, events }
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl Drop for Export {
    fn drop(&mut self) {
        self.cancel();
    }
}

struct Job<'a> {
    source: &'a Path,
    recording: &'a Recording,
    output: &'a Path,
    cancel: &'a AtomicBool,
    sender: &'a Sender<Event>,
}

impl Job<'_> {
    fn run(&self) -> Result<()> {
        let workspace = Workspace::create(self.output)?;
        let video = workspace.path.join("video.mp4");
        let span = self.render(&video)?;
        let edit = &self.recording.edit;
        let streams = compose::audio_streams(self.source, self.recording, edit);
        let combined = workspace.path.join("export.mp4");
        mux::export(&video, self.source, &streams, span, &combined)?;
        std::fs::rename(&combined, self.output).or_else(|_| {
            // Renaming fails across file systems, so fall back to copying.
            std::fs::copy(&combined, self.output).map(|_| ())
        })?;
        Ok(())
    }

    fn render(&self, video: &Path) -> Result<Span> {
        let recording = self.recording;
        let (first, last) = frame_range(recording);
        let canvas = compose::canvas((recording.width, recording.height), EXPORT_BOUNDS);
        let config = RecordingConfig {
            width: canvas.0,
            height: canvas.1,
            fps: recording.fps,
        };
        let mut encoder = encoder::prepare(config)?.start(video)?;
        let mut reader = FrameReader::start(self.source, recording, first)?;
        let mut composer = Composer::new();
        let total = (last - first).max(1);
        let report_every = (total / PROGRESS_STEPS).max(1);
        for index in first..last {
            if self.cancel.load(Ordering::Relaxed) {
                return Err(Error::Cancelled);
            }
            let Some(frame) = reader.read_through(index)? else {
                break;
            };
            let source = SourceFrame {
                recording,
                edit: &recording.edit,
                screen: &frame.screen,
                camera: frame.camera.as_deref(),
                time: recorded_time(index, recording.fps),
            };
            let rgba = composer.frame(&source, canvas)?;
            let pts = recorded_time(index - first, recording.fps);
            encoder
                .write(RecordingFrame { rgba: &rgba, pts })
                .map_err(|error| Error::Recording(error.to_string()))?;
            let written = index - first + 1;
            if written % report_every == 0 {
                let _ = self
                    .sender
                    .send(Event::Progress(written as f64 / total as f64));
            }
        }
        encoder
            .finish()
            .map_err(|error| Error::Recording(error.to_string()))?;
        let start = recorded_time(first, recording.fps).0 as f64 / NANOS_PER_SECOND;
        let duration = recorded_time(total, recording.fps).0 as f64 / NANOS_PER_SECOND;
        Ok(Span { start, duration })
    }
}

/// First and one-past-last frame indexes kept by the trim.
fn frame_range(recording: &Recording) -> (u64, u64) {
    let range = recording.edit.range(recording.duration);
    let fps = f64::from(recording.fps);
    let index = |time: estela_model::Time| (time.0 as f64 * fps / NANOS_PER_SECOND).round() as u64;
    let last = index(range.end).clamp(1, recording.frames.max(1));
    let first = index(range.start).min(last - 1);
    (first, last)
}

/// Scratch files written beside the export and removed afterwards.
struct Workspace {
    path: PathBuf,
}

impl Workspace {
    fn create(output: &Path) -> Result<Self> {
        let path = output.with_extension("export-tracks");
        if path.exists() {
            std::fs::remove_dir_all(&path)?;
        }
        std::fs::create_dir_all(&path)?;
        Ok(Self { path })
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use estela_model::{Time, TimeRange};

    use super::*;

    #[test]
    fn trim_selects_whole_frames_inside_the_recording() {
        let mut recording = Recording {
            version: estela_format::tracks::CURRENT_VERSION,
            title: "Trim".into(),
            width: 64,
            height: 48,
            fps: 30,
            frames: 90,
            duration: recorded_time(90, 30),
            cursor_embedded: false,
            zoom_trigger: estela_format::tracks::ZoomTrigger::Clicks,
            events: Vec::new(),
            zooms: Vec::new(),
            camera: None,
            audio: Vec::new(),
            edit: Default::default(),
        };
        assert_eq!(frame_range(&recording), (0, 90));
        recording.edit.trim = Some(TimeRange {
            start: Time(1_000_000_000),
            end: Time(2_000_000_000),
        });
        assert_eq!(frame_range(&recording), (30, 60));
    }
}
