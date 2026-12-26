use estela_model::TimeRange;

use crate::layout::Scale;

const INNER_REACH: f64 = 10.0;
const OUTER_REACH: f64 = 5.0;
/// Narrow blocks keep a third of their width to be moved.
const EDGE_SHARE: f64 = 1.0 / 3.0;

/// The part of a block under the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Start,
    Body,
    End,
}

pub fn part_at(scale: &Scale, range: TimeRange, x: f64) -> Option<Part> {
    let (start, end) = (scale.x_at(range.start), scale.x_at(range.end));
    if x < start - OUTER_REACH || x > end + OUTER_REACH {
        return None;
    }
    let inner = INNER_REACH.min((end - start) * EDGE_SHARE);
    if x <= start + inner {
        return Some(Part::Start);
    }
    if x >= end - inner {
        return Some(Part::End);
    }
    Some(Part::Body)
}

#[cfg(test)]
mod tests {
    use estela_model::Time;

    use super::*;

    #[test]
    fn finds_edges_and_body_even_in_narrow_blocks() {
        let scale = Scale::new(100.0, Time(100));
        let range = |start, end| TimeRange {
            start: Time(start),
            end: Time(end),
        };
        let wide = range(20, 80);
        assert_eq!(part_at(&scale, wide, 10.0), None);
        assert_eq!(part_at(&scale, wide, 17.0), Some(Part::Start));
        assert_eq!(part_at(&scale, wide, 50.0), Some(Part::Body));
        assert_eq!(part_at(&scale, wide, 83.0), Some(Part::End));
        let narrow = range(50, 56);
        assert_eq!(part_at(&scale, narrow, 51.0), Some(Part::Start));
        assert_eq!(part_at(&scale, narrow, 53.0), Some(Part::Body));
        assert_eq!(part_at(&scale, narrow, 55.0), Some(Part::End));
    }
}
