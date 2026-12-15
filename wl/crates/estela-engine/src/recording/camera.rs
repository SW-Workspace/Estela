use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use estela_capture::camera::Backend;
use estela_format::tracks::CameraTrack as CameraMetadata;
use estela_media::recording::{RecordingConfig, RecordingEncoder, RecordingFrame};
use estela_media_ffmpeg::camera::{Capture, Source};
use estela_model::Time;

use crate::{Error, Result};

/// Webcam frames are stored at this size and cropped later by the overlay.
pub const CAMERA_SIZE: (u32, u32) = (960, 540);
const START_TIMEOUT: Duration = Duration::from_secs(6);
const START_POLL: Duration = Duration::from_millis(20);
const CHANNELS: usize = 4;
const BLANK_LEVEL: u8 = 16;

/// Records one webcam frame for every screen frame so both tracks align.
pub(super) struct CameraTrack {
    capture: Capture,
    encoder: Box<dyn RecordingEncoder>,
    path: PathBuf,
    blank: Vec<u8>,
}

impl CameraTrack {
    pub(super) fn open(id: &str, fps: u32, directory: &Path) -> Result<Self> {
        let input = crate::platform::camera::input(id);
        let source = Source {
            format: match input.backend {
                Backend::Video4Linux => "v4l2",
                Backend::DirectShow => "dshow",
            },
            device: input.device,
        };
        let capture = Capture::start(&source, CAMERA_SIZE, &directory.join("camera.log"))?;
        let capture = wait_for_video(capture)?;
        let config = RecordingConfig {
            width: CAMERA_SIZE.0,
            height: CAMERA_SIZE.1,
            fps,
        };
        let path = directory.join("camera.mp4");
        let encoder = super::encoder::prepare(config)?.start(&path)?;
        let blank_bytes = CAMERA_SIZE.0 as usize * CAMERA_SIZE.1 as usize * CHANNELS;
        Ok(Self {
            capture,
            encoder,
            path,
            blank: vec![BLANK_LEVEL; blank_bytes],
        })
    }

    pub(super) fn write(&mut self, pts: Time) -> Result<()> {
        self.capture.check()?;
        let latest = self.capture.latest();
        let rgba = latest
            .as_deref()
            .map_or(self.blank.as_slice(), Vec::as_slice);
        self.encoder
            .write(RecordingFrame { rgba, pts })
            .map_err(|error| Error::Recording(error.to_string()))
    }

    pub(super) fn finish(self) -> Result<(PathBuf, CameraMetadata)> {
        let Self {
            capture,
            encoder,
            path,
            ..
        } = self;
        drop(capture);
        encoder
            .finish()
            .map_err(|error| Error::Recording(error.to_string()))?;
        let metadata = CameraMetadata {
            width: CAMERA_SIZE.0,
            height: CAMERA_SIZE.1,
        };
        Ok((path, metadata))
    }
}

fn wait_for_video(mut capture: Capture) -> Result<Capture> {
    let started = Instant::now();
    while capture.latest().is_none() {
        capture.check()?;
        if started.elapsed() >= START_TIMEOUT {
            return Err(Error::Recording("The camera did not deliver video".into()));
        }
        std::thread::sleep(START_POLL);
    }
    Ok(capture)
}
