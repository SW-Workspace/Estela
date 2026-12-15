use std::{
    io::Read,
    path::Path,
    process::{Child, Command, Stdio},
};

use crate::{runtime, Error, Result};

const PULSE_BUFFER_MILLIS: &str = "50";
const MIX_LABEL: &str = "[mix]";

pub fn has_audio(path: &Path) -> Result<bool> {
    let mut command = runtime::command();
    command
        .args(["-v", "error", "-nostdin", "-i"])
        .arg(path)
        .args([
            "-map", "0:v:0", "-map", "0:a:0?", "-c", "copy", "-t", "0", "-f", "framecrc", "pipe:1",
        ]);
    let output = command
        .output()
        .map_err(|error| runtime::launch_error(&command, error))?;
    if !output.status.success() {
        return Err(output_error(&output.stderr));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .any(|line| line.starts_with("#media_type ") && line.ends_with(": audio")))
}

/// Selects the audio streams of input `input`, mixing them when there are several.
pub(crate) fn select_audio(command: &mut Command, input: usize, streams: &[usize]) {
    if let [stream] = streams {
        command.arg("-map").arg(format!("{input}:a:{stream}"));
        return;
    }
    let inputs: String = streams
        .iter()
        .map(|stream| format!("[{input}:a:{stream}]"))
        .collect();
    let filter = format!(
        "{inputs}amix=inputs={}:duration=longest:normalize=0{MIX_LABEL}",
        streams.len()
    );
    command
        .arg("-filter_complex")
        .arg(filter)
        .args(["-map", MIX_LABEL]);
}

/// Plays recording audio until dropped.
pub struct AudioOutput {
    player: Child,
    /// FFmpeg process that mixes streams for players that cannot.
    feeder: Option<Child>,
}

impl AudioOutput {
    pub fn pulse(path: &Path, seconds: f64, streams: &[usize]) -> Result<Self> {
        let mut command = runtime::command();
        command
            .args(["-v", "error", "-xerror", "-nostdin", "-re", "-ss"])
            .arg(format!("{seconds:.6}"))
            .arg("-i")
            .arg(path);
        select_audio(&mut command, 0, streams);
        command.args([
            "-f",
            "pulse",
            "-name",
            "Estela",
            "-stream_name",
            "Recording preview",
            "-buffer_duration",
            PULSE_BUFFER_MILLIS,
            "default",
        ]);
        Ok(Self {
            player: spawn(&mut command, Stdio::null())?,
            feeder: None,
        })
    }

    pub fn ffplay(path: &Path, seconds: f64, streams: &[usize]) -> Result<Self> {
        let mut feeder = runtime::command();
        feeder
            .args(["-v", "error", "-nostdin", "-ss"])
            .arg(format!("{seconds:.6}"))
            .arg("-i")
            .arg(path);
        select_audio(&mut feeder, 0, streams);
        feeder
            .args(["-f", "wav", "pipe:1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut feeder = runtime::spawn(&mut feeder)?;
        let audio = feeder
            .stdout
            .take()
            .ok_or_else(|| Error::Backend("Missing audio mixer output".into()))?;
        let mut command = runtime::player_command();
        command.args(["-v", "error", "-nodisp", "-autoexit", "-i", "pipe:0"]);
        Ok(Self {
            player: spawn(&mut command, Stdio::from(audio))?,
            feeder: Some(feeder),
        })
    }

    pub fn check(&mut self) -> Result<()> {
        if self
            .player
            .try_wait()?
            .is_some_and(|status| !status.success())
        {
            let mut details = Vec::new();
            if let Some(mut stderr) = self.player.stderr.take() {
                stderr.read_to_end(&mut details)?;
            }
            return Err(output_error(&details));
        }
        Ok(())
    }
}

impl Drop for AudioOutput {
    fn drop(&mut self) {
        for child in std::iter::once(&mut self.player).chain(self.feeder.as_mut()) {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn spawn(command: &mut Command, input: Stdio) -> Result<Child> {
    command
        .stdin(input)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    runtime::spawn(command)
}

fn output_error(details: &[u8]) -> Error {
    Error::Backend(format!(
        "FFmpeg audio preview failed: {}",
        String::from_utf8_lossy(details).trim()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(streams: &[usize]) -> Vec<String> {
        let mut command = Command::new("ffmpeg");
        select_audio(&mut command, 1, streams);
        command
            .get_args()
            .map(|argument| argument.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn a_single_stream_is_mapped_directly() {
        assert_eq!(arguments(&[1]), ["-map", "1:a:1"]);
    }

    #[test]
    fn several_streams_are_mixed_without_lowering_their_volume() {
        assert_eq!(
            arguments(&[0, 1]),
            [
                "-filter_complex",
                "[1:a:0][1:a:1]amix=inputs=2:duration=longest:normalize=0[mix]",
                "-map",
                "[mix]",
            ]
        );
    }
}
