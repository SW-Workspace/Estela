@testable import EstelaDomain
import Testing

struct PointerTrackTests {
    private let size = PixelSize(width: 100, height: 100)

    private func sample(_ x: Int, _ y: Int, _ buttons: Set<MouseButton> = []) -> PointerSample {
        PointerSample(position: PixelPosition(x: x, y: y), pressedButtons: buttons)
    }

    @Test func recordsMovesAndButtonTransitions() {
        var track = PointerTrack(size: size)
        track.record(sample(10, 10), at: .zero)
        track.record(sample(11, 10, [.left]), at: Time(milliseconds: 16))
        track.record(sample(11, 10), at: Time(milliseconds: 33))
        #expect(track.events.map(\.kind) == [
            .move(PixelPosition(x: 10, y: 10)),
            .move(PixelPosition(x: 11, y: 10)),
            .down(.left),
            .move(PixelPosition(x: 11, y: 10)),
            .up(.left),
        ])
    }

    @Test func marksLeavingTheSourceOnceAndIgnoresButtonsHeldWhileEntering() {
        var track = PointerTrack(size: size)
        track.record(sample(5, 5), at: .zero)
        track.record(sample(150, 5), at: Time(milliseconds: 16))
        track.record(PointerSample(position: nil, pressedButtons: []), at: Time(milliseconds: 33))
        track.record(sample(6, 6, [.right]), at: Time(milliseconds: 50))
        #expect(track.events.map(\.kind) == [
            .move(PixelPosition(x: 5, y: 5)),
            .move(PixelPosition(x: 150, y: 5)),
            .move(PixelPosition(x: 6, y: 6)),
        ])
    }
}
