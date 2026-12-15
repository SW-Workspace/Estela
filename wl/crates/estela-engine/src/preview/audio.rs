use std::{path::Path, sync::mpsc::SyncSender};

use estela_media_ffmpeg::audio_output::AudioOutput;

use super::Event;

/// Plays the audio streams the edit keeps, mixed together.
pub(super) struct PreviewAudio {
    streams: Vec<usize>,
    output: Option<AudioOutput>,
}

impl PreviewAudio {
    pub(super) fn new(streams: Vec<usize>) -> Self {
        Self {
            streams,
            output: None,
        }
    }

    /// Returns whether playback must restart to apply the new selection.
    pub(super) fn set_streams(&mut self, streams: Vec<usize>) -> bool {
        if streams == self.streams {
            return false;
        }
        self.streams = streams;
        self.stop();
        true
    }

    pub(super) fn play(&mut self, path: &Path, seconds: f64, sender: &SyncSender<Event>) {
        if self.streams.is_empty() || self.output.is_some() {
            return;
        }
        match crate::platform::play_preview_audio(path, seconds, &self.streams) {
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
        self.streams.clear();
        let _ = sender.send(Event::AudioFailed(error.to_string()));
    }
}
