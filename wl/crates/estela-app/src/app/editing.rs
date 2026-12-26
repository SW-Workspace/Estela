use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use iced::Task;

use estela_engine::{
    api::{
        self, timeline::History, Activation, ElementId, Export, ExportEvent, RecordingEdit,
        Visibility,
    },
    preview,
};

use super::{timeline::Snapshot, App};
use crate::message::{Edit, Message};

const EXPORT_EXTENSION: &str = "mp4";
pub(crate) const MIN_CAMERA_SIZE: f64 = 0.1;
pub(crate) const MAX_CAMERA_SIZE: f64 = 0.6;
const CAMERA_SCROLL_STEP: f64 = 0.02;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EditorTab {
    #[default]
    Background,
    Camera,
    Zoom,
    Audio,
}

/// Editor window state that is not part of the saved edit.
#[derive(Default)]
pub(crate) struct Editor {
    pub tab: EditorTab,
    /// Edits not yet written to the recording file.
    pub unsaved: bool,
    pub export: Option<ExportProgress>,
    pub exported: Option<PathBuf>,
    /// Last pointer position over the preview, as canvas fractions.
    pub pointer: Option<iced::Point>,
    /// Offset from the camera center to the pointer while dragging it.
    pub drag: Option<(f64, f64)>,
    pub selected_zoom: Option<ElementId>,
    /// Timeline state when the current drag started.
    pub grabbed: Option<Snapshot>,
    /// State before the slider or camera change still in progress.
    pub adjusting: Option<Snapshot>,
    pub history: History<Snapshot>,
}

pub(crate) struct ExportProgress {
    job: Export,
    pub fraction: f64,
    started: Instant,
}

impl ExportProgress {
    pub fn remaining(&self) -> Option<Duration> {
        if self.fraction <= 0.0 {
            return None;
        }
        let elapsed = self.started.elapsed().as_secs_f64();
        Some(Duration::from_secs_f64(
            elapsed / self.fraction * (1.0 - self.fraction),
        ))
    }
}

fn activation(enabled: bool) -> Activation {
    if enabled {
        Activation::Enabled
    } else {
        Activation::Disabled
    }
}

impl App {
    pub(super) fn edit(&mut self, message: Edit) -> Task<Message> {
        match message {
            Edit::Tab(tab) => self.editor.tab = tab,
            Edit::Backdrop(backdrop) => self.apply_once(|edit| edit.style.backdrop = backdrop),
            Edit::Padding(padding) => self.adjust(|edit| edit.style.padding = padding),
            Edit::CameraVisible(visible) => self.apply_once(|edit| {
                edit.camera.visibility = if visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }),
            Edit::CameraShape(shape) => self.apply_once(|edit| edit.camera.shape = shape),
            Edit::CameraSize(size) => self.adjust(|edit| edit.camera.size = size),
            Edit::Settle => self.settle(),
            Edit::Pointer(point) => self.move_pointer(point),
            Edit::Press => self.grab_camera(),
            Edit::Release => self.release_camera(),
            Edit::Leave => {
                self.release_camera();
                self.editor.pointer = None;
            }
            Edit::Scroll(notches) => self.resize_camera(notches),
            Edit::Microphone(enabled) => {
                self.apply_once(|edit| edit.microphone = activation(enabled));
            }
            Edit::SystemAudio(enabled) => {
                self.apply_once(|edit| edit.system_audio = activation(enabled));
            }
            Edit::Timeline(edit) => self.edit_timeline(edit),
            Edit::Export => return self.choose_export(),
            Edit::ExportTo(Some(path)) => self.start_export(path),
            Edit::ExportTo(None) => {}
            Edit::CancelExport => {
                if let Some(progress) = self.editor.export.take() {
                    progress.job.cancel();
                }
            }
            Edit::DismissExport => self.editor.exported = None,
        }
        Task::none()
    }

    pub(super) fn set_autozoom(&mut self, enabled: bool) {
        self.apply_once(|edit| edit.autozoom = activation(enabled));
    }

    /// Applies a change, sanitizes it and shows it in the preview.
    pub(super) fn change(&mut self, apply: impl FnOnce(&mut RecordingEdit)) {
        let Some(recording) = self.recording.as_mut() else {
            return;
        };
        let mut edit = recording.edit;
        apply(&mut edit);
        let edit = edit.sanitized(recording.duration);
        if edit == recording.edit {
            return;
        }
        recording.edit = edit;
        self.editor.unsaved = true;
        if let Some(player) = &self.player {
            player.send(preview::Command::Edit(edit));
        }
    }

    pub(super) fn save_edits(&mut self) {
        if !self.editor.unsaved {
            return;
        }
        let (Some(path), Some(recording)) = (&self.path, &self.recording) else {
            return;
        };
        match api::save(path, recording) {
            Ok(()) => self.editor.unsaved = false,
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn canvas(&self) -> Option<(u32, u32)> {
        let recording = self.recording.as_ref()?;
        let source = (recording.width, recording.height);
        Some(api::canvas(source, api::PREVIEW_BOUNDS))
    }

    /// Returns whether the pointer is over the camera overlay.
    pub(crate) fn over_camera(&self, point: iced::Point) -> bool {
        self.camera_area(iced::Size::new(1.0, 1.0))
            .is_some_and(|area| area.contains(point))
    }

    /// Returns where the visible camera sits in a preview of `size`.
    pub(crate) fn camera_area(&self, size: iced::Size) -> Option<iced::Rectangle> {
        let (recording, canvas) = (self.recording.as_ref()?, self.canvas()?);
        let overlay = recording.edit.camera;
        if recording.camera.is_none() || overlay.visibility == Visibility::Hidden {
            return None;
        }
        let rect = api::camera_rect(canvas, &overlay);
        let scale_x = size.width / canvas.0 as f32;
        let scale_y = size.height / canvas.1 as f32;
        Some(iced::Rectangle {
            x: rect.x * scale_x,
            y: rect.y * scale_y,
            width: rect.width * scale_x,
            height: rect.height * scale_y,
        })
    }

    fn grab_camera(&mut self) {
        let Some(point) = self.editor.pointer.filter(|point| self.over_camera(*point)) else {
            return;
        };
        let Some(recording) = &self.recording else {
            return;
        };
        let center = recording.edit.camera.center;
        self.editor.drag = Some((f64::from(point.x) - center.x, f64::from(point.y) - center.y));
    }

    fn move_pointer(&mut self, point: iced::Point) {
        self.editor.pointer = Some(point);
        let Some((offset_x, offset_y)) = self.editor.drag else {
            return;
        };
        self.adjust(|edit| {
            edit.camera.center.x = f64::from(point.x) - offset_x;
            edit.camera.center.y = f64::from(point.y) - offset_y;
        });
    }

    fn release_camera(&mut self) {
        if self.editor.drag.take().is_some() {
            self.settle();
        }
    }

    fn resize_camera(&mut self, notches: f32) {
        if !self
            .editor
            .pointer
            .is_some_and(|point| self.over_camera(point))
        {
            return;
        }
        let step = f64::from(notches) * CAMERA_SCROLL_STEP;
        self.adjust(|edit| {
            edit.camera.size = (edit.camera.size + step).clamp(MIN_CAMERA_SIZE, MAX_CAMERA_SIZE);
        });
    }

    fn choose_export(&mut self) -> Task<Message> {
        if self.editor.export.is_some() {
            return Task::none();
        }
        self.save_edits();
        let Some(recording) = &self.recording else {
            return Task::none();
        };
        let title = self.strings.get("export").to_owned();
        let name = format!("{}.{EXPORT_EXTENSION}", recording.title);
        let directory = self
            .path
            .as_ref()
            .and_then(|path| path.parent())
            .map(ToOwned::to_owned);
        Task::perform(
            async move {
                let mut dialog = rfd::AsyncFileDialog::new()
                    .set_title(title)
                    .set_file_name(name)
                    .add_filter("MP4", &[EXPORT_EXTENSION]);
                if let Some(directory) = directory {
                    dialog = dialog.set_directory(directory);
                }
                dialog.save_file().await.map(|file| file.path().to_owned())
            },
            |path| Message::Edit(Edit::ExportTo(path)),
        )
    }

    fn start_export(&mut self, mut output: PathBuf) {
        let (Some(source), Some(recording)) = (&self.path, &self.recording) else {
            return;
        };
        if output.extension().is_none() {
            output.set_extension(EXPORT_EXTENSION);
        }
        self.editor.exported = None;
        self.editor.export = Some(ExportProgress {
            job: Export::start(source.clone(), recording.clone(), output),
            fraction: 0.0,
            started: Instant::now(),
        });
    }

    pub(super) fn poll_export(&mut self) {
        let Some(progress) = self.editor.export.as_mut() else {
            return;
        };
        let events: Vec<_> = progress.job.events.try_iter().collect();
        for event in events {
            match event {
                ExportEvent::Progress(fraction) => {
                    if let Some(progress) = self.editor.export.as_mut() {
                        progress.fraction = fraction;
                    }
                }
                ExportEvent::Finished(path) => {
                    self.editor.export = None;
                    self.editor.exported = Some(path);
                }
                ExportEvent::Cancelled => self.editor.export = None,
                ExportEvent::Failed(error) => {
                    self.editor.export = None;
                    self.error = Some(error);
                }
            }
        }
    }
}
