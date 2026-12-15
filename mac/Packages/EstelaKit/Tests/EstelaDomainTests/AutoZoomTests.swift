@testable import EstelaDomain
import Testing

struct AutoZoomTests {
    private let size = PixelSize(width: 1920, height: 1080)

    @Test func groupsClicksAndClampsToRecording() {
        let events = [move(0, 30, 40), click(200), click(1_000), click(6_000)]
        let zooms = AutoZoom.zooms(for: events, size: size, duration: seconds(7))
        #expect(zooms.count == 2)
        #expect(zooms.first?.range == TimeRange(start: .zero, end: seconds(2.5)))
        #expect(zooms.last?.range.end == seconds(7))
        #expect(zooms.allSatisfy { $0.level == AutoZoom.defaultLevel })
    }

    @Test func movementAloneDoesNotInventClicks() {
        let zooms = AutoZoom.zooms(for: [move(0, 1, 1)], size: PixelSize(width: 100, height: 100), duration: seconds(1))
        #expect(zooms.isEmpty)
    }

    @Test func distantClicksBeyondTheMergeGapStaySeparate() {
        let events = [move(0, 10, 10), click(1_000), move(4_000, 1_800, 1_000), click(4_200)]
        let zooms = AutoZoom.zooms(for: events, size: size, duration: seconds(10))
        #expect(zooms.map(\.range) == [
            TimeRange(start: seconds(0.4), end: seconds(2.5)),
            TimeRange(start: seconds(3.6), end: seconds(5.7)),
        ])
    }
}
