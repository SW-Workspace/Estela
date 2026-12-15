use serde::{Deserialize, Serialize};

use crate::{edit::Visibility, geometry::Point, time::TimeRange};

/// An sRGB color with 8-bit channels.
pub type Rgb = [u8; 3];

const MAX_PADDING: f64 = 0.25;
const MIN_CAMERA_SIZE: f64 = 0.1;
const MAX_CAMERA_SIZE: f64 = 0.6;
const DEFAULT_PADDING: f64 = 0.06;
const DEFAULT_CAMERA_SIZE: f64 = 0.28;
const DEFAULT_CAMERA_CENTER: Point = Point { x: 0.86, y: 0.8 };

/// Gradients designed for Estela backgrounds, from bottom left to top right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Gradient {
    Aurora,
    Nebula,
    Comet,
    Sunrise,
    Tide,
    Lime,
    Amber,
    Mist,
    Midnight,
    Orchid,
    Coral,
    Graphite,
}

impl Gradient {
    pub const ALL: [Self; 12] = [
        Self::Aurora,
        Self::Nebula,
        Self::Comet,
        Self::Sunrise,
        Self::Tide,
        Self::Lime,
        Self::Amber,
        Self::Mist,
        Self::Midnight,
        Self::Orchid,
        Self::Coral,
        Self::Graphite,
    ];

    /// Returns the start, middle and end colors of the gradient.
    pub fn stops(self) -> [Rgb; 3] {
        match self {
            Self::Aurora => [[255, 122, 198], [197, 115, 227], [139, 108, 255]],
            Self::Nebula => [[92, 200, 255], [130, 100, 241], [43, 27, 107]],
            Self::Comet => [[14, 15, 18], [45, 37, 94], [75, 58, 168]],
            Self::Sunrise => [[255, 94, 138], [255, 137, 123], [255, 179, 108]],
            Self::Tide => [[58, 107, 255], [50, 161, 223], [42, 212, 192]],
            Self::Lime => [[60, 203, 127], [131, 223, 117], [198, 243, 107]],
            Self::Amber => [[255, 138, 61], [255, 174, 84], [255, 211, 108]],
            Self::Mist => [[141, 152, 184], [181, 189, 211], [220, 225, 238]],
            Self::Midnight => [[11, 13, 23], [24, 31, 58], [36, 48, 92]],
            Self::Orchid => [[108, 77, 255], [168, 117, 255], [227, 156, 255]],
            Self::Coral => [[255, 179, 108], [255, 143, 108], [255, 108, 108]],
            Self::Graphite => [[23, 24, 28], [41, 42, 48], [58, 59, 68]],
        }
    }

    /// Returns the stable localization key for the gradient name.
    pub fn key(self) -> &'static str {
        match self {
            Self::Aurora => "background-aurora",
            Self::Nebula => "background-nebula",
            Self::Comet => "background-comet",
            Self::Sunrise => "background-sunrise",
            Self::Tide => "background-tide",
            Self::Lime => "background-lime",
            Self::Amber => "background-amber",
            Self::Mist => "background-mist",
            Self::Midnight => "background-midnight",
            Self::Orchid => "background-orchid",
            Self::Coral => "background-coral",
            Self::Graphite => "background-graphite",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Backdrop {
    /// The recording fills the whole canvas without padding.
    Original,
    Gradient(Gradient),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Style {
    pub backdrop: Backdrop,
    /// Space around the recording as a fraction of the shorter canvas side.
    pub padding: f64,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            backdrop: Backdrop::Gradient(Gradient::Aurora),
            padding: DEFAULT_PADDING,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CameraShape {
    Circle,
    Rounded,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraOverlay {
    pub visibility: Visibility,
    /// Overlay center as a fraction of the canvas width and height.
    pub center: Point,
    /// Overlay height as a fraction of the canvas height.
    pub size: f64,
    pub shape: CameraShape,
}

impl Default for CameraOverlay {
    fn default() -> Self {
        Self {
            visibility: Visibility::Visible,
            center: DEFAULT_CAMERA_CENTER,
            size: DEFAULT_CAMERA_SIZE,
            shape: CameraShape::Circle,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Activation {
    Disabled,
    Enabled,
}

impl From<bool> for Activation {
    fn from(value: bool) -> Self {
        if value {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }
}

impl From<Activation> for bool {
    fn from(value: Activation) -> Self {
        value == Activation::Enabled
    }
}

/// Non-destructive editing instructions stored beside the original media.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RecordingEdit {
    pub trim: Option<TimeRange>,
    pub style: Style,
    pub camera: CameraOverlay,
    pub autozoom: Activation,
    pub microphone: Activation,
    pub system_audio: Activation,
}

impl Default for RecordingEdit {
    fn default() -> Self {
        Self {
            trim: None,
            style: Style::default(),
            camera: CameraOverlay::default(),
            autozoom: Activation::Enabled,
            microphone: Activation::Enabled,
            system_audio: Activation::Enabled,
        }
    }
}

impl RecordingEdit {
    /// Clamps values that could come from an older or damaged file.
    pub fn sanitized(mut self, duration: crate::time::Time) -> Self {
        let defaults = Self::default();
        self.style.padding =
            finite_or(self.style.padding, defaults.style.padding).clamp(0.0, MAX_PADDING);
        self.camera.size = finite_or(self.camera.size, defaults.camera.size)
            .clamp(MIN_CAMERA_SIZE, MAX_CAMERA_SIZE);
        self.camera.center.x = finite_or(self.camera.center.x, 0.5).clamp(0.0, 1.0);
        self.camera.center.y = finite_or(self.camera.center.y, 0.5).clamp(0.0, 1.0);
        self.trim = self.trim.and_then(|range| {
            let start = range.start.0.clamp(0, duration.0);
            let end = range.end.0.clamp(0, duration.0);
            (end > start).then_some(TimeRange {
                start: crate::time::Time(start),
                end: crate::time::Time(end),
            })
        });
        self
    }

    /// Returns the kept range, defaulting to the whole recording.
    pub fn range(&self, duration: crate::time::Time) -> TimeRange {
        self.trim.unwrap_or(TimeRange {
            start: crate::time::Time(0),
            end: duration,
        })
    }
}

fn finite_or(value: f64, fallback: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::Time;

    #[test]
    fn sanitizing_clamps_damaged_values_and_drops_empty_trims() {
        let mut edit = RecordingEdit::default();
        edit.style.padding = f64::NAN;
        edit.camera.size = 4.0;
        edit.camera.center = Point { x: -1.0, y: 2.0 };
        edit.trim = Some(TimeRange {
            start: Time(5),
            end: Time(5),
        });
        let edit = edit.sanitized(Time(10));
        assert_eq!(edit.style.padding, DEFAULT_PADDING);
        assert_eq!(edit.camera.size, MAX_CAMERA_SIZE);
        assert_eq!(edit.camera.center, Point { x: 0.0, y: 1.0 });
        assert_eq!(edit.trim, None);
        assert_eq!(edit.range(Time(10)).end, Time(10));
    }

    #[test]
    fn edit_round_trips_through_json() {
        let edit = RecordingEdit {
            style: Style {
                backdrop: Backdrop::Gradient(Gradient::Midnight),
                padding: 0.1,
            },
            ..RecordingEdit::default()
        };
        let json = serde_json::to_string(&edit).unwrap();
        assert_eq!(serde_json::from_str::<RecordingEdit>(&json).unwrap(), edit);
    }
}
