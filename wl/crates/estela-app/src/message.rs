use std::path::PathBuf;

use estela_engine::{
    api::{Backdrop, CameraShape, ElementId, Recording, Source, SourceKind, Time, TimeRange},
    recording::{CameraDevice, MicrophoneDevice, MicrophoneInput},
};

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    OpenedWindow(iced::window::Id),
    PreviewMonitor(iced::window::Id, Option<iced::Size>),
    Configured(Result<bool, String>),
    Scale(iced::window::Id, f32),
    ChooseSource,
    Moved(iced::window::Id, iced::Point),
    Sources(std::result::Result<Vec<Source>, String>),
    Refresh,
    Microphones(Result<Vec<MicrophoneDevice>, String>),
    Microphone(MicrophoneInput),
    Cameras(Result<Vec<CameraDevice>, String>),
    /// Selects a webcam ID, or turns the camera off.
    Camera(Option<String>),
    ToggleSystemAudio,
    TogglePopover(crate::app::Popover),
    DismissPopover,
    Hint(Option<&'static str>),
    RetryShortcuts,
    Kind(SourceKind),
    Source(Source),
    Fps(u32),
    Countdown(bool),
    Record,
    Start,
    Pause,
    Stop,
    Restart,
    Cancel,
    Drag,
    Close,
    Dismiss,
    New,
    Open,
    Picked(Option<PathBuf>),
    Loaded(PathBuf, std::result::Result<Box<Recording>, String>),
    Play,
    Step(i32),
    AutoZoom(bool),
    Fullscreen,
    Edit(Edit),
}

/// Changes made in the editor window.
#[derive(Debug, Clone)]
pub enum Edit {
    Tab(crate::app::EditorTab),
    Backdrop(Backdrop),
    Padding(f64),
    CameraVisible(bool),
    CameraShape(CameraShape),
    CameraSize(f64),
    /// Ends a slider change so it can be undone.
    Settle,
    /// Pointer position over the preview, as fractions of the canvas.
    Pointer(iced::Point),
    Press,
    Release,
    /// The pointer left the preview.
    Leave,
    /// Mouse wheel notches turned over the preview.
    Scroll(f32),
    Microphone(bool),
    SystemAudio(bool),
    Timeline(TimelineEdit),
    Export,
    ExportTo(Option<PathBuf>),
    CancelExport,
    DismissExport,
}

/// Pointer gestures and commands on the editor timeline.
#[derive(Debug, Clone, PartialEq)]
pub enum TimelineEdit {
    Scrub(Time),
    /// Moves the playhead once, without a drag.
    Seek(Time),
    /// Starts a drag on a zoom, or on the kept range without one.
    Grab(Option<ElementId>),
    Trim(TimeRange),
    Zoom(ElementId, TimeRange),
    /// Ends the gesture and makes its result undoable.
    Drop,
    RemoveZoom,
    Undo,
    Redo,
}
