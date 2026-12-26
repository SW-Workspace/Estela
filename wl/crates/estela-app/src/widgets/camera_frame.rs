//! Outline that shows the camera can be moved and resized.

use iced::{
    mouse,
    widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke},
    Element, Point, Rectangle, Renderer, Size, Theme,
};

use estela_engine::api::CameraShape;

use crate::{app::App, message::Message, theme::tokens};

const STROKE_WIDTH: f32 = 2.0;
/// Matches the rounded camera corners drawn by the renderer.
const CORNER_SHARE: f32 = 0.18;

struct CameraFrame {
    area: Option<Rectangle>,
    shape: CameraShape,
}

/// Draws over a preview of `size` while the camera is hovered or dragged.
pub(crate) fn view(app: &App, size: Size) -> Element<'_, Message> {
    let hovered = app
        .editor
        .pointer
        .is_some_and(|point| app.over_camera(point));
    let area = (hovered || app.editor.drag.is_some())
        .then(|| app.camera_area(size))
        .flatten();
    let shape = app
        .recording
        .as_ref()
        .map_or(CameraShape::Circle, |recording| recording.edit.camera.shape);
    Canvas::new(CameraFrame { area, shape })
        .width(size.width)
        .height(size.height)
        .into()
}

impl canvas::Program<Message> for CameraFrame {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        if let Some(area) = self.area {
            let stroke = Stroke::default()
                .with_color(tokens::ACCENT)
                .with_width(STROKE_WIDTH);
            frame.stroke(&outline(area, self.shape), stroke);
        }
        vec![frame.into_geometry()]
    }
}

fn outline(area: Rectangle, shape: CameraShape) -> Path {
    let side = area.width.min(area.height);
    match shape {
        CameraShape::Circle => {
            Path::circle(Point::new(area.center_x(), area.center_y()), side / 2.0)
        }
        CameraShape::Rounded => {
            Path::rounded_rectangle(area.position(), area.size(), (side * CORNER_SHARE).into())
        }
    }
}
