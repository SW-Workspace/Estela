use std::{
    io::Read,
    path::Path,
    process::{Child, ChildStdout, Stdio},
};

use crate::{Error, Result};

/// Video streams stored in a recording, in container order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoStream {
    Screen,
    Camera,
}

impl VideoStream {
    fn map(self) -> &'static str {
        match self {
            Self::Screen => "0:v:0",
            Self::Camera => "0:v:1",
        }
    }
}

pub struct Decoder {
    child: Child,
    output: ChildStdout,
    pub size: (u32, u32),
}

impl Decoder {
    pub fn start(path: &Path, size: (u32, u32), seconds: f64) -> Result<Self> {
        let filter = format!("scale={}:{}", size.0, size.1);
        Self::start_with_filter(path, VideoStream::Screen, size, seconds, filter)
    }

    pub fn start_native(path: &Path, size: (u32, u32), seconds: f64) -> Result<Self> {
        Self::start_stream(path, VideoStream::Screen, size, seconds)
    }

    /// Decodes one stream at its stored size, starting at `seconds`.
    pub fn start_stream(
        path: &Path,
        stream: VideoStream,
        size: (u32, u32),
        seconds: f64,
    ) -> Result<Self> {
        // Encoders may pad odd source dimensions on the right and bottom.
        let filter = format!("crop={}:{}:0:0:exact=1", size.0, size.1);
        Self::start_with_filter(path, stream, size, seconds, filter)
    }

    fn start_with_filter(
        path: &Path,
        stream: VideoStream,
        size: (u32, u32),
        seconds: f64,
        filter: String,
    ) -> Result<Self> {
        let mut command = crate::runtime::command();
        command
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-nostdin",
                "-ss",
                &format!("{seconds:.6}"),
                "-i",
            ])
            .arg(path)
            .args(["-map", stream.map()])
            .args([
                "-an", "-vf", &filter, "-f", "rawvideo", "-pix_fmt", "rgba", "pipe:1",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = crate::runtime::spawn(&mut command)?;
        let output = child
            .stdout
            .take()
            .ok_or_else(|| Error::Backend("Missing decoder output".into()))?;
        Ok(Self {
            child,
            output,
            size,
        })
    }

    pub fn next_frame(&mut self) -> Result<Option<Vec<u8>>> {
        let mut frame = vec![0; self.size.0 as usize * self.size.1 as usize * 4];
        match self.output.read_exact(&mut frame) {
            Ok(()) => Ok(Some(frame)),
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => {
                if self.child.wait()?.success() {
                    Ok(None)
                } else {
                    Err(Error::Backend("Video decoding failed".into()))
                }
            }
            Err(error) => Err(error.into()),
        }
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
