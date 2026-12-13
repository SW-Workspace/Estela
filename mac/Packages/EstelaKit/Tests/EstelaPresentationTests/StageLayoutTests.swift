import CoreGraphics
import EstelaDomain
@testable import EstelaPresentation
import Testing

struct StageLayoutTests {
    private let source = PixelSize(width: 1920, height: 1080)
    private let viewport = CGSize(width: 960, height: 540)

    @Test func fillsTheViewportWithoutZoom() {
        let layout = StageLayout(
            viewport: viewport,
            camera: Camera(center: source.center, scale: 1),
            source: source,
            cursorPoint: SourcePoint(x: 960, y: 540)
        )
        #expect(layout.video == CGRect(origin: .zero, size: viewport))
        #expect(layout.cursor == CGPoint(x: 480, y: 270))
        #expect(layout.cursorScale == 1)
    }

    @Test func centersTheCameraFocusWhenZoomed() {
        let layout = StageLayout(
            viewport: viewport,
            camera: Camera(center: SourcePoint(x: 480, y: 270), scale: 2),
            source: source,
            cursorPoint: SourcePoint(x: 480, y: 270)
        )
        #expect(layout.video == CGRect(x: 0, y: 0, width: 1920, height: 1080))
        #expect(layout.cursor == CGPoint(x: 480, y: 270))
    }

    @Test func keepsTheReferenceCursorSizeForSmallSources() {
        let small = PixelSize(width: 640, height: 360)
        let camera = Camera(center: small.center, scale: 1)
        let layout = StageLayout(viewport: viewport, camera: camera, source: small, cursorPoint: nil)
        #expect(layout.cursor == nil)
        #expect(layout.cursorScale == 1.5)
    }
}
