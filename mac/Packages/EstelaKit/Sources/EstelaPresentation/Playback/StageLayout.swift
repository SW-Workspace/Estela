import CoreGraphics
import EstelaDomain

struct StageLayout: Equatable {
    private static let referenceOutput = CGSize(width: 960, height: 540)

    let video: CGRect
    let cursor: CGPoint?
    let cursorScale: CGFloat

    init(viewport: CGSize, camera: Camera, source: PixelSize, cursorPoint: SourcePoint?) {
        let width = viewport.width * camera.scale
        let height = viewport.height * camera.scale
        let horizontalUnit = width / CGFloat(source.width)
        let verticalUnit = height / CGFloat(source.height)
        video = CGRect(
            x: viewport.width / 2 - camera.center.x * horizontalUnit,
            y: viewport.height / 2 - camera.center.y * verticalUnit,
            width: width,
            height: height
        )
        cursor = cursorPoint.map { point in
            CGPoint(
                x: (point.x - camera.center.x) * horizontalUnit + viewport.width / 2,
                y: (point.y - camera.center.y) * verticalUnit + viewport.height / 2
            )
        }
        cursorScale = viewport.height / (CGFloat(source.height) * Self.outputScale(for: source))
    }

    private static func outputScale(for source: PixelSize) -> CGFloat {
        min(referenceOutput.width / CGFloat(source.width), referenceOutput.height / CGFloat(source.height), 1)
    }
}
