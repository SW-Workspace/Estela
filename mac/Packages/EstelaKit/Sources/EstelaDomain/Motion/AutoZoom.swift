public enum AutoZoom {
    static let defaultLevel = 2.0
    private static let groupGap = Time(milliseconds: 2_500)
    private static let anticipation = Time(milliseconds: 600)
    private static let hold = Time(milliseconds: 1_500)
    private static let mergeGap = Time(milliseconds: 1_000)
    private static let groupDistance = 0.25

    private struct Click {
        let time: Time
        let position: PixelPosition
    }

    public static func zooms(for events: [PointerEvent], size: PixelSize, duration: Time) -> [Zoom] {
        var zooms: [Zoom] = []
        var position = PixelPosition(x: 0, y: 0)
        var previousClick: Click?
        for event in events {
            switch event.kind {
            case .move(let moved):
                position = moved
            case .down:
                let click = Click(time: event.time, position: position)
                let nearby = previousClick.map { isNearby(click, $0, size: size) } ?? false
                add(click, nearby: nearby, duration: duration, to: &zooms)
                previousClick = click
            case .up:
                continue
            }
        }
        return zooms
    }

    private static func isNearby(_ click: Click, _ previous: Click, size: PixelSize) -> Bool {
        click.time - previous.time <= groupGap
            && click.position.distance(to: previous.position) <= size.diagonal * groupDistance
    }

    private static func add(_ click: Click, nearby: Bool, duration: Time, to zooms: inout [Zoom]) {
        let start = max(click.time - anticipation, .zero)
        let end = min(click.time + hold, duration)
        if let last = zooms.indices.last, nearby || start - zooms[last].range.end < mergeGap {
            zooms[last].range.end = end
        } else if end > start {
            zooms.append(Zoom(range: TimeRange(start: start, end: end), level: defaultLevel))
        }
    }
}
