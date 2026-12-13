@testable import EstelaDomain
import Testing

struct RecordingTimelineTests {
    @Test func removesPausedIntervals() {
        var timeline = RecordingTimeline()
        timeline.begin(at: seconds(10))
        #expect(timeline.recordedTime(at: seconds(11)) == seconds(1))
        timeline.pause(at: seconds(12))
        #expect(timeline.recordedTime(at: seconds(13)) == nil)
        #expect(timeline.elapsed(at: seconds(20)) == seconds(2))
        timeline.resume(at: seconds(15))
        #expect(timeline.recordedTime(at: seconds(16)) == seconds(3))
        #expect(timeline.elapsed(at: seconds(16)) == seconds(3))
    }

    @Test func ignoresTimesBeforeTheOrigin() {
        var timeline = RecordingTimeline()
        #expect(timeline.recordedTime(at: seconds(1)) == nil)
        timeline.begin(at: seconds(5))
        #expect(timeline.recordedTime(at: seconds(4)) == nil)
        #expect(timeline.elapsed(at: seconds(4)) == .zero)
    }
}
