use iced::{
    alignment,
    widget::canvas::{Frame, Geometry, Path, Stroke, Text},
    Color, Point, Rectangle, Renderer, Size,
};

use estela_engine::api::{timeline::Scale, Time, TimeRange, Zoom};

use super::{Timeline, CLIP_HEIGHT, ROW_SPACING, RULER_HEIGHT, SIDE_PADDING, ZOOM_HEIGHT};
use crate::theme::tokens;

const PANEL_RADIUS: f32 = 12.0;
const BLOCK_RADIUS: f32 = 6.0;
const LABEL_SIZE: f32 = 11.0;
const LABEL_INSET: f32 = 18.0;
/// Estimated width of one label character.
const CHARACTER_WIDTH: f32 = 6.5;
const TICK_SPACING: f64 = 70.0;
const TICK_HEIGHT: f32 = 5.0;
const TICK_LABEL_GAP: f32 = 4.0;
const HANDLE_WIDTH: f32 = 8.0;
const GRIP_HEIGHT: f32 = 12.0;
const PLAYHEAD_WIDTH: f32 = 2.0;
const PLAYHEAD_KNOB: f32 = 5.0;
const NANOS_PER_SECOND: i64 = 1_000_000_000;
const NANOS_PER_TENTH: i64 = NANOS_PER_SECOND / 10;

pub(super) fn timeline(view: &Timeline<'_>, renderer: &Renderer, bounds: Rectangle) -> Geometry {
    let mut frame = Frame::new(renderer, bounds.size());
    let scale = view.scale(bounds);
    let panel = Path::rounded_rectangle(Point::ORIGIN, bounds.size(), PANEL_RADIUS.into());
    frame.fill(&panel, tokens::SURFACE);
    ruler(&mut frame, &scale);
    clip(&mut frame, &scale, view);
    for zoom in view.zooms {
        zoom_block(&mut frame, &scale, zoom, view.selected == Some(zoom.id));
    }
    playhead(&mut frame, &scale, view.playhead, bounds.height);
    frame.into_geometry()
}

fn ruler(frame: &mut Frame, scale: &Scale) {
    let step = scale.tick_step(TICK_SPACING).0;
    let end = scale.whole().end.0;
    let mut time = 0;
    while time <= end {
        let x = x_at(scale, Time(time));
        let tick = Point::new(x, RULER_HEIGHT - TICK_HEIGHT);
        frame.fill_rectangle(tick, Size::new(1.0, TICK_HEIGHT), tokens::BORDER);
        let label = timestamp(Time(time), step < NANOS_PER_SECOND);
        if x + text_width(&label) < frame.width() {
            let position = Point::new(x + TICK_LABEL_GAP, RULER_HEIGHT / 2.0 - 1.0);
            write(frame, label, position, tokens::SECONDARY);
        }
        time += step;
    }
}

fn clip(frame: &mut Frame, scale: &Scale, view: &Timeline<'_>) {
    let whole = block(scale, scale.whole(), RULER_HEIGHT, CLIP_HEIGHT);
    fill_block(frame, whole, tokens::ELEVATED);
    let kept = block(scale, view.kept, RULER_HEIGHT, CLIP_HEIGHT);
    fill_block(frame, kept, tokens::SELECTED);
    outline(frame, kept, tokens::ACCENT);
    handles(frame, kept, tokens::ACCENT);
    let length = Time(view.kept.end.0 - view.kept.start.0);
    let label = format!("{}  {}", view.clip_label, timestamp(length, true));
    label_block(frame, kept, label, tokens::TEXT);
}

fn zoom_block(frame: &mut Frame, scale: &Scale, zoom: &Zoom, selected: bool) {
    let top = RULER_HEIGHT + CLIP_HEIGHT + ROW_SPACING;
    let area = block(scale, zoom.range, top, ZOOM_HEIGHT);
    fill_block(frame, area, tokens::WARNING.scale_alpha(0.22));
    let edge = if selected {
        tokens::TEXT
    } else {
        tokens::WARNING.scale_alpha(0.7)
    };
    outline(frame, area, edge);
    if selected {
        handles(frame, area, tokens::TEXT);
    }
    let label = format!("{:.1}×", zoom.level);
    label_block(frame, area, label, tokens::WARNING);
}

fn playhead(frame: &mut Frame, scale: &Scale, time: Time, height: f32) {
    let x = x_at(scale, time);
    frame.fill_rectangle(
        Point::new(x - PLAYHEAD_WIDTH / 2.0, PLAYHEAD_KNOB),
        Size::new(PLAYHEAD_WIDTH, height - 2.0 * PLAYHEAD_KNOB),
        tokens::TEXT,
    );
    let knob = Path::circle(Point::new(x, PLAYHEAD_KNOB + 1.0), PLAYHEAD_KNOB);
    frame.fill(&knob, tokens::TEXT);
}

fn x_at(scale: &Scale, time: Time) -> f32 {
    SIDE_PADDING + scale.x_at(time) as f32
}

fn block(scale: &Scale, range: TimeRange, top: f32, height: f32) -> Rectangle {
    let start = x_at(scale, range.start);
    let width = (x_at(scale, range.end) - start).max(1.0);
    Rectangle::new(Point::new(start, top), Size::new(width, height))
}

fn shape(area: Rectangle) -> Path {
    let radius = BLOCK_RADIUS.min(area.width / 2.0);
    Path::rounded_rectangle(area.position(), area.size(), radius.into())
}

fn fill_block(frame: &mut Frame, area: Rectangle, color: Color) {
    frame.fill(&shape(area), color);
}

fn outline(frame: &mut Frame, area: Rectangle, color: Color) {
    let stroke = Stroke::default().with_color(color).with_width(1.5);
    frame.stroke(&shape(area), stroke);
}

fn handles(frame: &mut Frame, area: Rectangle, color: Color) {
    let width = HANDLE_WIDTH.min(area.width / 2.0);
    let grip = GRIP_HEIGHT.min(area.height / 2.0);
    for x in [area.x, area.x + area.width - width] {
        let handle = Rectangle::new(Point::new(x, area.y), Size::new(width, area.height));
        fill_block(frame, handle, color);
        frame.fill_rectangle(
            Point::new(x + width / 2.0 - 0.5, area.center_y() - grip / 2.0),
            Size::new(1.0, grip),
            tokens::BASE,
        );
    }
}

fn label_block(frame: &mut Frame, area: Rectangle, label: String, color: Color) {
    // Canvas text is not clipped, so labels that do not fit are skipped.
    if text_width(&label) + 2.0 * LABEL_INSET > area.width {
        return;
    }
    let position = Point::new(area.x + LABEL_INSET, area.center_y());
    write(frame, label, position, color);
}

fn write(frame: &mut Frame, content: String, position: Point, color: Color) {
    frame.fill_text(Text {
        content,
        position,
        color,
        size: LABEL_SIZE.into(),
        align_y: alignment::Vertical::Center,
        ..Default::default()
    });
}

fn text_width(label: &str) -> f32 {
    label.chars().count() as f32 * CHARACTER_WIDTH
}

fn timestamp(time: Time, tenths: bool) -> String {
    let seconds = time.0 / NANOS_PER_SECOND;
    let mut label = format!("{:02}:{:02}", seconds / 60, seconds % 60);
    if tenths {
        label += &format!(".{}", time.0 % NANOS_PER_SECOND / NANOS_PER_TENTH);
    }
    label
}
