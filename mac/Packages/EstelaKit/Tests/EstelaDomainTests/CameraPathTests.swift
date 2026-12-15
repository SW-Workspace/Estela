@testable import EstelaDomain
import Testing

struct CameraPathTests {
    private let size = PixelSize(width: 100, height: 80)

    @Test func shortZoomReachesItsLevelWithoutLosingAStationaryCursor() {
        let zooms = [Zoom(range: TimeRange(start: seconds(3), end: seconds(3.4)), level: 2)]
        let events = [move(0, 70, 40)]
        let first = CameraPath.camera(zooms: zooms, events: events, at: seconds(3), size: size)
        let peak = CameraPath.camera(zooms: zooms, events: events, at: seconds(3.2), size: size)
        let last = CameraPath.camera(zooms: zooms, events: events, at: seconds(3.4), size: size)
        #expect(first == Camera(center: SourcePoint(x: 50, y: 40), scale: 1))
        #expect(peak == Camera(center: SourcePoint(x: 70, y: 40), scale: 2))
        #expect(last == Camera(center: SourcePoint(x: 50, y: 40), scale: 1))
    }

    @Test func staysCenteredOutsideZooms() {
        let camera = CameraPath.camera(zooms: [], events: [move(0, 10, 10)], at: seconds(1), size: size)
        #expect(camera == Camera(center: size.center, scale: 1))
    }

    @Test func keepsTheZoomedViewInsideTheSource() {
        let zooms = [Zoom(range: TimeRange(start: .zero, end: seconds(4)), level: 2)]
        let camera = CameraPath.camera(zooms: zooms, events: [move(0, 99, 79)], at: seconds(2), size: size)
        #expect(camera == Camera(center: SourcePoint(x: 75, y: 60), scale: 2))
    }
}
