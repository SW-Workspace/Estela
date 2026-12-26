use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender, SyncSender, TrySendError},
    time::{Duration, Instant},
};

use estela_format::tracks::Recording;
use estela_model::{RecordingEdit, Zoom};

use crate::{
    compose::{self, Composer, SourceFrame},
    frames::{DecodedFrame, FrameReader},
    recording::recorded_time,
    Result,
};

mod audio;

/// Largest preview frame; the editor maps pointer positions with it.
pub const PREVIEW_BOUNDS: (f64, f64) = (960.0, 540.0);
const IDLE_SLEEP: Duration = Duration::from_millis(15);

#[derive(Debug, Clone)]
pub enum Command {
    Play,
    Pause,
    Seek(f64),
    /// Replaces the edit used to draw frames and pick audio.
    Edit(RecordingEdit),
    /// Replaces the zooms moved or removed in the timeline.
    Zooms(Vec<Zoom>),
    Stop,
}

#[derive(Debug)]
pub enum Event {
    Frame {
        rgba: Vec<u8>,
        size: (u32, u32),
        seconds: f64,
    },
    End,
    AudioFailed(String),
    Failed(String),
}

pub struct Player {
    commands: Sender<Command>,
    pub events: Receiver<Event>,
}

impl Player {
    pub fn open(path: PathBuf, recording: Recording) -> Self {
        let (commands, receiver) = mpsc::channel();
        let (sender, events) = mpsc::sync_channel(2);
        std::thread::spawn(move || {
            if let Err(error) = playback(&path, recording, &receiver, &sender) {
                let _ = sender.send(Event::Failed(error.to_string()));
            }
        });
        Self { commands, events }
    }

    pub fn send(&self, command: Command) {
        let _ = self.commands.send(command);
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Stop);
    }
}

struct Playback<'a> {
    path: &'a Path,
    recording: Recording,
    edit: RecordingEdit,
    reader: FrameReader,
    composer: Composer,
    audio: audio::PreviewAudio,
    current: Option<DecodedFrame>,
    /// A seek moved the reader past the frame on screen.
    stale: bool,
    playing: bool,
    dirty: bool,
    clock: Option<PlaybackClock>,
}

enum Flow {
    Continue,
    Stop,
}

fn playback(
    path: &Path,
    recording: Recording,
    commands: &Receiver<Command>,
    sender: &SyncSender<Event>,
) -> Result<()> {
    let edit = recording.edit;
    let streams = compose::audio_streams(path, &recording, &edit);
    let first = first_frame(&recording, &edit);
    let mut state = Playback {
        path,
        reader: FrameReader::start(path, &recording, first)?,
        recording,
        composer: Composer::new(),
        audio: audio::PreviewAudio::new(streams),
        edit,
        current: None,
        stale: true,
        playing: false,
        dirty: true,
        clock: None,
    };
    loop {
        while let Ok(command) = commands.try_recv() {
            if let Flow::Stop = state.apply(command)? {
                return Ok(());
            }
        }
        state.audio.check(sender);
        if (state.playing || state.dirty) && matches!(state.present(sender)?, Flow::Stop) {
            return Ok(());
        }
        state.wait();
    }
}

impl Playback<'_> {
    fn apply(&mut self, command: Command) -> Result<Flow> {
        match command {
            Command::Stop => return Ok(Flow::Stop),
            Command::Play => {
                if self.reader.next_index() >= self.last_frame() {
                    self.seek(first_frame(&self.recording, &self.edit))?;
                }
                self.playing = true;
            }
            Command::Pause => self.pause(),
            Command::Edit(edit) => {
                let streams = compose::audio_streams(self.path, &self.recording, &edit);
                if self.audio.set_streams(streams) {
                    self.clock = None;
                }
                self.edit = edit;
                self.dirty = true;
            }
            Command::Zooms(zooms) => {
                self.recording.zooms = zooms;
                self.dirty = true;
            }
            Command::Seek(target) => {
                let index = (target * f64::from(self.recording.fps)).round() as u64;
                self.seek(index)?;
            }
        }
        Ok(Flow::Continue)
    }

    fn pause(&mut self) {
        self.playing = false;
        self.clock = None;
        self.audio.stop();
    }

    fn seek(&mut self, index: u64) -> Result<()> {
        self.audio.stop();
        let first = first_frame(&self.recording, &self.edit);
        let index = index.clamp(first, self.last_frame().saturating_sub(1).max(first));
        self.reader = FrameReader::start(self.path, &self.recording, index)?;
        self.stale = true;
        self.dirty = true;
        self.clock = None;
        Ok(())
    }

    /// One past the last frame the trim keeps.
    fn last_frame(&self) -> u64 {
        let end = self.edit.range(self.recording.duration).end;
        let frames = (end.0 as f64 * f64::from(self.recording.fps) / 1e9).ceil() as u64;
        frames.min(self.recording.frames)
    }

    /// Decodes the frame that is due; false once the kept range is over.
    fn advance(&mut self) -> Result<bool> {
        self.stale = false;
        let fps = self.recording.fps;
        let next = self.reader.next_index();
        let target = self
            .clock
            .map_or(next, |clock| clock.frame_at(Instant::now(), fps));
        if target >= self.last_frame() {
            return Ok(false);
        }
        // The last frame stays on screen so later edits can still redraw it.
        let Some(frame) = self.reader.read_through(target)? else {
            return Ok(false);
        };
        self.current = Some(frame);
        Ok(true)
    }

    fn present(&mut self, sender: &SyncSender<Event>) -> Result<Flow> {
        if (self.playing || self.stale) && !self.advance()? {
            self.pause();
            return Ok(send(sender.send(Event::End).is_ok()));
        }
        self.dirty = false;
        let Some(frame) = self.current.as_ref() else {
            return Ok(Flow::Continue);
        };
        let index = frame.index;
        let source = SourceFrame {
            recording: &self.recording,
            edit: &self.edit,
            screen: &frame.screen,
            camera: frame.camera.as_deref(),
            time: recorded_time(index, self.recording.fps),
        };
        let size = compose::canvas(
            (self.recording.width, self.recording.height),
            PREVIEW_BOUNDS,
        );
        let rgba = self.composer.frame(&source, size)?;
        let seconds = index as f64 / f64::from(self.recording.fps);
        if self.playing && self.clock.is_none() {
            self.audio.play(self.path, seconds, sender);
            self.clock = Some(PlaybackClock {
                start: Instant::now(),
                first_frame: index,
            });
        }
        let frame = Event::Frame {
            rgba,
            size,
            seconds,
        };
        let connected = if self.playing {
            !matches!(sender.try_send(frame), Err(TrySendError::Disconnected(_)))
        } else {
            sender.send(frame).is_ok()
        };
        Ok(send(connected))
    }

    fn wait(&self) {
        let Some(clock) = self.clock else {
            std::thread::sleep(IDLE_SLEEP);
            return;
        };
        let deadline = clock.deadline(self.reader.next_index(), self.recording.fps);
        std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
    }
}

fn send(connected: bool) -> Flow {
    if connected {
        Flow::Continue
    } else {
        Flow::Stop
    }
}

fn first_frame(recording: &Recording, edit: &RecordingEdit) -> u64 {
    let start = edit.range(recording.duration).start;
    let index = (start.0 as f64 * f64::from(recording.fps) / 1e9).round() as u64;
    index.min(recording.frames.saturating_sub(1))
}

#[derive(Clone, Copy)]
struct PlaybackClock {
    start: Instant,
    first_frame: u64,
}

impl PlaybackClock {
    fn frame_at(self, now: Instant, fps: u32) -> u64 {
        let elapsed = now.saturating_duration_since(self.start).as_nanos();
        self.first_frame + (elapsed * u128::from(fps) / 1_000_000_000) as u64
    }

    fn deadline(self, index: u64, fps: u32) -> Instant {
        let elapsed = recorded_time(index.saturating_sub(self.first_frame), fps);
        self.start + Duration::from_nanos(elapsed.0 as u64)
    }
}
