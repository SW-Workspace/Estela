use estela_model::{Event, EventKind, Point, Time};

const SMOOTHING_WINDOW: i64 = 65_000_000;
const FRAME_TIME_TOLERANCE: i64 = 1_000;

pub fn position(events: &[Event], time: Time, size: (u32, u32)) -> Option<Point> {
    let cutoff = Time(time.0.saturating_add(FRAME_TIME_TOLERANCE));
    let end = events.partition_point(|event| event.t <= cutoff);
    let current = events[..end]
        .iter()
        .rfind(|event| matches!(event.kind, EventKind::Move { .. }))?;
    let point = visible_position(current, size)?;
    if current.t.0.abs_diff(time.0) <= FRAME_TIME_TOLERANCE as u64
        && events[..end]
            .iter()
            .rev()
            .take_while(|event| event.t >= current.t)
            .any(|event| matches!(event.kind, EventKind::Down { .. }))
    {
        return Some(point);
    }

    let (past, past_weight) = weighted_position(events[..end].iter().rev(), time, size);
    let (future, future_weight) = weighted_position(events[end..].iter(), time, size);
    let total = past_weight + future_weight;
    if total == 0.0 {
        return Some(point);
    }
    Some(Point {
        x: (past.x + future.x) / total,
        y: (past.y + future.y) / total,
    })
}

fn weighted_position<'a>(
    events: impl Iterator<Item = &'a Event>,
    time: Time,
    size: (u32, u32),
) -> (Point, f64) {
    let mut total = 0.0;
    let mut sum = Point::default();
    for event in events {
        let distance = event.t.0.abs_diff(time.0);
        if distance >= SMOOTHING_WINDOW as u64 {
            break;
        }
        match event.kind {
            EventKind::Down { .. } => break,
            EventKind::Move { .. } => {
                let Some(point) = visible_position(event, size) else {
                    break;
                };
                let weight = 1.0 - distance as f64 / SMOOTHING_WINDOW as f64;
                sum.x += point.x * weight;
                sum.y += point.y * weight;
                total += weight;
            }
            _ => {}
        }
    }
    (sum, total)
}

pub(crate) fn last_visible(events: &[Event], time: Time, size: (u32, u32)) -> Option<Point> {
    let end = events.partition_point(|event| event.t <= time);
    events[..end]
        .iter()
        .rev()
        .find_map(|event| visible_position(event, size))
}

fn visible_position(event: &Event, size: (u32, u32)) -> Option<Point> {
    let EventKind::Move { x, y } = event.kind else {
        return None;
    };
    if x < 0 || y < 0 || x as u32 >= size.0 || y as u32 >= size.1 {
        return None;
    }
    Some(Point {
        x: f64::from(x),
        y: f64::from(y),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use estela_model::Button;

    fn movement(millis: i64, x: i32, y: i32) -> Event {
        Event {
            t: Time(millis * 1_000_000),
            kind: EventKind::Move { x, y },
        }
    }

    #[test]
    fn softens_jitter_and_preserves_the_click_position() {
        let events = [
            movement(0, 40, 30),
            movement(30, 55, 29),
            movement(60, 40, 30),
            movement(100, 42, 32),
            Event {
                t: Time(100_000_000),
                kind: EventKind::Down {
                    button: Button::Left,
                },
            },
            movement(130, 70, 55),
        ];
        let smoothed = position(&events, Time(30_000_000), (100, 80)).unwrap();
        assert!((40.0..55.0).contains(&smoothed.x));
        assert_eq!(
            position(&events, Time(99_999_999), (100, 80)),
            Some(Point { x: 42.0, y: 32.0 })
        );
    }

    #[test]
    fn does_not_smooth_across_the_source_boundary() {
        let events = [
            movement(0, 98, 30),
            movement(30, 102, 30),
            movement(60, 5, 30),
        ];
        let before = position(&events, Time(20_000_000), (100, 80)).unwrap();
        assert!((before.x - 98.0).abs() < 1e-9);
        assert!((before.y - 30.0).abs() < 1e-9);
        assert_eq!(position(&events, Time(40_000_000), (100, 80)), None);
        assert_eq!(
            position(&events, Time(60_000_000), (100, 80)),
            Some(Point { x: 5.0, y: 30.0 })
        );
    }
}
