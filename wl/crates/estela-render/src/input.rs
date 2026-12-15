use estela_model::{CameraOverlay, Point, Style};
use estela_motion::camera::Camera;

/// Tightly packed sRGB RGBA pixels.
#[derive(Debug, Clone, Copy)]
pub struct Image<'a> {
    pub rgba: &'a [u8],
    pub size: (u32, u32),
}

#[derive(Debug, Clone, Copy)]
pub struct CameraLayer<'a> {
    pub image: Image<'a>,
    pub overlay: CameraOverlay,
}

/// Everything needed to draw one output frame.
#[derive(Debug, Clone, Copy)]
pub struct Scene<'a> {
    pub canvas: (u32, u32),
    pub screen: Image<'a>,
    /// Zoom center and scale in source pixels.
    pub view: Camera,
    /// Cursor tip in source pixels when it should be drawn.
    pub cursor: Option<Point>,
    pub style: Style,
    pub camera: Option<CameraLayer<'a>>,
}
