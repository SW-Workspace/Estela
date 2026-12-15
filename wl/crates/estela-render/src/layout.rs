use estela_model::{Backdrop, CameraOverlay, Style};

/// Fraction of the content height used for rounded content corners.
const CONTENT_RADIUS: f32 = 0.018;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x <= self.x + self.width && y <= self.y + self.height
    }
}

/// Places the recording inside the canvas, preserving its aspect ratio.
pub fn content_rect(canvas: (u32, u32), source: (u32, u32), style: &Style) -> Rect {
    let (canvas_width, canvas_height) = (canvas.0 as f32, canvas.1 as f32);
    let padding = match style.backdrop {
        Backdrop::Original => 0.0,
        Backdrop::Gradient(_) => style.padding as f32 * canvas_width.min(canvas_height),
    };
    let available_width = (canvas_width - padding * 2.0).max(1.0);
    let available_height = (canvas_height - padding * 2.0).max(1.0);
    let scale =
        (available_width / source.0.max(1) as f32).min(available_height / source.1.max(1) as f32);
    let width = source.0 as f32 * scale;
    let height = source.1 as f32 * scale;
    Rect {
        x: (canvas_width - width) / 2.0,
        y: (canvas_height - height) / 2.0,
        width,
        height,
    }
}

pub fn content_radius(style: &Style, content: &Rect) -> f32 {
    match style.backdrop {
        Backdrop::Original => 0.0,
        Backdrop::Gradient(_) => content.height * CONTENT_RADIUS,
    }
}

/// Returns the square box of the camera overlay, kept inside the canvas.
pub fn camera_rect(canvas: (u32, u32), overlay: &CameraOverlay) -> Rect {
    let (canvas_width, canvas_height) = (canvas.0 as f32, canvas.1 as f32);
    let edge = (overlay.size as f32 * canvas_height)
        .min(canvas_width)
        .min(canvas_height);
    let x = overlay.center.x as f32 * canvas_width - edge / 2.0;
    let y = overlay.center.y as f32 * canvas_height - edge / 2.0;
    Rect {
        x: x.clamp(0.0, canvas_width - edge),
        y: y.clamp(0.0, canvas_height - edge),
        width: edge,
        height: edge,
    }
}

#[cfg(test)]
mod tests {
    use estela_model::{Gradient, Point};

    use super::*;

    #[test]
    fn padding_preserves_aspect_and_centers_the_recording() {
        let style = Style {
            backdrop: Backdrop::Gradient(Gradient::Aurora),
            padding: 0.1,
        };
        let rect = content_rect((1920, 1080), (1920, 1080), &style);
        assert!((rect.height - 864.0).abs() < 0.01);
        assert!((rect.width - 1536.0).abs() < 0.01);
        assert!((rect.x - 192.0).abs() < 0.01);
        let original = Style {
            backdrop: Backdrop::Original,
            ..style
        };
        let rect = content_rect((1920, 1080), (1920, 1080), &original);
        assert_eq!((rect.x, rect.y, rect.width), (0.0, 0.0, 1920.0));
    }

    #[test]
    fn camera_stays_inside_the_canvas() {
        let overlay = CameraOverlay {
            center: Point { x: 1.0, y: 1.0 },
            size: 0.5,
            ..CameraOverlay::default()
        };
        let rect = camera_rect((1000, 500), &overlay);
        assert_eq!((rect.x, rect.y, rect.width), (750.0, 250.0, 250.0));
    }
}
