use std::{
    fs,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use estela_engine::preview;
use estela_format::{
    reader,
    tracks::{Recording, ZoomTrigger},
    writer,
};
use estela_media_ffmpeg::{decode::Decoder, encode::Encoder};
use estela_model::{Button, Event, EventKind, Time};

#[test]
#[ignore = "Requires dynamically linked LGPL FFmpeg on PATH."]
fn records_reopens_seeks_and_previews_automatic_zoom_without_changing_original() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "estela-roundtrip-{}-{unique}.estela",
        std::process::id()
    ));
    let size = (64, 48);
    let mut encoder = Encoder::start(&path, size, 30).unwrap();
    for frame in 0..60 {
        let mut rgba = Vec::new();
        for y in 0..size.1 {
            for x in 0..size.0 {
                rgba.extend_from_slice(&[(x * 4) as u8, (y * 5) as u8, frame * 3, 255]);
            }
        }
        encoder.write(&rgba).unwrap();
    }
    encoder.finish().unwrap();
    let events = vec![
        Event {
            t: Time(0),
            kind: EventKind::Move { x: 40, y: 30 },
        },
        Event {
            t: Time(500_000_000),
            kind: EventKind::Down {
                button: Button::Left,
            },
        },
        Event {
            t: Time(800_000_000),
            kind: EventKind::Move { x: 12, y: 20 },
        },
        Event {
            t: Time(833_333_333),
            kind: EventKind::Move { x: 30, y: 10 },
        },
    ];
    let mut recording = Recording {
        version: estela_format::tracks::CURRENT_VERSION,
        title: "Round trip".into(),
        width: size.0,
        height: size.1,
        fps: 30,
        frames: 60,
        duration: Time(2_000_000_000),
        cursor_embedded: false,
        zoom_trigger: ZoomTrigger::Clicks,
        events,
        zooms: Vec::new(),
        camera: None,
        audio: Vec::new(),
        edit: Default::default(),
    };
    recording.zooms =
        estela_motion::autozoom::generate(&recording.events, size, recording.duration);
    writer::finalize(&path, &recording).unwrap();
    let original_file = fs::read(&path).unwrap();
    let reopened = reader::open(&path).unwrap();
    assert_eq!(reopened.zooms.len(), 1);
    let mut decoder = Decoder::start(&path, size, 0.0).unwrap();
    let mut count = 0;
    let mut seek_frames = Vec::new();
    while let Some(frame) = decoder.next_frame().unwrap() {
        if matches!(count, 24 | 25) {
            seek_frames.push(frame);
        }
        count += 1;
    }
    assert_eq!(count, 60);
    let mut decoder = Decoder::start(&path, size, 0.75).unwrap();
    let original = decoder.next_frame().unwrap().unwrap();
    drop(decoder);
    let zoomed = preview::compose(&original, size, &reopened, Time(750_000_000), true);
    let unzoomed = preview::compose(&original, size, &reopened, Time(750_000_000), false);
    assert_ne!(zoomed, unzoomed);
    let player = preview::Player::open(path.clone(), reopened.clone());
    let first = player.events.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(
        matches!(first, preview::Event::Frame { seconds: 0.0, .. }),
        "{first:?}"
    );
    player.send(preview::Command::Seek(0.8));
    assert_preview_frame(&player, &reopened, &seek_frames[0], 24, true);
    player.send(preview::Command::AutoZoom(false));
    assert_preview_frame(&player, &reopened, &seek_frames[0], 24, false);
    player.send(preview::Command::Play);
    assert_preview_frame(&player, &reopened, &seek_frames[1], 25, false);
    std::thread::sleep(Duration::from_millis(500));
    let deadline = std::time::Instant::now() + Duration::from_millis(200);
    loop {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        let event = player.events.recv_timeout(remaining).unwrap();
        if matches!(event, preview::Event::Frame { seconds, .. } if seconds >= 1.3) {
            break;
        }
    }
    player.send(preview::Command::Stop);
    loop {
        match player.events.recv_timeout(Duration::from_secs(5)) {
            Ok(preview::Event::Frame { .. }) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            event => panic!("Expected player to stop, got {event:?}"),
        }
    }
    drop(player);
    assert_eq!(fs::read(&path).unwrap(), original_file);
    fs::remove_file(path).unwrap();
}

fn assert_preview_frame(
    player: &preview::Player,
    recording: &Recording,
    frame: &[u8],
    index: u64,
    zoom: bool,
) {
    let expected_time = Time((index * 1_000_000_000 / u64::from(recording.fps)) as i64);
    let preview::Event::Frame {
        rgba,
        size,
        seconds,
    } = player.events.recv_timeout(Duration::from_secs(5)).unwrap()
    else {
        panic!("Expected a preview frame");
    };
    assert_eq!(seconds, index as f64 / f64::from(recording.fps));
    assert_eq!(
        rgba,
        preview::compose(frame, size, recording, expected_time, zoom)
    );
}
