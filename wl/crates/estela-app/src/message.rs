use std::path::PathBuf;

use estela_engine::{
    api::{Backdrop, CameraShape, Recording, Source, SourceKind},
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
    Seek(f64),
    SeekCommit,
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
    /// Pointer position over the preview, as fractions of the canvas.
    Pointer(iced::Point),
    Press,
    Release,
    Microphone(bool),
    SystemAudio(bool),
    TrimStart,
    TrimEnd,
    TrimReset,
    Export,
    ExportTo(Option<PathBuf>),
    CancelExport,
    DismissExport,
}
