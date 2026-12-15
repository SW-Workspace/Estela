use std::{
    fs::File,
    io::Read,
    path::Path,
    process::{Child, ChildStdout, Stdio},
    sync::{Arc, Mutex},
    thread::JoinHandle,
};

use crate::{runtime, Error, Result};

const CHANNELS: usize = 4;

/// A webcam opened through an FFmpeg input device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// FFmpeg input format, such as `v4l2` or `dshow`.
    pub format: &'static str,
    pub device: String,
}

type Latest = Arc<Mutex<Option<Arc<Vec<u8>>>>>;

/// Reads scaled RGBA webcam frames and keeps only the newest one.
pub struct Capture {
    child: Child,
    latest: Latest,
    reader: Option<JoinHandle<Result<()>>>,
    pub size: (u32, u32),
}

impl Capture {
    pub fn start(source: &Source, size: (u32, u32), log: &Path) -> Result<Self> {
        let mut command = runtime::command();
        command
            .args(["-hide_banner", "-loglevel", "error", "-nostdin"])
            .args(["-f", source.format, "-thread_queue_size", "64", "-i"])
            .arg(&source.device)
            .args(["-an", "-vf"])
            .arg(cover_filter(size))
            .args(["-pix_fmt", "rgba", "-f", "rawvideo", "pipe:1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(File::create(log)?);
        let mut child = runtime::spawn(&mut command)?;
        let output = child
            .stdout
            .take()
            .ok_or_else(|| Error::Backend("Missing camera output".into()))?;
        let latest = Latest::default();
        let frame_bytes = size.0 as usize * size.1 as usize * CHANNELS;
        let shared = Arc::clone(&latest);
        let reader = std::thread::spawn(move || read_frames(output, frame_bytes, &shared));
        Ok(Self {
            child,
            latest,
            reader: Some(reader),
            size,
        })
    }

    pub fn latest(&self) -> Option<Arc<Vec<u8>>> {
        self.latest.lock().ok().and_then(|frame| frame.clone())
    }

    /// Reports a camera that stopped delivering frames.
    pub fn check(&mut self) -> Result<()> {
        if !self.reader.as_ref().is_some_and(JoinHandle::is_finished) {
            return Ok(());
        }
        let result = self.reader.take().map(JoinHandle::join);
        match result {
            Some(Ok(Err(error))) => Err(error),
            Some(Err(_)) => Err(Error::Backend("Camera reader panicked".into())),
            _ => Err(Error::Backend("The camera stopped delivering video".into())),
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

fn read_frames(mut output: ChildStdout, frame_bytes: usize, latest: &Latest) -> Result<()> {
    loop {
        let mut frame = vec![0; frame_bytes];
        output.read_exact(&mut frame)?;
        if let Ok(mut slot) = latest.lock() {
            *slot = Some(Arc::new(frame));
        }
    }
}

/// Fills the requested size without stretching, cropping the long side.
fn cover_filter(size: (u32, u32)) -> String {
    format!(
        "scale={0}:{1}:force_original_aspect_ratio=increase,crop={0}:{1}",
        size.0, size.1
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_filter_crops_after_scaling() {
        assert_eq!(
            cover_filter((960, 540)),
            "scale=960:540:force_original_aspect_ratio=increase,crop=960:540"
        );
    }
}
