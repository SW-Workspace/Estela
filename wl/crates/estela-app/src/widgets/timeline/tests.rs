use iced::{widget::canvas::Program, Point, Size};

use estela_engine::api::ZoomMode;

use super::*;

const SECOND: i64 = 1_000_000_000;
const CLIP_MIDDLE: f32 = RULER_HEIGHT + CLIP_HEIGHT / 2.0;
const ZOOM_MIDDLE: f32 = RULER_HEIGHT + CLIP_HEIGHT + ROW_SPACING + ZOOM_HEIGHT / 2.0;
/// Offsets the widget so window and widget positions differ.
const ORIGIN: Point = Point::new(50.0, 300.0);

fn range(start: i64, end: i64) -> TimeRange {
    TimeRange {
        start: Time(start * SECOND),
        end: Time(end * SECOND),
    }
}

fn zoom(start: i64, end: i64) -> Zoom {
    Zoom {
        id: ElementId::new(),
        range: range(start, end),
        level: 2.0,
        mode: ZoomMode::FollowCursor,
    }
}

/// Ten seconds at 100 pixels per second.
fn timeline(zooms: &[Zoom]) -> Timeline<'_> {
    Timeline {
        duration: Time(10 * SECOND),
        playhead: Time(4 * SECOND),
        kept: range(0, 10),
        zooms,
        selected: None,
        clip_label: "Video",
    }
}

fn drag_pointer(view: &Timeline<'_>, from: (f32, f32), to: f32) -> Vec<TimelineEdit> {
    let bounds = Rectangle::new(ORIGIN, Size::new(1_000.0 + 2.0 * SIDE_PADDING, 106.0));
    let at = |x: f32| Point::new(ORIGIN.x + SIDE_PADDING + x, ORIGIN.y + from.1);
    let events = [
        (mouse::Event::ButtonPressed(mouse::Button::Left), at(from.0)),
        (mouse::Event::CursorMoved { position: at(to) }, at(to)),
        (mouse::Event::ButtonReleased(mouse::Button::Left), at(to)),
    ];
    let mut state = None;
    events
        .into_iter()
        .filter_map(|(event, position)| {
            let cursor = mouse::Cursor::Available(position);
            let action = view.update(&mut state, &Event::Mouse(event), bounds, cursor)?;
            match action.into_inner().0? {
                Message::Edit(Edit::Timeline(edit)) => Some(edit),
                _ => None,
            }
        })
        .collect()
}

#[test]
fn clicking_the_clip_moves_the_playhead() {
    let edits = drag_pointer(&timeline(&[]), (250.0, CLIP_MIDDLE), 700.0);
    assert_eq!(
        edits,
        [
            TimelineEdit::Scrub(Time(SECOND * 5 / 2)),
            TimelineEdit::Scrub(Time(7 * SECOND)),
            TimelineEdit::Drop,
        ]
    );
}

#[test]
fn dragging_a_clip_edge_trims_and_snaps_to_the_playhead() {
    let edits = drag_pointer(&timeline(&[]), (2.0, CLIP_MIDDLE), 397.0);
    assert_eq!(
        edits,
        [
            TimelineEdit::Grab(None),
            TimelineEdit::Trim(range(4, 10)),
            TimelineEdit::Drop,
        ]
    );
}

#[test]
fn zooms_move_until_they_touch_their_neighbor() {
    let zooms = [zoom(1, 3), zoom(6, 8)];
    let edits = drag_pointer(&timeline(&zooms), (200.0, ZOOM_MIDDLE), 900.0);
    assert_eq!(
        edits,
        [
            TimelineEdit::Grab(Some(zooms[0].id)),
            TimelineEdit::Zoom(zooms[0].id, range(4, 6)),
            TimelineEdit::Drop,
        ]
    );
}

#[test]
fn moving_without_pressing_changes_nothing() {
    let view = timeline(&[]);
    let mut state = None;
    let position = Point::new(400.0, 350.0);
    let action = view.update(
        &mut state,
        &Event::Mouse(mouse::Event::CursorMoved { position }),
        Rectangle::new(ORIGIN, Size::new(1_032.0, 106.0)),
        mouse::Cursor::Available(position),
    );
    assert!(action.is_none());
}
