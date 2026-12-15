use std::path::Path;

use estela_format::tracks::{AudioSource, Recording};
use estela_model::{Activation, RecordingEdit, Time, Visibility};
use estela_render::{CameraLayer, Image, Renderer, Scene};

use crate::Result;

mod cpu;
mod resample;

/// Output frames need even sizes for H.264 chroma subsampling.
const SIZE_STEP: f64 = 2.0;

/// The decoded inputs for one output frame.
pub struct SourceFrame<'a> {
    pub recording: &'a Recording,
    pub edit: &'a RecordingEdit,
    pub screen: &'a [u8],
    pub camera: Option<&'a [u8]>,
    pub time: Time,
}

/// Draws edited frames on the GPU, falling back to the CPU without one.
pub struct Composer {
    renderer: Option<Renderer>,
}

impl Composer {
    pub fn new() -> Self {
        let renderer = match Renderer::new() {
            Ok(renderer) => {
                eprintln!("Compositor adapter: {}", renderer.adapter());
                Some(renderer)
            }
            Err(error) => {
                eprintln!("GPU compositor unavailable, using the CPU: {error}");
                None
            }
        };
        Self { renderer }
    }

    pub fn frame(&mut self, frame: &SourceFrame<'_>, canvas: (u32, u32)) -> Result<Vec<u8>> {
        let recording = frame.recording;
        let size = (recording.width, recording.height);
        let autozoom = frame.edit.autozoom == Activation::Enabled;
        let Some(renderer) = self.renderer.as_mut() else {
            return Ok(cpu::compose_frame(
                frame.screen,
                size,
                canvas,
                recording,
                frame.time,
                autozoom,
            ));
        };
        let zooms = if autozoom { &recording.zooms[..] } else { &[] };
        let cursor = (!recording.cursor_embedded)
            .then(|| estela_motion::cursor_path::position(&recording.events, frame.time, size))
            .flatten();
        let scene = Scene {
            canvas,
            screen: Image {
                rgba: frame.screen,
                size,
            },
            view: estela_motion::camera::sample(zooms, &recording.events, frame.time, size),
            cursor,
            style: frame.edit.style,
            camera: camera_layer(frame),
        };
        renderer
            .render(&scene)
            .map_err(|error| crate::Error::Render(error.to_string()))
    }
}

impl Default for Composer {
    fn default() -> Self {
        Self::new()
    }
}

fn camera_layer<'a>(frame: &SourceFrame<'a>) -> Option<CameraLayer<'a>> {
    let track = frame.recording.camera?;
    let rgba = frame.camera?;
    (frame.edit.camera.visibility == Visibility::Visible).then_some(CameraLayer {
        image: Image {
            rgba,
            size: (track.width, track.height),
        },
        overlay: frame.edit.camera,
    })
}

/// Draws a frame at source size on the CPU, without background or webcam.
pub fn cpu_frame(
    original: &[u8],
    size: (u32, u32),
    recording: &Recording,
    time: Time,
    autozoom: bool,
) -> Vec<u8> {
    cpu::compose_frame(original, size, size, recording, time, autozoom)
}

/// Fits a source size inside `bounds`, keeping its aspect ratio and even sizes.
pub fn canvas(source: (u32, u32), bounds: (f64, f64)) -> (u32, u32) {
    let (width, height) = (f64::from(source.0), f64::from(source.1));
    let scale = (bounds.0 / width).min(bounds.1 / height).min(1.0);
    let even = |value: f64| ((value * scale / SIZE_STEP).round() * SIZE_STEP).max(SIZE_STEP) as u32;
    (even(width), even(height))
}

/// Audio stream indexes the edit keeps, in container order.
pub fn audio_streams(path: &Path, recording: &Recording, edit: &RecordingEdit) -> Vec<usize> {
    let legacy_microphone = recording.audio.is_empty()
        && estela_media_ffmpeg::audio_output::has_audio(path).unwrap_or(false);
    let sources = if legacy_microphone {
        vec![AudioSource::Microphone]
    } else {
        recording.audio.clone()
    };
    sources
        .iter()
        .enumerate()
        .filter(|(_, source)| match source {
            AudioSource::Microphone => edit.microphone == Activation::Enabled,
            AudioSource::System => edit.system_audio == Activation::Enabled,
        })
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_keeps_aspect_ratio_with_even_sizes() {
        assert_eq!(canvas((2560, 1440), (960.0, 540.0)), (960, 540));
        assert_eq!(canvas((1366, 767), (8192.0, 8192.0)), (1366, 768));
        assert_eq!(canvas((500, 300), (960.0, 540.0)), (500, 300));
    }
}
