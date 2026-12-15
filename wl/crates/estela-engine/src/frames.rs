use std::path::Path;

use estela_format::tracks::Recording;
use estela_media_ffmpeg::decode::{Decoder, VideoStream};

use crate::Result;

/// One decoded screen frame and the webcam frame recorded with it.
pub(crate) struct DecodedFrame {
    pub index: u64,
    pub screen: Vec<u8>,
    pub camera: Option<Vec<u8>>,
}

/// Decodes the screen and the webcam streams in lockstep.
pub(crate) struct FrameReader {
    screen: Decoder,
    camera: Option<Decoder>,
    last_camera: Option<Vec<u8>>,
    next: u64,
}

impl FrameReader {
    pub(crate) fn start(path: &Path, recording: &Recording, index: u64) -> Result<Self> {
        let seconds = seek_offset(index, recording.fps);
        let size = (recording.width, recording.height);
        let screen = Decoder::start_stream(path, VideoStream::Screen, size, seconds)?;
        let camera = match recording.camera {
            Some(track) => Some(Decoder::start_stream(
                path,
                VideoStream::Camera,
                (track.width, track.height),
                seconds,
            )?),
            None => None,
        };
        Ok(Self {
            screen,
            camera,
            last_camera: None,
            next: index,
        })
    }

    pub(crate) fn next_index(&self) -> u64 {
        self.next
    }

    /// Skips ahead to `target` and returns it, or `None` after the last frame.
    pub(crate) fn read_through(&mut self, target: u64) -> Result<Option<DecodedFrame>> {
        let target = target.max(self.next);
        loop {
            let Some(screen) = self.screen.next_frame()? else {
                return Ok(None);
            };
            self.read_camera()?;
            let index = self.next;
            self.next += 1;
            if index == target {
                return Ok(Some(DecodedFrame {
                    index,
                    screen,
                    camera: self.last_camera.clone(),
                }));
            }
        }
    }

    fn read_camera(&mut self) -> Result<()> {
        let Some(camera) = self.camera.as_mut() else {
            return Ok(());
        };
        // A shorter webcam stream keeps showing its last frame.
        if let Some(frame) = camera.next_frame()? {
            self.last_camera = Some(frame);
        }
        Ok(())
    }
}

fn seek_offset(index: u64, fps: u32) -> f64 {
    // Seeking between frames avoids skipping the target due to timestamp rounding.
    (index as f64 - 0.5).max(0.0) / f64::from(fps)
}
