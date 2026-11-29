use estela_model::{Event, Point, Time, Zoom, ZoomMode};

use crate::cursor_path;

const TRANSITION: f64 = 580_000_000.0;
const FOLLOW_INTERVAL: i64 = 45_000_000;
const FOLLOW_SAMPLES: i64 = 5;

#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

pub fn sample(zooms: &[Zoom], events: &[Event], time: Time, size: (u32, u32)) -> Camera {
    let center = Point {
        x: f64::from(size.0) / 2.0,
        y: f64::from(size.1) / 2.0,
    };
    let Some(zoom) = zooms
        .iter()
        .find(|zoom| time >= zoom.range.start && time <= zoom.range.end)
    else {
        return Camera {
            x: center.x,
            y: center.y,
            scale: 1.0,
        };
    };
    let transition = TRANSITION.min((zoom.range.end.0 - zoom.range.start.0) as f64 / 2.0);
    let edge = (time.0 - zoom.range.start.0).min(zoom.range.end.0 - time.0);
    let progress = (edge as f64 / transition.max(1.0)).clamp(0.0, 1.0);
    let ease = progress * progress * progress * (progress * (6.0 * progress - 15.0) + 10.0);
    let scale = 1.0 + (zoom.level - 1.0) * ease;
    let focus = match zoom.mode {
        ZoomMode::Manual { center } => center,
        ZoomMode::Auto | ZoomMode::FollowCursor => follow(events, time, size).unwrap_or(center),
    };
    let half_width = center.x / scale;
    let half_height = center.y / scale;
    Camera {
        x: focus.x.clamp(half_width, f64::from(size.0) - half_width),
        y: focus.y.clamp(half_height, f64::from(size.1) - half_height),
        scale,
    }
}

fn follow(events: &[Event], time: Time, size: (u32, u32)) -> Option<Point> {
    let mut total = 0.0;
    let mut focus = Point::default();
    for offset in 0..FOLLOW_SAMPLES {
        let sample_time = Time(time.0.saturating_sub(offset * FOLLOW_INTERVAL));
        if let Some(point) = cursor_path::position(events, sample_time, size) {
            let weight = (FOLLOW_SAMPLES - offset) as f64;
            focus.x += point.x * weight;
            focus.y += point.y * weight;
            total += weight;
        }
    }
    if total == 0.0 {
        return cursor_path::last_visible(events, time, size);
    }
    Some(Point {
        x: focus.x / total,
        y: focus.y / total,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use estela_model::{ElementId, EventKind, TimeRange};

    #[test]
    fn short_zoom_reaches_its_level_without_losing_a_stationary_cursor() {
        let zooms = [Zoom {
            id: ElementId::new(),
            range: TimeRange {
                start: Time(3_000_000_000),
                end: Time(3_400_000_000),
            },
            level: 2.0,
            mode: ZoomMode::FollowCursor,
        }];
        let events = [Event {
            t: Time(0),
            kind: EventKind::Move { x: 70, y: 40 },
        }];
        let first = sample(&zooms, &events, Time(3_000_000_000), (100, 80));
        let peak = sample(&zooms, &events, Time(3_200_000_000), (100, 80));
        let last = sample(&zooms, &events, Time(3_400_000_000), (100, 80));
        assert_eq!((first.x, first.y, first.scale), (50.0, 40.0, 1.0));
        assert_eq!((peak.x, peak.y, peak.scale), (70.0, 40.0, 2.0));
        assert_eq!((last.x, last.y, last.scale), (50.0, 40.0, 1.0));
    }
}
