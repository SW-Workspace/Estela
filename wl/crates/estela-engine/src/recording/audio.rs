use std::{
    fs::File,
    io::{Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use estela_capture::microphone::{Packet, SAMPLE_BYTES, SAMPLE_RATE};

use crate::{Error, Result};

const START_TIMEOUT: Duration = Duration::from_secs(4);
const TAIL_TIMEOUT: Duration = Duration::from_millis(60);
const PACKET_QUEUE_CAPACITY: usize = 128;

pub(super) type CaptureFn =
    Box<dyn FnOnce(SyncSender<Packet>, &AtomicBool) -> Result<()> + Send + 'static>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Startup {
    /// Microphones deliver samples continuously once they are open.
    WaitForSamples,
    /// Output loopback can stay silent, so missing samples are not an error.
    Immediate,
}

/// Writes timestamped PCM packets aligned to the recording clock.
pub(super) struct AudioTrack {
    packets: Receiver<Packet>,
    worker: Worker,
    pcm: File,
    path: PathBuf,
    channels: u16,
    origin: Instant,
    base: u64,
    written: u64,
}

impl AudioTrack {
    pub(super) fn open(
        capture: CaptureFn,
        channels: u16,
        path: &Path,
        startup: Startup,
    ) -> Result<Self> {
        let pcm = File::create_new(path)?;
        let stop = Arc::new(AtomicBool::new(false));
        let worker_stop = Arc::clone(&stop);
        let (send, packets) = mpsc::sync_channel(PACKET_QUEUE_CAPACITY);
        let join = thread::spawn(move || capture(send, &worker_stop));
        let mut worker = Worker {
            stop,
            join: Some(join),
        };
        if startup == Startup::WaitForSamples {
            match packets.recv_timeout(START_TIMEOUT) {
                Ok(_) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err(worker.failure()),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    return Err(Error::Recording(
                        "Audio input did not deliver samples".into(),
                    ));
                }
            }
        }
        worker.check()?;
        Ok(Self {
            packets,
            worker,
            pcm,
            path: path.to_owned(),
            channels,
            origin: Instant::now(),
            base: 0,
            written: 0,
        })
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn channels(&self) -> u16 {
        self.channels
    }

    pub(super) fn stop(&mut self) {
        self.worker.stop();
    }

    pub(super) fn resume(&mut self, origin: Instant) {
        self.origin = origin;
        self.base = self.written;
    }

    pub(super) fn drain(&mut self, paused: bool) -> Result<()> {
        while let Ok(packet) = self.packets.try_recv() {
            if !paused {
                self.write(packet, u64::MAX)?;
            }
        }
        self.worker.check()
    }

    /// Pads or truncates the audio so it ends exactly with the video frames.
    pub(super) fn end_segment(&mut self, frames: u64, fps: u32) -> Result<()> {
        let end = frames * u64::from(SAMPLE_RATE / fps);
        let deadline = Instant::now() + TAIL_TIMEOUT;
        while self.written < end {
            match self
                .packets
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            {
                Ok(packet) => self.write(packet, end)?,
                Err(_) => break,
            }
        }
        self.worker.check()?;
        self.seek(end)?;
        self.pcm.set_len(end * self.frame_bytes())?;
        self.written = end;
        Ok(())
    }

    fn frame_bytes(&self) -> u64 {
        (SAMPLE_BYTES * usize::from(self.channels)) as u64
    }

    fn write(&mut self, packet: Packet, end: u64) -> Result<()> {
        let offset = |duration: Duration| {
            (duration.as_nanos() * u128::from(SAMPLE_RATE)).div_ceil(1_000_000_000) as u64
        };
        let (start, before_origin) = if packet.start >= self.origin {
            (self.base + offset(packet.start - self.origin), 0)
        } else {
            (self.base, offset(self.origin - packet.start))
        };
        let frame_bytes = self.frame_bytes();
        let skip = before_origin + self.written.saturating_sub(start);
        let write_at = start.max(self.written);
        let count = packet.pcm.len() as u64 / frame_bytes;
        let remaining = count.saturating_sub(skip).min(end.saturating_sub(write_at));
        if remaining == 0 {
            return Ok(());
        }
        if write_at > self.written {
            // Skipped regions read back as silence.
            self.seek(write_at)?;
        }
        let first = (skip * frame_bytes) as usize;
        let last = first + (remaining * frame_bytes) as usize;
        self.pcm.write_all(&packet.pcm[first..last])?;
        self.written = write_at + remaining;
        Ok(())
    }

    fn seek(&mut self, frame: u64) -> Result<()> {
        self.pcm.seek(SeekFrom::Start(frame * self.frame_bytes()))?;
        Ok(())
    }
}

struct Worker {
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<Result<()>>>,
}

impl Worker {
    fn check(&mut self) -> Result<()> {
        if self
            .join
            .as_ref()
            .is_some_and(|handle| handle.is_finished())
        {
            return Err(self.failure());
        }
        Ok(())
    }

    fn failure(&mut self) -> Error {
        match self.join.take().map(JoinHandle::join) {
            Some(Ok(Err(error))) => error,
            Some(Err(_)) => Error::Recording("Audio worker panicked".into()),
            _ => Error::Recording("Audio input stopped delivering samples".into()),
        }
    }

    fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop();
    }
}
