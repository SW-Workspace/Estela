public struct Camera: Hashable, Sendable {
    public let center: SourcePoint
    public let scale: Double

    public init(center: SourcePoint, scale: Double) {
        self.center = center
        self.scale = scale
    }
}

public enum CameraPath {
    private static let transition = Time(milliseconds: 580)
    private static let followInterval = Time(milliseconds: 45)
    private static let followSamples = 5

    public static func camera(zooms: [Zoom], events: [PointerEvent], at time: Time, size: PixelSize) -> Camera {
        let center = size.center
        guard let zoom = zooms.first(where: { $0.range.contains(time) }) else {
            return Camera(center: center, scale: 1)
        }
        let scale = 1 + (zoom.level - 1) * easing(for: zoom, at: time)
        let focus = follow(events, at: time, size: size) ?? center
        let halfWidth = center.x / scale
        let halfHeight = center.y / scale
        return Camera(
            center: SourcePoint(
                x: focus.x.clamped(to: halfWidth...(Double(size.width) - halfWidth)),
                y: focus.y.clamped(to: halfHeight...(Double(size.height) - halfHeight))
            ),
            scale: scale
        )
    }

    private static func easing(for zoom: Zoom, at time: Time) -> Double {
        let transition = min(Double(transition.nanoseconds), Double(zoom.range.duration.nanoseconds) / 2)
        let edge = min(time - zoom.range.start, zoom.range.end - time)
        let progress = (Double(edge.nanoseconds) / max(transition, 1)).clamped(to: 0...1)
        return progress * progress * progress * (progress * (6 * progress - 15) + 10)
    }

    private static func follow(_ events: [PointerEvent], at time: Time, size: PixelSize) -> SourcePoint? {
        var x = 0.0
        var y = 0.0
        var total = 0.0
        for offset in 0..<followSamples {
            let sampleTime = time - Time(nanoseconds: Int64(offset) * followInterval.nanoseconds)
            guard let point = CursorPath.position(in: events, at: sampleTime, size: size) else { continue }
            let weight = Double(followSamples - offset)
            x += point.x * weight
            y += point.y * weight
            total += weight
        }
        guard total > 0 else { return CursorPath.lastVisible(in: events, at: time, size: size) }
        return SourcePoint(x: x / total, y: y / total)
    }
}

extension Double {
    func clamped(to range: ClosedRange<Double>) -> Double {
        Swift.min(Swift.max(self, range.lowerBound), range.upperBound)
    }
}
