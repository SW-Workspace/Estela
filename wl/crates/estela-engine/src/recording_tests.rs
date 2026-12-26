use super::*;

#[test]
fn records_source_pixels_and_marks_the_cursor_leaving_the_frame() {
    use estela_model::{EventKind, Time};

    let frame = TestSource.next_frame(Duration::ZERO).unwrap().unwrap();
    let mut timeline = Timeline::new(frame, 30, false, ZoomTrigger::Clicks);
    timeline.pointer(Pointer {
        x: 31,
        y: 17,
        available: true,
        ..Pointer::default()
    });
    timeline.frames = 1;
    timeline.pointer(Pointer::default());
    assert_eq!(timeline.events[0].kind, EventKind::Move { x: 31, y: 17 });
    assert_eq!(timeline.events[1].kind, EventKind::Move { x: -1, y: -1 });
    assert_eq!(timeline.events[1].t, Time(33_333_333));
}

struct TestSource;

impl Session for TestSource {
    fn next_frame(&mut self, _timeout: Duration) -> estela_capture::Result<Option<Frame>> {
        Ok(Some(Frame {
            width: 64,
            height: 48,
            rgba: vec![128; 64 * 48 * 4],
        }))
    }
    fn pointer(&self) -> estela_capture::Result<Pointer> {
        Ok(Pointer::default())
    }
    fn cursor_embedded(&self) -> bool {
        false
    }
}

fn wait_for(events: &Receiver<Event>, predicate: impl Fn(&Event) -> bool) -> Event {
    loop {
        let event = events.recv_timeout(Duration::from_secs(10)).unwrap();
        if let Event::Failed(message) = &event {
            panic!("{message}");
        }
        if predicate(&event) {
            return event;
        }
    }
}

#[test]
#[ignore = "Requires dynamically linked LGPL FFmpeg on PATH."]
fn pauses_resumes_and_finalizes_only_after_stop() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("estela-session-{unique}.estela"));
    let output_path = path.clone();
    let (commands, receiver) = mpsc::channel();
    let (sender, events) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        record_session(Box::new(TestSource), output_path, 30, receiver, &sender).unwrap()
    });
    wait_for(&events, |event| matches!(event, Event::Prepared { .. }));
    assert!(!path.exists());
    commands.send(Command::Start).unwrap();
    wait_for(&events, |event| matches!(event, Event::Progress { .. }));
    commands.send(Command::Pause).unwrap();
    wait_for(&events, |event| matches!(event, Event::Paused));
    assert!(events.recv_timeout(Duration::from_millis(150)).is_err());
    assert!(!path.exists());
    commands.send(Command::Resume).unwrap();
    wait_for(&events, |event| matches!(event, Event::Progress { .. }));
    commands.send(Command::Stop).unwrap();
    wait_for(&events, |event| matches!(event, Event::Finished { .. }));
    worker.join().unwrap();
    assert!(estela_format::reader::open(&path).is_ok());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn canceling_preparation_does_not_create_a_file() {
    let path = std::env::temp_dir().join(format!("estela-canceled-{}.estela", std::process::id()));
    let (commands, receiver) = mpsc::channel();
    let (sender, events) = mpsc::channel();
    commands.send(Command::Discard).unwrap();
    record_session(Box::new(TestSource), path.clone(), 30, receiver, &sender).unwrap();
    assert!(events
        .try_iter()
        .any(|event| matches!(event, Event::Discarded)));
    assert!(!path.exists());
}

struct StaticSource(Option<Frame>);

impl Session for StaticSource {
    fn next_frame(&mut self, timeout: Duration) -> estela_capture::Result<Option<Frame>> {
        let frame = self.0.take();
        if frame.is_none() {
            std::thread::sleep(timeout);
        }
        Ok(frame)
    }
    fn pointer(&self) -> estela_capture::Result<Pointer> {
        Ok(Pointer::default())
    }
    fn cursor_embedded(&self) -> bool {
        false
    }
}

#[test]
#[ignore = "Requires dynamically linked LGPL FFmpeg on PATH."]
fn records_a_source_that_never_changes() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("estela-static-{unique}.estela"));
    let output_path = path.clone();
    let source = StaticSource(TestSource.next_frame(Duration::ZERO).unwrap());
    let (commands, receiver) = mpsc::channel();
    let (sender, events) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        record_session(Box::new(source), output_path, 30, receiver, &sender).unwrap()
    });
    wait_for(&events, |event| matches!(event, Event::Prepared { .. }));
    // The only frame must survive an idle wait before the take starts.
    std::thread::sleep(Duration::from_millis(300));
    commands.send(Command::Start).unwrap();
    wait_for(&events, |event| matches!(event, Event::Progress { .. }));
    commands.send(Command::Stop).unwrap();
    wait_for(&events, |event| matches!(event, Event::Finished { .. }));
    worker.join().unwrap();
    std::fs::remove_file(path).unwrap();
}

struct SlowSource;

impl Session for SlowSource {
    fn next_frame(&mut self, timeout: Duration) -> estela_capture::Result<Option<Frame>> {
        std::thread::sleep(Duration::from_millis(80));
        TestSource.next_frame(timeout)
    }
    fn pointer(&self) -> estela_capture::Result<Pointer> {
        Ok(Pointer::default())
    }
    fn cursor_embedded(&self) -> bool {
        false
    }
}

#[test]
#[ignore = "Requires dynamically linked LGPL FFmpeg on PATH."]
fn slow_capture_preserves_wall_clock_duration() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("estela-slow-{unique}.estela"));
    let output_path = path.clone();
    let (commands, receiver) = mpsc::channel();
    let (sender, events) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        record_session(Box::new(SlowSource), output_path, 60, receiver, &sender).unwrap()
    });
    wait_for(&events, |event| matches!(event, Event::Prepared { .. }));
    let started = Instant::now();
    commands.send(Command::Start).unwrap();
    wait_for(
        &events,
        |event| matches!(event, Event::Progress { seconds } if *seconds >= 1.0),
    );
    commands.send(Command::Stop).unwrap();
    let elapsed = started.elapsed().as_secs_f64();
    let event = wait_for(&events, |event| matches!(event, Event::Finished { .. }));
    if let Event::Finished { recording, .. } = event {
        assert!((recording.duration.0 as f64 / 1e9 - elapsed).abs() < 0.3);
    }
    worker.join().unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "Requires an available platform recording encoder."]
fn stopping_before_the_first_encoded_frame_discards_the_empty_take() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "estela-empty-{}-{unique}.estela",
        std::process::id()
    ));
    let output = path.clone();
    let (commands, receiver) = mpsc::channel();
    let (sender, events) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        record_session(Box::new(TestSource), output, 30, receiver, &sender).unwrap();
    });
    wait_for(&events, |event| matches!(event, Event::Prepared { .. }));
    commands.send(Command::Start).unwrap();
    commands.send(Command::Stop).unwrap();
    wait_for(&events, |event| matches!(event, Event::Discarded));
    worker.join().unwrap();
    assert!(!path.exists());
    assert!(!path.with_extension("partial.estela").exists());
    assert!(!path.with_extension("partial.log").exists());
}

#[test]
#[ignore = "Requires FFmpeg and a test audio source playing a continuous tone."]
fn selected_microphone_stays_aligned_across_a_pause() {
    let input = std::env::var("ESTELA_TEST_MICROPHONE").unwrap();
    assert!(microphones()
        .unwrap()
        .iter()
        .any(|device| device.id == input));
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("estela-microphone-{unique}.estela"));
    let output = path.clone();
    let (commands, receiver) = mpsc::channel();
    let (sender, events) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        if let Err(error) = record_session(Box::new(TestSource), output, 30, receiver, &sender) {
            sender.send(Event::Failed(error.to_string())).unwrap();
        }
    });

    wait_for(&events, |event| matches!(event, Event::Prepared { .. }));
    commands
        .send(Command::StartWith(TakeOptions {
            microphone: MicrophoneInput::Device(input),
            ..TakeOptions::default()
        }))
        .unwrap();
    wait_for(
        &events,
        |event| matches!(event, Event::Progress { seconds } if *seconds >= 0.5),
    );
    commands.send(Command::Pause).unwrap();
    wait_for(&events, |event| matches!(event, Event::Paused));
    std::thread::sleep(Duration::from_millis(600));
    commands.send(Command::Resume).unwrap();
    wait_for(
        &events,
        |event| matches!(event, Event::Progress { seconds } if *seconds >= 1.0),
    );
    commands.send(Command::Stop).unwrap();
    wait_for(&events, |event| matches!(event, Event::Finished { .. }));
    worker.join().unwrap();

    let recording = estela_format::reader::open(&path).unwrap();
    let output = std::process::Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(&path)
        .args(["-map", "0:a:0", "-f", "s16le", "pipe:1"])
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let (pcm, remainder) = output.stdout.as_chunks::<2>();
    assert!(remainder.is_empty());
    let samples: Vec<_> = pcm.iter().copied().map(i16::from_le_bytes).collect();
    let expected = recording.frames as usize * 1_600;
    assert!(samples.len().abs_diff(expected) <= 1_024);
    for center in [expected / 4, expected * 3 / 4] {
        let window = &samples[center..center + 2_400];
        assert!(window.iter().any(|sample| sample.unsigned_abs() > 100));
    }
}

#[test]
#[ignore = "Requires FFmpeg, a webcam and a running system audio service."]
fn camera_and_system_audio_become_separate_tracks() {
    let camera = cameras().unwrap().into_iter().next().unwrap();
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("estela-tracks-{unique}.estela"));
    let output = path.clone();
    let (commands, receiver) = mpsc::channel();
    let (sender, events) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        if let Err(error) = record_session(Box::new(TestSource), output, 30, receiver, &sender) {
            sender.send(Event::Failed(error.to_string())).unwrap();
        }
    });

    wait_for(&events, |event| matches!(event, Event::Prepared { .. }));
    commands
        .send(Command::StartWith(TakeOptions {
            microphone: MicrophoneInput::Muted,
            system_audio: estela_model::Activation::Enabled,
            camera: Some(camera.id),
        }))
        .unwrap();
    wait_for(
        &events,
        |event| matches!(event, Event::Progress { seconds } if *seconds >= 1.0),
    );
    commands.send(Command::Stop).unwrap();
    wait_for(&events, |event| matches!(event, Event::Finished { .. }));
    worker.join().unwrap();

    let recording = estela_format::reader::open(&path).unwrap();
    let probe = std::process::Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_type,width,height",
        ])
        .args(["-of", "csv=p=0"])
        .arg(&path)
        .output()
        .unwrap();
    let exported = path.with_extension("mp4");
    export_trimmed(&path, &recording, &exported);
    std::fs::remove_file(exported).unwrap();
    std::fs::remove_file(path).unwrap();
    let streams = String::from_utf8(probe.stdout).unwrap();
    let expected_camera = format!("video,{},{}", CAMERA_SIZE.0, CAMERA_SIZE.1);
    let audio_streams = streams
        .lines()
        .filter(|line| line.starts_with("audio"))
        .count();
    assert_eq!(
        recording.audio,
        [estela_format::tracks::AudioSource::System]
    );
    assert!(recording.camera.is_some());
    assert!(streams.contains(&expected_camera), "{streams}");
    assert_eq!(audio_streams, 1, "{streams}");
}

#[test]
#[ignore = "Requires FFmpeg and a graphics adapter."]
fn edits_still_redraw_the_preview_after_playback_ends() {
    use crate::preview::{Command as Play, Event as Shown, Player};

    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("estela-ended-{unique}.estela"));
    let output = path.clone();
    let (commands, receiver) = mpsc::channel();
    let (sender, events) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        record_session(Box::new(TestSource), output, 30, receiver, &sender).unwrap()
    });
    wait_for(&events, |event| matches!(event, Event::Prepared { .. }));
    commands.send(Command::Start).unwrap();
    wait_for(
        &events,
        |event| matches!(event, Event::Progress { seconds } if *seconds >= 0.5),
    );
    commands.send(Command::Stop).unwrap();
    wait_for(&events, |event| matches!(event, Event::Finished { .. }));
    worker.join().unwrap();

    let recording = estela_format::reader::open(&path).unwrap();
    let edit = recording.edit;
    let player = Player::open(path.clone(), recording);
    let next = || player.events.recv_timeout(Duration::from_secs(20)).unwrap();
    player.send(Play::Play);
    while !matches!(next(), Shown::End) {}
    while player
        .events
        .recv_timeout(Duration::from_millis(500))
        .is_ok()
    {}
    player.send(Play::Edit(edit));
    assert!(matches!(next(), Shown::Frame { .. }));
    drop(player);
    std::fs::remove_file(path).unwrap();
}

fn export_trimmed(path: &std::path::Path, recording: &Recording, output: &std::path::Path) {
    use estela_model::{Time, TimeRange};

    let mut edited = recording.clone();
    edited.edit.trim = Some(TimeRange {
        start: Time(200_000_000),
        end: Time(700_000_000),
    });
    let export = crate::export::Export::start(path.to_owned(), edited, output.to_owned());
    loop {
        match export.events.recv_timeout(Duration::from_secs(60)).unwrap() {
            crate::export::Event::Finished(_) => break,
            crate::export::Event::Progress(_) => {}
            event => panic!("{event:?}"),
        }
    }
    let probe = std::process::Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration:stream=codec_type",
        ])
        .args(["-of", "csv=p=0"])
        .arg(output)
        .output()
        .unwrap();
    let report = String::from_utf8(probe.stdout).unwrap();
    let duration: f64 = report.lines().last().unwrap().parse().unwrap();
    assert!((duration - 0.5).abs() < 0.1, "{report}");
    assert_eq!(report.lines().filter(|line| *line == "video").count(), 1);
    assert_eq!(report.lines().filter(|line| *line == "audio").count(), 1);
}
