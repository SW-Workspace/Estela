use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread::JoinHandle,
    time::{Duration, Instant},
};

use estela_capture::session::{Frame, Pointer, Session, Source};
use estela_format::tracks::{Recording, ZoomTrigger};
use estela_media::recording::{RecordingConfig, RecordingEncoder, RecordingFrame};

use crate::{Error, Result};

mod encoder;
mod microphone;

pub use estela_capture::microphone::{Device as MicrophoneDevice, Input as MicrophoneInput};

pub fn microphones() -> Result<Vec<MicrophoneDevice>> {
    let mut devices = crate::platform::microphone::devices()
        .map_err(|error| Error::Recording(error.to_string()))?;
    devices.sort_by(|left, right| left.name.cmp(&right.name).then(left.id.cmp(&right.id)));
    Ok(devices)
}

const FRAME_TIMEOUT: Duration = Duration::from_millis(8);
const SOURCE_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone)]
pub enum Command {
    Start,
    StartWithMicrophone(MicrophoneInput),
    Pause,
    Resume,
    Stop,
    Discard,
}

#[derive(Debug)]
pub enum Event {
    Prepared {
        cursor_embedded: bool,
        zoom_trigger: ZoomTrigger,
    },
    Progress {
        seconds: f64,
    },
    Finished {
        path: PathBuf,
        recording: Recording,
    },
    Discarded,
    Paused,
    Finalizing,
    Failed(String),
}

pub struct Recorder {
    commands: Sender<Command>,
    pub events: Receiver<Event>,
    worker: Option<JoinHandle<()>>,
}

impl Recorder {
    pub fn prepare(source: Source, path: PathBuf, fps: u32) -> Self {
        let (commands, receiver) = mpsc::channel();
        let (sender, events) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            if let Err(error) = record(source, path, fps, receiver, &sender) {
                let _ = sender.send(Event::Failed(error.to_string()));
            }
        });
        Self {
            commands,
            events,
            worker: Some(worker),
        }
    }

    pub fn send(&self, command: Command) -> Result<()> {
        self.commands
            .send(command)
            .map_err(|error| Error::Recording(error.to_string()))
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Stop);
        if let Some(worker) = self.worker.take() {
            // Portal selection can remain pending until the user answers it.
            if worker.is_finished() {
                let _ = worker.join();
            }
        }
    }
}

fn record(
    source: Source,
    path: PathBuf,
    fps: u32,
    commands: Receiver<Command>,
    sender: &Sender<Event>,
) -> Result<()> {
    if ![30, 60].contains(&fps) {
        return Err(Error::Recording("Unsupported frame rate".into()));
    }
    let session = crate::platform::prepare(&source, fps)?;
    record_session(session, path, fps, commands, sender)
}

fn record_session(
    mut session: Box<dyn Session>,
    path: PathBuf,
    fps: u32,
    commands: Receiver<Command>,
    sender: &Sender<Event>,
) -> Result<()> {
    let mut pending = commands.try_recv().ok();
    if matches!(pending, Some(Command::Stop | Command::Discard)) {
        let _ = sender.send(Event::Discarded);
        return Ok(());
    }
    let frame = first_frame(session.as_mut())?;
    let config = RecordingConfig {
        width: frame.width,
        height: frame.height,
        fps,
    };
    let prepared_encoder = encoder::prepare(config)?;
    let embedded = session.cursor_embedded();
    let trigger = if embedded {
        ZoomTrigger::Unavailable
    } else if session.click_support() == estela_capture::input::InputSupport::Supported {
        ZoomTrigger::Clicks
    } else {
        ZoomTrigger::CursorDwell
    };
    sender
        .send(Event::Prepared {
            cursor_embedded: embedded,
            zoom_trigger: trigger,
        })
        .map_err(|error| Error::Recording(error.to_string()))?;
    let input = loop {
        match pending
            .take()
            .map(Ok)
            .unwrap_or_else(|| commands.recv_timeout(FRAME_TIMEOUT))
        {
            Ok(Command::Start) => break MicrophoneInput::Muted,
            Ok(Command::StartWithMicrophone(input)) => break input,
            Ok(Command::Stop | Command::Discard) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                let _ = sender.send(Event::Discarded);
                return Ok(());
            }
            _ => {
                let _ = session.next_frame(FRAME_TIMEOUT)?;
            }
        }
    };
    let first = first_frame(session.as_mut())?;
    let size = (first.width, first.height);
    if size != (config.width, config.height) {
        return Err(Error::Recording(
            "Source dimensions changed during preparation".into(),
        ));
    }
    std::fs::create_dir_all(
        path.parent()
            .ok_or_else(|| Error::Recording("Missing destination directory".into()))?,
    )?;
    let partial = path.with_extension("partial.estela");
    let mut microphone = microphone::Microphone::open(input, &partial)?;
    let mut encoder = prepared_encoder.start(&partial)?;
    let mut timeline = Timeline::new(first, fps, embedded, trigger);
    let result = capture_loop(
        session.as_mut(),
        encoder.as_mut(),
        &mut timeline,
        microphone.as_mut(),
        &commands,
        sender,
    );
    drop(session);
    if let Some(microphone) = microphone.as_mut() {
        microphone.stop();
    }
    let _ = sender.send(Event::Finalizing);
    let finished = encoder.finish();
    let discard = result?;
    if discard || timeline.frames == 0 {
        if let Err(error) = std::fs::remove_file(&partial) {
            if error.kind() != std::io::ErrorKind::NotFound {
                return Err(error.into());
            }
        }
        let _ = sender.send(Event::Discarded);
        return Ok(());
    }
    finished.map_err(|error| Error::Recording(error.to_string()))?;
    let mut recording = timeline.recording(
        path.file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("Recording"),
    );
    if let Some(microphone) = microphone {
        microphone.mux(&partial)?;
        recording.audio.push(estela_format::tracks::AudioSource::Microphone);
    }
    recording.zooms = match trigger {
        ZoomTrigger::Clicks => {
            estela_motion::autozoom::generate(&recording.events, size, recording.duration)
        }
        ZoomTrigger::CursorDwell => estela_motion::autozoom::generate_from_dwell(
            &recording.events,
            size,
            recording.duration,
        ),
        ZoomTrigger::Unavailable => Vec::new(),
    };
    estela_format::writer::finalize(&partial, &recording)?;
    if path.exists() {
        return Err(Error::Recording(
            "Destination already exists; recording retained in partial file".into(),
        ));
    }
    std::fs::rename(&partial, &path)?;
    let _ = sender.send(Event::Finished { path, recording });
    Ok(())
}

fn first_frame(session: &mut dyn Session) -> Result<Frame> {
    let start = Instant::now();
    while start.elapsed() < SOURCE_TIMEOUT {
        if let Some(frame) = session.next_frame(Duration::from_millis(100))? {
            if frame.width > 0
                && frame.height > 0
                && frame.rgba.len() == frame.width as usize * frame.height as usize * 4
            {
                return Ok(frame);
            }
            return Err(Error::Recording("Invalid capture frame".into()));
        }
    }
    Err(Error::Recording(
        "The selected source did not deliver frames".into(),
    ))
}

fn capture_loop(
    session: &mut dyn Session,
    encoder: &mut dyn RecordingEncoder,
    timeline: &mut Timeline,
    mut microphone: Option<&mut microphone::Microphone>,
    commands: &Receiver<Command>,
    sender: &Sender<Event>,
) -> Result<bool> {
    let mut next_frame = Instant::now();
    if let Some(microphone) = microphone.as_deref_mut() {
        microphone.resume(next_frame);
    }
    let interval = Duration::from_secs_f64(1.0 / f64::from(timeline.fps));
    let mut paused = false;
    loop {
        match commands.try_recv() {
            Ok(Command::Stop) | Err(mpsc::TryRecvError::Disconnected) => {
                if let (false, Some(microphone)) = (paused, microphone.as_deref_mut()) {
                    microphone.end_segment(timeline.frames, timeline.fps)?;
                }
                return Ok(false);
            }
            Ok(Command::Discard) => return Ok(true),
            Ok(Command::Pause) if !paused => {
                if let Some(microphone) = microphone.as_deref_mut() {
                    microphone.end_segment(timeline.frames, timeline.fps)?;
                }
                paused = true;
                let _ = sender.send(Event::Paused);
            }
            Ok(Command::Resume) if paused => {
                paused = false;
                next_frame = Instant::now();
                if let Some(microphone) = microphone.as_deref_mut() {
                    microphone.resume(next_frame);
                }
            }
            _ => {}
        }
        if let Some(microphone) = microphone.as_deref_mut() {
            microphone.drain(paused)?;
        }
        if let Some(frame) = session.next_frame(FRAME_TIMEOUT)? {
            if (frame.width, frame.height) != (timeline.frame.width, timeline.frame.height) {
                return Err(Error::Recording(
                    "Source dimensions changed; original fragments retained".into(),
                ));
            }
            timeline.frame = frame;
        }
        if paused {
            std::thread::sleep(FRAME_TIMEOUT);
            continue;
        }
        let now = Instant::now();
        if now < next_frame {
            std::thread::sleep((next_frame - now).min(FRAME_TIMEOUT));
            continue;
        }
        let pointer = session.pointer()?;
        let due =
            ((now - next_frame).as_nanos() / interval.as_nanos() + 1).min(u128::from(timeline.fps));
        for frame in 1..=due {
            if frame == due {
                timeline.pointer(pointer);
            }
            encoder
                .write(RecordingFrame {
                    rgba: &timeline.frame.rgba,
                    pts: recorded_time(timeline.frames, timeline.fps),
                })
                .map_err(|error| Error::Recording(error.to_string()))?;
            timeline.frames += 1;
            next_frame += interval;
            if timeline.frames.is_multiple_of(u64::from(timeline.fps) / 4) {
                let _ = sender.send(Event::Progress {
                    seconds: timeline.frames as f64 / f64::from(timeline.fps),
                });
            }
        }
    }
}

struct Timeline {
    frame: Frame,
    fps: u32,
    frames: u64,
    embedded: bool,
    trigger: ZoomTrigger,
    events: Vec<estela_model::Event>,
    previous: Pointer,
}

impl Timeline {
    fn new(frame: Frame, fps: u32, embedded: bool, trigger: ZoomTrigger) -> Self {
        Self {
            frame,
            fps,
            frames: 0,
            embedded,
            trigger,
            events: Vec::new(),
            previous: Pointer::default(),
        }
    }

    fn pointer(&mut self, pointer: Pointer) {
        const OUTSIDE_SOURCE: i32 = -1;
        let inside = pointer.available
            && pointer.x >= 0
            && pointer.y >= 0
            && (pointer.x as u32) < self.frame.width
            && (pointer.y as u32) < self.frame.height;
        let time = recorded_time(self.frames, self.fps);
        if inside {
            let previous = if self.previous.available {
                self.previous
            } else {
                Pointer {
                    buttons: pointer.buttons,
                    ..self.previous
                }
            };
            estela_capture::record_pointer(&mut self.events, &previous, &pointer, time);
        } else if self.previous.available {
            let (x, y) = if pointer.available {
                (pointer.x, pointer.y)
            } else {
                (OUTSIDE_SOURCE, OUTSIDE_SOURCE)
            };
            self.events.push(estela_model::Event {
                t: time,
                kind: estela_model::EventKind::Move { x, y },
            });
        }
        self.previous = Pointer {
            available: inside,
            ..pointer
        };
    }

    fn recording(&self, title: &str) -> Recording {
        Recording {
            version: estela_format::tracks::CURRENT_VERSION,
            title: title.into(),
            width: self.frame.width,
            height: self.frame.height,
            fps: self.fps,
            frames: self.frames,
            duration: recorded_time(self.frames, self.fps),
            cursor_embedded: self.embedded,
            zoom_trigger: self.trigger,
            events: self.events.clone(),
            zooms: Vec::new(),
            camera: None,
            audio: Vec::new(),
            edit: Default::default(),
        }
    }
}

pub(crate) fn recorded_time(frames: u64, fps: u32) -> estela_model::Time {
    estela_model::Time(
        (u128::from(frames) * 1_000_000_000 / u128::from(fps)).min(i64::MAX as u128) as i64,
    )
}

#[cfg(test)]
#[path = "recording_tests.rs"]
mod tests;
