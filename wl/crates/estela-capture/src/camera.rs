#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub name: String,
}

/// The native capture API that FFmpeg opens for a webcam.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Video4Linux,
    DirectShow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    pub backend: Backend,
    pub device: String,
}
