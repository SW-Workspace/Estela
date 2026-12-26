use estela_model::{Time, TimeRange};

use crate::hit::Part;

/// Moves a block or one of its edges without leaving `limits`.
pub fn drag(
    range: TimeRange,
    part: Part,
    offset: Time,
    limits: TimeRange,
    minimum: Time,
) -> TimeRange {
    let (start, end) = (range.start.0, range.end.0);
    let (first, last) = (limits.start.0, limits.end.0);
    match part {
        Part::Start => TimeRange {
            start: Time((start + offset.0).clamp(first, (end - minimum.0).max(first))),
            end: range.end,
        },
        Part::End => TimeRange {
            start: range.start,
            end: Time((end + offset.0).clamp((start + minimum.0).min(last), last)),
        },
        Part::Body => {
            let offset = offset.0.min(last - end).max(first - start);
            TimeRange {
                start: Time(start + offset),
                end: Time(end + offset),
            }
        }
    }
}

/// Returns the free space a block can use between its neighbors.
pub fn free_space(
    range: TimeRange,
    neighbors: impl Iterator<Item = TimeRange>,
    whole: TimeRange,
) -> TimeRange {
    neighbors.fold(whole, |mut free, other| {
        if other.end <= range.start {
            free.start = free.start.max(other.end);
        } else if other.start >= range.end {
            free.end = free.end.min(other.start);
        }
        free
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(start: i64, end: i64) -> TimeRange {
        TimeRange {
            start: Time(start),
            end: Time(end),
        }
    }

    #[test]
    fn dragging_respects_limits_and_the_minimum_length() {
        let block = range(40, 60);
        let moved = |part, offset| drag(block, part, Time(offset), range(10, 90), Time(5));
        assert_eq!(moved(Part::Start, -100), range(10, 60));
        assert_eq!(moved(Part::Start, 100), range(55, 60));
        assert_eq!(moved(Part::End, 100), range(40, 90));
        assert_eq!(moved(Part::End, -100), range(40, 45));
        assert_eq!(moved(Part::Body, 100), range(70, 90));
        assert_eq!(moved(Part::Body, -100), range(10, 30));
    }

    #[test]
    fn a_recording_shorter_than_the_minimum_does_not_panic() {
        let whole = range(0, 3);
        assert_eq!(drag(whole, Part::Start, Time(2), whole, Time(5)), whole);
        assert_eq!(drag(whole, Part::End, Time(-2), whole, Time(5)), whole);
    }

    #[test]
    fn free_space_ends_at_the_closest_neighbors() {
        let others = [range(0, 10), range(20, 30), range(70, 80), range(90, 95)];
        let free = free_space(range(40, 60), others.into_iter(), range(0, 100));
        assert_eq!(free, range(30, 70));
    }
}
