use iced::{
    mouse,
    widget::canvas::{self, Action, Canvas, Event},
    Element, Length, Rectangle, Renderer, Theme,
};

use estela_engine::api::{
    timeline::{drag, free_space, part_at, snap_offset, Part, Scale},
    Activation, ElementId, Time, TimeRange, Zoom,
};

use crate::{
    app::App,
    message::{Edit, Message, TimelineEdit},
};

mod draw;

const SIDE_PADDING: f32 = 16.0;
const RULER_HEIGHT: f32 = 24.0;
const CLIP_HEIGHT: f32 = 40.0;
const ZOOM_HEIGHT: f32 = 26.0;
const ROW_SPACING: f32 = 6.0;
const BOTTOM_PADDING: f32 = 10.0;
const SNAP_REACH: f64 = 8.0;
const MINIMUM_LENGTH: Time = Time(100_000_000);

/// An editable view of the kept range, the zooms and the playhead.
struct Timeline<'a> {
    duration: Time,
    playhead: Time,
    kept: TimeRange,
    zooms: &'a [Zoom],
    selected: Option<ElementId>,
    clip_label: &'a str,
}

pub(crate) fn view(app: &App) -> Element<'_, Message> {
    let Some(recording) = &app.recording else {
        return iced::widget::space().into();
    };
    let zooms = match recording.edit.autozoom {
        Activation::Enabled => &recording.zooms[..],
        Activation::Disabled => &[],
    };
    let mut height = RULER_HEIGHT + CLIP_HEIGHT + BOTTOM_PADDING;
    if !zooms.is_empty() {
        height += ROW_SPACING + ZOOM_HEIGHT;
    }
    Canvas::new(Timeline {
        duration: recording.duration,
        playhead: app.playhead(),
        kept: app.kept_range(),
        zooms,
        selected: app.editor.selected_zoom,
        clip_label: app.strings.get("timeline-clip"),
    })
    .width(Length::Fill)
    .height(height)
    .into()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Target {
    Playhead,
    Kept(Part),
    Zoom(ElementId, TimeRange, Part),
}

#[derive(Debug, Clone)]
enum Gesture {
    Scrub,
    Drag(Drag),
}

/// What was grabbed and everything that limits its movement.
#[derive(Debug, Clone)]
struct Drag {
    zoom: Option<ElementId>,
    part: Part,
    origin: Time,
    range: TimeRange,
    limits: TimeRange,
    snaps: Vec<Time>,
}

impl Timeline<'_> {
    fn scale(&self, bounds: Rectangle) -> Scale {
        Scale::new(f64::from(bounds.width - 2.0 * SIDE_PADDING), self.duration)
    }

    fn target(&self, bounds: Rectangle, point: iced::Point) -> Target {
        let scale = self.scale(bounds);
        let x = f64::from(point.x - SIDE_PADDING);
        let clip_bottom = RULER_HEIGHT + CLIP_HEIGHT;
        if point.y >= RULER_HEIGHT && point.y <= clip_bottom {
            return match part_at(&scale, self.kept, x) {
                Some(Part::Body) | None => Target::Playhead,
                Some(edge) => Target::Kept(edge),
            };
        }
        if point.y < clip_bottom + ROW_SPACING {
            return Target::Playhead;
        }
        self.zooms
            .iter()
            .find_map(|zoom| {
                part_at(&scale, zoom.range, x).map(|part| Target::Zoom(zoom.id, zoom.range, part))
            })
            .unwrap_or(Target::Playhead)
    }

    fn press(&self, bounds: Rectangle, point: iced::Point) -> (Gesture, TimelineEdit) {
        let scale = self.scale(bounds);
        let origin = scale.time_at(f64::from(point.x - SIDE_PADDING));
        let whole = scale.whole();
        match self.target(bounds, point) {
            Target::Playhead => (Gesture::Scrub, TimelineEdit::Scrub(origin)),
            Target::Kept(part) => {
                let mut snaps = vec![self.playhead];
                snaps.extend(self.zoom_ranges().flat_map(|zoom| [zoom.start, zoom.end]));
                let drag = Drag {
                    zoom: None,
                    part,
                    origin,
                    range: self.kept,
                    limits: whole,
                    snaps,
                };
                (Gesture::Drag(drag), TimelineEdit::Grab(None))
            }
            Target::Zoom(id, range, part) => {
                let drag = Drag {
                    zoom: Some(id),
                    part,
                    origin,
                    range,
                    limits: free_space(range, self.zoom_ranges(), whole),
                    snaps: vec![self.playhead, self.kept.start, self.kept.end],
                };
                (Gesture::Drag(drag), TimelineEdit::Grab(Some(id)))
            }
        }
    }

    fn zoom_ranges(&self) -> impl Iterator<Item = TimeRange> + '_ {
        self.zooms.iter().map(|zoom| zoom.range)
    }
}

impl Drag {
    fn moved(&self, scale: &Scale, time: Time) -> TimelineEdit {
        let offset = Time(time.0 - self.origin.0);
        let reach = scale.span(SNAP_REACH);
        let offset = snap_offset(self.range, self.part, offset, &self.snaps, reach);
        let range = drag(self.range, self.part, offset, self.limits, MINIMUM_LENGTH);
        match self.zoom {
            Some(id) => TimelineEdit::Zoom(id, range),
            None => TimelineEdit::Trim(range),
        }
    }
}

fn publish(edit: TimelineEdit) -> Option<Action<Message>> {
    Some(Action::publish(Message::Edit(Edit::Timeline(edit))).and_capture())
}

impl canvas::Program<Message> for Timeline<'_> {
    type State = Option<Gesture>;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let (gesture, edit) = self.press(bounds, cursor.position_in(bounds)?);
                *state = Some(gesture);
                publish(edit)
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let scale = self.scale(bounds);
                let time = scale.time_at(f64::from(position.x - bounds.x - SIDE_PADDING));
                publish(match state.as_ref()? {
                    Gesture::Scrub => TimelineEdit::Scrub(time),
                    Gesture::Drag(drag) => drag.moved(&scale, time),
                })
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.take()?;
                publish(TimelineEdit::Drop)
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        vec![draw::timeline(self, renderer, bounds)]
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        let part = match state {
            Some(Gesture::Scrub) => return mouse::Interaction::Pointer,
            Some(Gesture::Drag(drag)) if drag.part == Part::Body => {
                return mouse::Interaction::Grabbing;
            }
            Some(Gesture::Drag(drag)) => drag.part,
            None => match cursor.position_in(bounds) {
                Some(point) => match self.target(bounds, point) {
                    Target::Playhead => return mouse::Interaction::Pointer,
                    Target::Kept(part) | Target::Zoom(_, _, part) => part,
                },
                None => return mouse::Interaction::default(),
            },
        };
        match part {
            Part::Body => mouse::Interaction::Grab,
            Part::Start | Part::End => mouse::Interaction::ResizingHorizontally,
        }
    }
}

#[cfg(test)]
mod tests;
