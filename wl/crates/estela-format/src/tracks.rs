use estela_model::{Event, RecordingEdit, Time, Zoom};
use serde::{Deserialize, Serialize};

pub const CURRENT_VERSION: u32 = 2;
const OLDEST_VERSION: u32 = 1;
const MAX_DIMENSION: u32 = 16384;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recording {
    pub version: u32,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub frames: u64,
    pub duration: Time,
    pub cursor_embedded: bool,
    pub zoom_trigger: ZoomTrigger,
    pub events: Vec<Event>,
    pub zooms: Vec<Zoom>,
    /// Webcam video stored as the second video stream, aligned to every frame.
    #[serde(default)]
    pub camera: Option<CameraTrack>,
    /// Audio sources in the order of the media audio streams.
    #[serde(default)]
    pub audio: Vec<AudioSource>,
    #[serde(default)]
    pub edit: RecordingEdit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CameraTrack {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioSource {
    Microphone,
    System,
}

impl Recording {
    /// Returns the media audio stream index of a source, if it was recorded.
    pub fn audio_stream(&self, source: AudioSource) -> Option<usize> {
        self.audio.iter().position(|candidate| *candidate == source)
    }
}

impl Recording {
    pub fn validate(&self) -> crate::Result<()> {
        if !(OLDEST_VERSION..=CURRENT_VERSION).contains(&self.version)
            || self.width == 0
            || self.height == 0
            || self.width > MAX_DIMENSION
            || self.height > MAX_DIMENSION
            || ![30, 60].contains(&self.fps)
            || self.frames == 0
            || self.duration.0 <= 0
            || self
                .events
                .iter()
                .any(|event| event.t.0 < 0 || event.t > self.duration)
            || self.events.windows(2).any(|pair| pair[0].t > pair[1].t)
        {
            return Err(crate::Error::Invalid("Invalid recording metadata".into()));
        }
        if self.zooms.iter().any(|zoom| {
            zoom.range.start.0 < 0
                || zoom.range.end > self.duration
                || zoom.range.start >= zoom.range.end
                || !zoom.level.is_finite()
                || !(1.0..=3.0).contains(&zoom.level)
        }) {
            return Err(crate::Error::Invalid("Invalid zoom metadata".into()));
        }
        if self.camera.is_some_and(|camera| {
            camera.width == 0
                || camera.height == 0
                || camera.width > MAX_DIMENSION
                || camera.height > MAX_DIMENSION
        }) {
            return Err(crate::Error::Invalid("Invalid camera metadata".into()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoomTrigger {
    Clicks,
    CursorDwell,
    Unavailable,
}
