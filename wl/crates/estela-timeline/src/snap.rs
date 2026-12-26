use estela_model::{Time, TimeRange};

use crate::hit::Part;

/// Adjusts a drag so the moved edge lands on the closest target in reach.
pub fn snap_offset(
    range: TimeRange,
    part: Part,
    offset: Time,
    targets: &[Time],
    reach: Time,
) -> Time {
    let edges: &[Time] = match part {
        Part::Start => &[range.start],
        Part::End => &[range.end],
        Part::Body => &[range.start, range.end],
    };
    let correction = edges
        .iter()
        .flat_map(|edge| targets.iter().map(|target| target.0 - edge.0 - offset.0))
        .filter(|distance| distance.abs() <= reach.0)
        .min_by_key(|distance| distance.abs());
    Time(offset.0 + correction.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_dragged_edge_snaps_to_the_closest_target() {
        let range = TimeRange {
            start: Time(100),
            end: Time(200),
        };
        let snap = |part, offset| snap_offset(range, part, Time(offset), &[Time(150)], Time(10));
        assert_eq!(snap(Part::Start, 43), Time(50));
        assert_eq!(snap(Part::Start, 30), Time(30));
        assert_eq!(snap(Part::End, -45), Time(-50));
        assert_eq!(snap(Part::Body, 52), Time(50));
        assert_eq!(snap(Part::Body, -52), Time(-50));
    }
}
