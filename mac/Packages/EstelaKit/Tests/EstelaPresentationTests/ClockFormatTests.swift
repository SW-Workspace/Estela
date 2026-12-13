@testable import EstelaPresentation
import Testing

struct ClockFormatTests {
    @Test func formatsHoursMinutesAndSeconds() {
        #expect(ClockFormat.hoursMinutesSeconds(3_725.9) == "01:02:05")
        #expect(ClockFormat.hoursMinutesSeconds(-4) == "00:00:00")
        #expect(ClockFormat.hoursMinutesSeconds(.nan) == "00:00:00")
    }

    @Test func formatsMinutesAndSeconds() {
        #expect(ClockFormat.minutesSeconds(125) == "02:05")
    }
}
