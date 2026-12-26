use estela_engine::{
    api::{ElementId, RecordingEdit, Time, TimeRange, Zoom},
    preview,
};

use super::App;
use crate::message::TimelineEdit;

const NANOS_PER_SECOND: f64 = 1e9;

/// The editor state restored by undo and redo.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Snapshot {
    edit: RecordingEdit,
    zooms: Vec<Zoom>,
}

impl App {
    pub(super) fn edit_timeline(&mut self, message: TimelineEdit) {
        match message {
            TimelineEdit::Scrub(time) => {
                self.editor.selected_zoom = None;
                self.scrub(time);
            }
            TimelineEdit::Seek(time) => self.jump(time),
            TimelineEdit::Grab(zoom) => {
                self.settle();
                self.editor.selected_zoom = zoom;
                self.editor.grabbed = self.snapshot();
            }
            TimelineEdit::Trim(range) => self.trim(range),
            TimelineEdit::Zoom(id, range) => self.move_zoom(id, range),
            TimelineEdit::Drop => {
                self.commit_scrub();
                let grabbed = self.editor.grabbed.take();
                self.record_change(grabbed);
            }
            TimelineEdit::RemoveZoom => self.remove_zoom(),
            TimelineEdit::Undo => self.travel(HistoryStep::Undo),
            TimelineEdit::Redo => self.travel(HistoryStep::Redo),
        }
    }

    pub(crate) fn kept_range(&self) -> TimeRange {
        self.recording
            .as_ref()
            .map(|recording| recording.edit.range(recording.duration))
            .unwrap_or_default()
    }

    /// Moves the playhead at once while the preview catches up.
    fn scrub(&mut self, time: Time) {
        let kept = self.kept_range();
        let time = time.0.clamp(kept.start.0, kept.end.0);
        let seconds = time as f64 / NANOS_PER_SECOND;
        self.position = seconds;
        self.playing = false;
        self.seek_target = Some(seconds);
        if self.seek_sent.is_none() {
            self.seek_preview(seconds);
        }
    }

    /// Shows one position inside the kept range.
    pub(super) fn jump(&mut self, time: Time) {
        let kept = self.kept_range();
        let time = time.0.clamp(kept.start.0, kept.end.0);
        let seconds = time as f64 / NANOS_PER_SECOND;
        self.position = seconds;
        self.playing = false;
        self.seek_target = None;
        self.seek_preview(seconds);
    }

    pub(super) fn step(&mut self, frames: i32) {
        let Some(recording) = &self.recording else {
            return;
        };
        let frame = NANOS_PER_SECOND / f64::from(recording.fps);
        let offset = (f64::from(frames) * frame).round() as i64;
        self.jump(Time(self.playhead().0.saturating_add(offset)));
    }

    fn seek_preview(&mut self, seconds: f64) {
        self.seek_sent = Some(seconds);
        if let Some(player) = &self.player {
            player.send(preview::Command::Pause);
            player.send(preview::Command::Seek(seconds));
        }
    }

    /// Asks for the newest position once the previous seek was shown.
    pub(super) fn continue_scrub(&mut self) {
        let shown = self.seek_sent.take();
        if let Some(target) = self.seek_target {
            if shown != Some(target) {
                self.seek_preview(target);
            }
        }
    }

    fn commit_scrub(&mut self) {
        if let Some(target) = self.seek_target.take() {
            self.seek_preview(target);
        }
    }

    fn trim(&mut self, range: TimeRange) {
        let current = self.kept_range();
        if range == current {
            return;
        }
        self.change(|edit| edit.trim = Some(range));
        // The preview shows the frame where the cut lands.
        self.scrub(if range.start == current.start {
            range.end
        } else {
            range.start
        });
    }

    fn move_zoom(&mut self, id: ElementId, range: TimeRange) {
        let Some(recording) = &self.recording else {
            return;
        };
        let mut zooms = recording.zooms.clone();
        if let Some(zoom) = zooms.iter_mut().find(|zoom| zoom.id == id) {
            zoom.range = range;
        }
        self.set_zooms(zooms);
    }

    fn remove_zoom(&mut self) {
        let Some(id) = self.editor.selected_zoom.take() else {
            return;
        };
        self.settle();
        let before = self.snapshot();
        let Some(recording) = &self.recording else {
            return;
        };
        let mut zooms = recording.zooms.clone();
        zooms.retain(|zoom| zoom.id != id);
        self.set_zooms(zooms);
        self.record_change(before);
    }

    fn set_zooms(&mut self, zooms: Vec<Zoom>) {
        let Some(recording) = self.recording.as_mut() else {
            return;
        };
        if recording.zooms == zooms {
            return;
        }
        recording.zooms.clone_from(&zooms);
        self.editor.unsaved = true;
        if let Some(player) = &self.player {
            player.send(preview::Command::Zooms(zooms));
        }
    }

    fn snapshot(&self) -> Option<Snapshot> {
        self.recording.as_ref().map(|recording| Snapshot {
            edit: recording.edit,
            zooms: recording.zooms.clone(),
        })
    }

    /// Applies a change from a single click as its own undo step.
    pub(super) fn apply_once(&mut self, apply: impl FnOnce(&mut RecordingEdit)) {
        self.settle();
        let before = self.snapshot();
        self.change(apply);
        self.record_change(before);
    }

    /// Applies one step of a slider or camera drag, undone as a whole.
    pub(super) fn adjust(&mut self, apply: impl FnOnce(&mut RecordingEdit)) {
        if self.editor.adjusting.is_none() {
            self.editor.adjusting = self.snapshot();
        }
        self.change(apply);
    }

    pub(super) fn settle(&mut self) {
        let before = self.editor.adjusting.take();
        self.record_change(before);
    }

    fn record_change(&mut self, before: Option<Snapshot>) {
        if let Some(before) = before.filter(|before| self.snapshot().as_ref() != Some(before)) {
            self.editor.history.record(before);
        }
    }

    fn travel(&mut self, step: HistoryStep) {
        // A drag in progress must finish before its state can be replaced.
        if self.editor.grabbed.is_some() {
            return;
        }
        self.settle();
        let Some(current) = self.snapshot() else {
            return;
        };
        let restored = match step {
            HistoryStep::Undo => self.editor.history.undo(current),
            HistoryStep::Redo => self.editor.history.redo(current),
        };
        let Some(Snapshot { edit, zooms }) = restored else {
            return;
        };
        self.change(|current| *current = edit);
        self.set_zooms(zooms);
        self.keep_playhead_inside();
    }

    fn keep_playhead_inside(&mut self) {
        let kept = self.kept_range();
        let playhead = self.playhead();
        if playhead < kept.start || playhead > kept.end {
            self.scrub(playhead);
            self.commit_scrub();
        }
    }

    pub(crate) fn playhead(&self) -> Time {
        Time((self.position * NANOS_PER_SECOND).round() as i64)
    }
}

#[derive(Clone, Copy)]
enum HistoryStep {
    Undo,
    Redo,
}
