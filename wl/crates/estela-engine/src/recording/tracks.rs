use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use estela_capture::microphone::{Input, MICROPHONE_CHANNELS, SAMPLE_RATE, SYSTEM_CHANNELS};
use estela_format::tracks::{AudioSource, Recording};
use estela_media_ffmpeg::mux::{self, PcmTrack};
use estela_model::{Activation, Time};

use super::{
    audio::{AudioTrack, CaptureFn, Startup},
    camera::CameraTrack,
};
use crate::{Error, Result};

/// Optional inputs chosen in the recorder when a take starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TakeOptions {
    pub microphone: Input,
    pub system_audio: Activation,
    /// Webcam ID from [`super::cameras`], when the camera is on.
    pub camera: Option<String>,
}

impl Default for TakeOptions {
    fn default() -> Self {
        Self {
            microphone: Input::Muted,
            system_audio: Activation::Disabled,
            camera: None,
        }
    }
}

/// Camera and audio tracks recorded beside the screen video.
pub(super) struct Tracks {
    microphone: Option<AudioTrack>,
    system: Option<AudioTrack>,
    camera: Option<CameraTrack>,
    // Declared last so open files close before the directory is removed.
    workspace: Option<Workspace>,
}

impl Tracks {
    pub(super) fn open(options: TakeOptions, partial: &Path, fps: u32) -> Result<Self> {
        let mut tracks = Self {
            microphone: None,
            system: None,
            camera: None,
            workspace: None,
        };
        let wants_microphone = options.microphone != Input::Muted;
        let wants_system = options.system_audio == Activation::Enabled;
        if !wants_microphone && !wants_system && options.camera.is_none() {
            return Ok(tracks);
        }
        let workspace = Workspace::create(partial)?;
        let directory = workspace.path.clone();
        tracks.workspace = Some(workspace);
        if let Some(capture) = microphone_capture(options.microphone) {
            tracks.microphone = Some(AudioTrack::open(
                capture,
                MICROPHONE_CHANNELS,
                &directory.join("microphone.pcm"),
                Startup::WaitForSamples,
            )?);
        }
        if wants_system {
            tracks.system = Some(AudioTrack::open(
                system_capture(),
                SYSTEM_CHANNELS,
                &directory.join("system.pcm"),
                Startup::Immediate,
            )?);
        }
        if let Some(id) = options.camera {
            tracks.camera = Some(CameraTrack::open(&id, fps, &directory)?);
        }
        Ok(tracks)
    }

    fn audio(&mut self) -> impl Iterator<Item = &mut AudioTrack> {
        self.microphone.iter_mut().chain(self.system.iter_mut())
    }

    pub(super) fn resume(&mut self, origin: Instant) {
        self.audio().for_each(|track| track.resume(origin));
    }

    pub(super) fn drain(&mut self, paused: bool) -> Result<()> {
        self.audio().try_for_each(|track| track.drain(paused))
    }

    pub(super) fn end_segment(&mut self, frames: u64, fps: u32) -> Result<()> {
        self.audio()
            .try_for_each(|track| track.end_segment(frames, fps))
    }

    pub(super) fn write_frame(&mut self, pts: Time) -> Result<()> {
        match self.camera.as_mut() {
            Some(camera) => camera.write(pts),
            None => Ok(()),
        }
    }

    pub(super) fn stop(&mut self) {
        self.audio().for_each(AudioTrack::stop);
    }

    /// Adds every extra track to the screen media and describes it in metadata.
    pub(super) fn finish(mut self, partial: &Path, recording: &mut Recording) -> Result<()> {
        let Some(mut workspace) = self.workspace.take() else {
            return Ok(());
        };
        let camera = match self.camera.take() {
            Some(camera) => Some(camera.finish()?),
            None => None,
        };
        let mut files = Vec::new();
        for (track, source) in [
            (self.microphone.take(), AudioSource::Microphone),
            (self.system.take(), AudioSource::System),
        ] {
            if let Some(track) = track {
                files.push((track.path().to_owned(), track.channels()));
                recording.audio.push(source);
            }
        }
        let audio: Vec<_> = files
            .iter()
            .map(|(path, channels)| PcmTrack {
                path,
                channels: *channels,
            })
            .collect();
        let output = workspace.path.join("recording.mp4");
        let camera_path = camera.as_ref().map(|(path, _)| path.as_path());
        let result = mux::tracks(partial, camera_path, &audio, &output, SAMPLE_RATE)
            .map_err(Error::from)
            .and_then(|()| Ok(fs::rename(&output, partial)?));
        if let Err(error) = result {
            workspace.keep = true;
            return Err(Error::Recording(format!(
                "{error}. Separate tracks retained at {}",
                workspace.path.display()
            )));
        }
        recording.camera = camera.map(|(_, metadata)| metadata);
        Ok(())
    }
}

fn microphone_capture(input: Input) -> Option<CaptureFn> {
    let target = match input {
        Input::Muted => return None,
        Input::Default => None,
        Input::Device(id) => Some(id),
    };
    Some(Box::new(move |packets, stop| {
        crate::platform::microphone::capture(target.as_deref(), packets, stop)
            .map_err(|error| Error::Recording(error.to_string()))
    }))
}

fn system_capture() -> CaptureFn {
    Box::new(|packets, stop| {
        crate::platform::microphone::capture_system(packets, stop)
            .map_err(|error| Error::Recording(error.to_string()))
    })
}

struct Workspace {
    path: PathBuf,
    keep: bool,
}

impl Workspace {
    fn create(partial: &Path) -> Result<Self> {
        let path = partial.with_extension("tracks");
        fs::create_dir(&path)?;
        Ok(Self { path, keep: false })
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
