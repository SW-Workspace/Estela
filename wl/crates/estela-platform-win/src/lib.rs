#![cfg(windows)]
pub mod adapter;
pub mod camera;
pub mod caps;
pub mod capture;
pub mod clock;
pub mod cursor;
pub mod encoding;
pub mod input;
pub mod interop;
pub mod microphone;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Windows media backend failed: {0}")]
    Backend(String),
    #[error(transparent)]
    Native(#[from] windows::core::Error),
    #[error("Operation not implemented")]
    NotImplemented,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
pub type Result<T> = std::result::Result<T, Error>;
pub mod window;
