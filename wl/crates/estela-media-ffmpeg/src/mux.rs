use std::path::Path;

use crate::{runtime, Error, Result};

const EXPORT_AUDIO_BITRATE: &str = "192k";
const EXPORT_AUDIO_CHANNELS: &str = "2";

/// Raw signed 16-bit PCM written beside a recording.
#[derive(Debug, Clone, Copy)]
pub struct PcmTrack<'a> {
    pub path: &'a Path,
    pub channels: u16,
}

/// Joins the screen, optional webcam and PCM audio in one fragmented MP4.
pub fn tracks(
    video: &Path,
    camera: Option<&Path>,
    audio: &[PcmTrack<'_>],
    output: &Path,
    sample_rate: u32,
) -> Result<()> {
    let mut command = runtime::command();
    command
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-n", "-i"])
        .arg(video);
    if let Some(camera) = camera {
        command.arg("-i").arg(camera);
    }
    for track in audio {
        command
            .args(["-f", "s16le", "-ar"])
            .arg(sample_rate.to_string())
            .arg("-ac")
            .arg(track.channels.to_string())
            .arg("-i")
            .arg(track.path);
    }
    command.args(["-map", "0:v:0"]);
    let first_audio = if camera.is_some() {
        command.args(["-map", "1:v:0"]);
        2
    } else {
        1
    };
    for index in 0..audio.len() {
        command
            .arg("-map")
            .arg(format!("{}:a:0", first_audio + index));
    }
    command
        .args(["-c:v", "copy", "-c:a", "aac"])
        .args(["-movflags", "+frag_keyframe+delay_moov+default_base_moof"])
        .args(["-avoid_negative_ts", "disabled", "-f", "mp4"])
        .arg(output);
    let result = command
        .output()
        .map_err(|error| runtime::launch_error(&command, error))?;
    if !result.status.success() {
        return Err(Error::Backend(format!(
            "FFmpeg could not combine the recording tracks: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        )));
    }
    Ok(())
}

/// Seconds of a recording to keep in an export.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    pub start: f64,
    pub duration: f64,
}

/// Writes a shareable MP4 from rendered video and the recording's audio.
pub fn export(
    video: &Path,
    recording: &Path,
    audio_streams: &[usize],
    span: Span,
    output: &Path,
) -> Result<()> {
    let mut command = runtime::command();
    command
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-i"])
        .arg(video);
    if !audio_streams.is_empty() {
        command
            .arg("-ss")
            .arg(format!("{:.6}", span.start))
            .arg("-t")
            .arg(format!("{:.6}", span.duration))
            .arg("-i")
            .arg(recording);
    }
    command.args(["-map", "0:v:0"]);
    if !audio_streams.is_empty() {
        crate::audio_output::select_audio(&mut command, 1, audio_streams);
        // Mixing a mono microphone with stereo system sound must stay stereo.
        command.args([
            "-ac",
            EXPORT_AUDIO_CHANNELS,
            "-c:a",
            "aac",
            "-b:a",
            EXPORT_AUDIO_BITRATE,
        ]);
    }
    command
        .args([
            "-c:v",
            "copy",
            "-shortest",
            "-movflags",
            "+faststart",
            "-f",
            "mp4",
        ])
        .arg(output);
    let result = command
        .output()
        .map_err(|error| runtime::launch_error(&command, error))?;
    if !result.status.success() {
        return Err(Error::Backend(format!(
            "FFmpeg could not write the export: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        )));
    }
    Ok(())
}
