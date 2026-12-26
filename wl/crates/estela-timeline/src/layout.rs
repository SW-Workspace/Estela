use estela_model::{Time, TimeRange};

const NANOS_PER_SECOND: i64 = 1_000_000_000;
const TICK_STEPS: [i64; 12] = [
    NANOS_PER_SECOND / 10,
    NANOS_PER_SECOND / 2,
    NANOS_PER_SECOND,
    2 * NANOS_PER_SECOND,
    5 * NANOS_PER_SECOND,
    10 * NANOS_PER_SECOND,
    15 * NANOS_PER_SECOND,
    30 * NANOS_PER_SECOND,
    60 * NANOS_PER_SECOND,
    120 * NANOS_PER_SECOND,
    300 * NANOS_PER_SECOND,
    600 * NANOS_PER_SECOND,
];

/// Converts between recording time and horizontal pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    width: f64,
    duration: Time,
}

impl Scale {
    pub fn new(width: f64, duration: Time) -> Self {
        Self {
            width: width.max(1.0),
            duration: Time(duration.0.max(1)),
        }
    }

    pub fn x_at(&self, time: Time) -> f64 {
        time.0 as f64 / self.duration.0 as f64 * self.width
    }

    /// Returns the time at a position, kept inside the recording.
    pub fn time_at(&self, x: f64) -> Time {
        Time(self.span(x).0.clamp(0, self.duration.0))
    }

    /// Returns the signed time covered by a horizontal distance.
    pub fn span(&self, pixels: f64) -> Time {
        Time((pixels / self.width * self.duration.0 as f64).round() as i64)
    }

    /// Returns the ruler interval that keeps labels `spacing` pixels apart.
    pub fn tick_step(&self, spacing: f64) -> Time {
        let needed = self.span(spacing).0;
        let largest = TICK_STEPS[TICK_STEPS.len() - 1];
        TICK_STEPS
            .into_iter()
            .find(|step| *step >= needed)
            .map_or_else(|| Time((needed / largest + 1) * largest), Time)
    }

    pub fn whole(&self) -> TimeRange {
        TimeRange {
            start: Time(0),
            end: self.duration,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_round_trip_and_stay_inside_the_recording() {
        let scale = Scale::new(200.0, Time(10 * NANOS_PER_SECOND));
        let time = Time(5 * NANOS_PER_SECOND);
        assert_eq!(scale.x_at(time), 100.0);
        assert_eq!(scale.time_at(100.0), time);
        assert_eq!(scale.time_at(-20.0), Time(0));
        assert_eq!(scale.time_at(900.0), scale.whole().end);
    }

    #[test]
    fn ticks_never_get_closer_than_the_spacing() {
        for seconds in [1, 12, 90, 3_600, 90_000] {
            let scale = Scale::new(800.0, Time(seconds * NANOS_PER_SECOND));
            assert!(scale.x_at(scale.tick_step(70.0)) >= 69.9, "{seconds}");
        }
    }
}
