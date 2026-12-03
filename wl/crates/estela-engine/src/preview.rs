use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender, SyncSender, TrySendError},
    time::{Duration, Instant},
};

use estela_format::tracks::Recording;
use estela_media_ffmpeg::decode::Decoder;
use estela_model::Time;

use crate::{recording::recorded_time, Result};

mod audio;
mod resample;

const MAX_PREVIEW_WIDTH: f64 = 960.0;
const MAX_PREVIEW_HEIGHT: f64 = 540.0;

#[derive(Debug, Clone, Copy)]
pub enum Command {
    Play,
    Pause,
    Seek(f64),
    AutoZoom(bool),
    Stop,
}

#[derive(Debug)]
pub enum Event {
    Frame {
        rgba: Vec<u8>,
        size: (u32, u32),
        seconds: f64,
    },
    End,
    AudioFailed(String),
    Failed(String),
}

pub struct Player {
    commands: Sender<Command>,
    pub events: Receiver<Event>,
}

impl Player {
    pub fn open(path: PathBuf, recording: Recording) -> Self {
        let (commands, receiver) = mpsc::channel();
        let (sender, events) = mpsc::sync_channel(2);
        std::thread::spawn(move || {
            if let Err(error) = playback(path, recording, receiver, &sender) {
                let _ = sender.send(Event::Failed(error.to_string()));
            }
        });
        Self { commands, events }
    }
    pub fn send(&self, command: Command) {
        let _ = self.commands.send(command);
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Stop);
    }
}

fn playback(
    path: PathBuf,
    recording: Recording,
    commands: Receiver<Command>,
    sender: &SyncSender<Event>,
) -> Result<()> {
    let source_size = (recording.width, recording.height);
    let scale = (MAX_PREVIEW_WIDTH / f64::from(recording.width))
        .min(MAX_PREVIEW_HEIGHT / f64::from(recording.height))
        .min(1.0);
    let output_size = (
        (f64::from(recording.width) * scale).max(1.0) as u32,
        (f64::from(recording.height) * scale).max(1.0) as u32,
    );
    let mut decoder = Decoder::start_native(&path, source_size, 0.0)?;
    let mut audio = audio::PreviewAudio::open(&path, sender);
    let mut next_frame_index = 0;
    let mut playing = false;
    let mut dirty = true;
    let mut autozoom = true;
    let mut clock: Option<PlaybackClock> = None;
    let mut original = None;
    loop {
        while let Ok(command) = commands.try_recv() {
            match command {
                Command::Stop => return Ok(()),
                Command::Play => {
                    playing = true;
                }
                Command::Pause => {
                    playing = false;
                    clock = None;
                    audio.stop();
                }
                Command::AutoZoom(enabled) => {
                    autozoom = enabled;
                    dirty = true;
                }
                Command::Seek(target) => {
                    audio.stop();
                    next_frame_index = seek_frame(target, &recording);
                    let seek = seek_offset(next_frame_index, recording.fps);
                    decoder = Decoder::start_native(&path, source_size, seek)?;
                    original = None;
                    dirty = true;
                    clock = None;
                }
            }
        }
        audio.check(sender);
        if playing || dirty {
            if original.is_none() || playing {
                let target = clock.map_or(next_frame_index, |clock| {
                    clock.frame_at(Instant::now(), recording.fps)
                });
                original = decode_through(&mut decoder, &mut next_frame_index, target)?;
            }
            if let Some((index, original)) = &original {
                let time = recorded_time(*index, recording.fps);
                let seconds = *index as f64 / f64::from(recording.fps);
                let rgba = compose_frame(
                    original,
                    source_size,
                    output_size,
                    &recording,
                    time,
                    autozoom,
                );
                if playing && clock.is_none() {
                    audio.play(&path, seconds, sender);
                    clock = Some(PlaybackClock {
                        start: Instant::now(),
                        first_frame: *index,
                    });
                }
                let frame = Event::Frame {
                    rgba,
                    size: output_size,
                    seconds,
                };
                let disconnected = if playing {
                    matches!(sender.try_send(frame), Err(TrySendError::Disconnected(_)))
                } else {
                    sender.send(frame).is_err()
                };
                if disconnected {
                    return Ok(());
                }
            } else {
                audio.stop();
                clock = None;
                playing = false;
                if sender.send(Event::End).is_err() {
                    return Ok(());
                }
            }
            dirty = false;
        }
        if let Some(clock) = clock {
            let deadline = clock.deadline(next_frame_index, recording.fps);
            std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
        } else {
            std::thread::sleep(Duration::from_millis(15));
        }
    }
}

#[derive(Clone, Copy)]
struct PlaybackClock {
    start: Instant,
    first_frame: u64,
}

impl PlaybackClock {
    fn frame_at(self, now: Instant, fps: u32) -> u64 {
        let elapsed = now.saturating_duration_since(self.start).as_nanos();
        self.first_frame + (elapsed * u128::from(fps) / 1_000_000_000) as u64
    }

    fn deadline(self, index: u64, fps: u32) -> Instant {
        let elapsed = recorded_time(index - self.first_frame, fps);
        self.start + Duration::from_nanos(elapsed.0 as u64)
    }
}

fn decode_through(
    decoder: &mut Decoder,
    next_index: &mut u64,
    target: u64,
) -> Result<Option<(u64, Vec<u8>)>> {
    let target = target.max(*next_index);
    loop {
        let Some(frame) = decoder.next_frame()? else {
            return Ok(None);
        };
        let index = *next_index;
        *next_index += 1;
        if index == target {
            return Ok(Some((index, frame)));
        }
    }
}

fn seek_frame(target: f64, recording: &Recording) -> u64 {
    let index = (target * f64::from(recording.fps)).round() as u64;
    index.min(recording.frames.saturating_sub(1))
}

fn seek_offset(index: u64, fps: u32) -> f64 {
    // Seeking between frames avoids skipping the target due to timestamp rounding.
    (index as f64 - 0.5).max(0.0) / f64::from(fps)
}

pub fn compose(
    original: &[u8],
    size: (u32, u32),
    recording: &Recording,
    time: Time,
    autozoom: bool,
) -> Vec<u8> {
    compose_frame(original, size, size, recording, time, autozoom)
}

fn compose_frame(
    original: &[u8],
    source_size: (u32, u32),
    output_size: (u32, u32),
    recording: &Recording,
    time: Time,
    autozoom: bool,
) -> Vec<u8> {
    let camera = estela_motion::camera::sample(
        if autozoom { &recording.zooms } else { &[] },
        &recording.events,
        time,
        (recording.width, recording.height),
    );
    let center_fraction = (
        camera.x / f64::from(recording.width),
        camera.y / f64::from(recording.height),
    );
    let mut output = if source_size == output_size && camera.scale == 1.0 {
        original.to_vec()
    } else {
        resample::crop_and_resize(
            original,
            source_size,
            output_size,
            center_fraction,
            camera.scale,
        )
    };
    let center = (
        center_fraction.0 * f64::from(output_size.0),
        center_fraction.1 * f64::from(output_size.1),
    );
    if !recording.cursor_embedded {
        draw_cursor(
            &mut output,
            output_size,
            recording,
            time,
            center,
            camera.scale,
        );
    }
    output
}

fn draw_cursor(
    output: &mut [u8],
    size: (u32, u32),
    recording: &Recording,
    time: Time,
    center: (f64, f64),
    scale: f64,
) {
    let Some(point) = estela_motion::cursor_path::position(
        &recording.events,
        time,
        (recording.width, recording.height),
    ) else {
        return;
    };
    let x = ((point.x * f64::from(size.0) / f64::from(recording.width) - center.0) * scale
        + f64::from(size.0) / 2.0)
        .round() as i32;
    let y = ((point.y * f64::from(size.1) / f64::from(recording.height) - center.1) * scale
        + f64::from(size.1) / 2.0)
        .round() as i32;
    paint_arrow(output, size, (x, y));
}

const CURSOR_WIDTH: i32 = 20;
const CURSOR_HEIGHT: i32 = 29;
const CURSOR_OUTLINE: [(f32, f32); 7] = [
    (0.0, 0.0),
    (20.0, 16.0),
    (12.0, 17.0),
    (17.0, 26.0),
    (12.0, 29.0),
    (7.0, 20.0),
    (1.0, 26.0),
];
const CURSOR_FILL: [(f32, f32); 7] = [
    (2.0, 4.0),
    (15.0, 14.8),
    (9.0, 15.7),
    (14.5, 25.3),
    (12.8, 26.3),
    (7.4, 16.8),
    (2.8, 21.8),
];
const CURSOR_BORDER: [u16; 3] = [20, 20, 24];
const CURSOR_WHITE: u16 = 255;
const CURSOR_SAMPLE_OFFSETS: [(f32, f32); 4] =
    [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)];

fn paint_arrow(output: &mut [u8], size: (u32, u32), origin: (i32, i32)) {
    for y in origin.1.max(0)..(origin.1.saturating_add(CURSOR_HEIGHT)).min(size.1 as i32) {
        for x in origin.0.max(0)..(origin.0.saturating_add(CURSOR_WIDTH)).min(size.0 as i32) {
            let offset = (y as usize * size.0 as usize + x as usize) * 4;
            let pixel = &mut output[offset..offset + 4];
            let mut outline = 0;
            let mut fill = 0;
            for (sample_x, sample_y) in CURSOR_SAMPLE_OFFSETS {
                let point = (
                    (x - origin.0) as f32 + sample_x,
                    (y - origin.1) as f32 + sample_y,
                );
                if inside_arrow(point, &CURSOR_OUTLINE) {
                    outline += 1;
                    fill += u16::from(inside_arrow(point, &CURSOR_FILL));
                }
            }
            let samples = CURSOR_SAMPLE_OFFSETS.len() as u16;
            for (channel, border) in pixel.iter_mut().zip(CURSOR_BORDER) {
                *channel = ((u16::from(*channel) * (samples - outline)
                    + border * (outline - fill)
                    + CURSOR_WHITE * fill)
                    / samples) as u8;
            }
        }
    }
}

fn inside_arrow((x, y): (f32, f32), vertices: &[(f32, f32); 7]) -> bool {
    let mut inside = false;
    let mut previous = vertices[vertices.len() - 1];
    for &current in vertices {
        if (current.1 > y) != (previous.1 > y)
            && x < current.0 + (previous.0 - current.0) * (y - current.1) / (previous.1 - current.1)
        {
            inside = !inside;
        }
        previous = current;
    }
    inside
}
