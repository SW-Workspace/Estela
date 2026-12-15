@testable import EstelaDomain
import Testing

struct CursorPathTests {
    private let size = PixelSize(width: 100, height: 80)

    @Test func softensJitterAndPreservesTheClickPosition() throws {
        let events = [
            move(0, 40, 30), move(30, 55, 29), move(60, 40, 30), move(100, 42, 32), click(100), move(130, 70, 55),
        ]
        let smoothed = try #require(CursorPath.position(in: events, at: Time(milliseconds: 30), size: size))
        #expect((40.0..<55.0).contains(smoothed.x))
        let clicked = CursorPath.position(in: events, at: Time(nanoseconds: 99_999_999), size: size)
        #expect(clicked == SourcePoint(x: 42, y: 32))
    }

    @Test func doesNotSmoothAcrossTheSourceBoundary() throws {
        let events = [move(0, 98, 30), move(30, 102, 30), move(60, 5, 30)]
        let before = try #require(CursorPath.position(in: events, at: Time(milliseconds: 20), size: size))
        #expect(abs(before.x - 98) < 1e-9)
        #expect(abs(before.y - 30) < 1e-9)
        #expect(CursorPath.position(in: events, at: Time(milliseconds: 40), size: size) == nil)
        #expect(CursorPath.position(in: events, at: Time(milliseconds: 60), size: size) == SourcePoint(x: 5, y: 30))
    }

    @Test func keepsTheClickPositionInTheFramesAfterAClick() throws {
        let events = [
            move(0, 10, 10), move(16, 10, 10), move(32, 50, 50), click(32), move(48, 90, 90), move(64, 70, 70),
        ]
        let size = PixelSize(width: 200, height: 200)
        let afterClick = try #require(CursorPath.position(in: events, at: Time(milliseconds: 37), size: size))
        #expect((50.0..<80.0).contains(afterClick.x))
    }

    @Test func hasNoPositionBeforeTheFirstMove() {
        #expect(CursorPath.position(in: [move(50, 1, 1)], at: Time(milliseconds: 10), size: size) == nil)
    }
}
