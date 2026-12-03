use std::{path::Path, sync::mpsc::SyncSender};

use estela_media_ffmpeg::audio_output::{self, PulseOutput};

use super::Event;

pub(super) struct PreviewAudio {
    available: bool,
    output: Option<PulseOutput>,
}

impl PreviewAudio {
    pub(super) fn open(path: &Path, sender: &SyncSender<Event>) -> Self {
        let mut audio = Self {
            available: false,
            output: None,
        };
        if crate::platform::PULSE_PREVIEW {
            match audio_output::has_audio(path) {
                Ok(available) => audio.available = available,
                Err(error) => audio.fail(error, sender),
            }
        }
        audio
    }

    pub(super) fn play(&mut self, path: &Path, seconds: f64, sender: &SyncSender<Event>) {
        if !self.available || self.output.is_some() {
            return;
        }
        match PulseOutput::start(path, seconds) {
            Ok(output) => self.output = Some(output),
            Err(error) => self.fail(error, sender),
        }
    }

    pub(super) fn check(&mut self, sender: &SyncSender<Event>) {
        if let Some(output) = self.output.as_mut() {
            if let Err(error) = output.check() {
                self.fail(error, sender);
            }
        }
    }

    pub(super) fn stop(&mut self) {
        self.output = None;
    }

    fn fail(&mut self, error: estela_media_ffmpeg::Error, sender: &SyncSender<Event>) {
        self.stop();
        self.available = false;
        let _ = sender.send(Event::AudioFailed(error.to_string()));
    }
}
