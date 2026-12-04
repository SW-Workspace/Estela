use std::{
    io::Read,
    path::Path,
    process::{Child, Command, Stdio},
};

use crate::{runtime, Error, Result};

const PULSE_BUFFER_MILLIS: &str = "50";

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

pub struct AudioOutput(Child);

impl AudioOutput {
    pub fn pulse(path: &Path, seconds: f64) -> Result<Self> {
        let mut command = runtime::command();
        command
            .args(["-v", "error", "-xerror", "-nostdin", "-re", "-ss"])
            .arg(format!("{seconds:.6}"))
            .arg("-i")
            .arg(path)
            .args([
                "-map",
                "0:a:0",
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
        Self::spawn(&mut command)
    }

    pub fn ffplay(path: &Path, seconds: f64) -> Result<Self> {
        let mut command = runtime::player_command();
        command
            .args(["-v", "error", "-nodisp", "-autoexit", "-vn", "-ss"])
            .arg(format!("{seconds:.6}"))
            .arg("-i")
            .arg(path);
        Self::spawn(&mut command)
    }

    fn spawn(command: &mut Command) -> Result<Self> {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        Ok(Self(runtime::spawn(command)?))
    }

    pub fn check(&mut self) -> Result<()> {
        if self.0.try_wait()?.is_some_and(|status| !status.success()) {
            let mut details = Vec::new();
            if let Some(mut stderr) = self.0.stderr.take() {
                stderr.read_to_end(&mut details)?;
            }
            return Err(output_error(&details));
        }
        Ok(())
    }
}

impl Drop for AudioOutput {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn output_error(details: &[u8]) -> Error {
    Error::Backend(format!(
        "FFmpeg audio preview failed: {}",
        String::from_utf8_lossy(details).trim()
    ))
}
