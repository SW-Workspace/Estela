#![forbid(unsafe_code)]
pub mod input;
pub mod layout;
pub mod limits;
pub mod passes;
pub mod renderer;

pub use input::{CameraLayer, Image, Scene};
pub use renderer::Renderer;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("GPU rendering failed: {0}")]
    Gpu(String),
    #[error("Invalid render input: {0}")]
    InvalidInput(&'static str),
    #[error("Operation not implemented")]
    NotImplemented,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
pub type Result<T> = std::result::Result<T, Error>;
