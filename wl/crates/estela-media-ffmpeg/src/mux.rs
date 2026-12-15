use std::path::Path;

use crate::{runtime, Error, Result};

/// Raw signed 16-bit PCM written beside a recording.
#[derive(Debug, Clone, Copy)]
pub struct PcmTrack<'a> {
    pub path: &'a Path,
    pub channels: u16,
}

/// Combines the screen, optional camera video and PCM audio in one fragmented MP4.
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
