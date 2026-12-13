public enum CursorPath {
    private static let smoothingWindow = Time(milliseconds: 65)
    private static let frameTimeTolerance = Time(nanoseconds: 1_000)

    private struct WeightedSum {
        var x = 0.0
        var y = 0.0
        var weight = 0.0
    }

    public static func position(in events: [PointerEvent], at time: Time, size: PixelSize) -> SourcePoint? {
        let cutoff = time + frameTimeTolerance
        let end = events.partitionIndex { $0.time <= cutoff }
        let past = events[..<end]
        guard let current = past.last(where: \.isMove), let point = visiblePosition(of: current, size: size) else {
            return nil
        }
        if isClickFrame(current, past: past, time: time) {
            return point
        }
        let before = weightedSum(of: past.reversed(), around: time, size: size)
        let after = weightedSum(of: events[end...], around: time, size: size)
        let total = before.weight + after.weight
        guard total > 0 else { return point }
        return SourcePoint(x: (before.x + after.x) / total, y: (before.y + after.y) / total)
    }

    static func lastVisible(in events: [PointerEvent], at time: Time, size: PixelSize) -> SourcePoint? {
        let end = events.partitionIndex { $0.time <= time }
        return events[..<end].reversed().lazy.compactMap { visiblePosition(of: $0, size: size) }.first
    }

    private static func isClickFrame(_ current: PointerEvent, past: ArraySlice<PointerEvent>, time: Time) -> Bool {
        abs((current.time - time).nanoseconds) <= frameTimeTolerance.nanoseconds
            && past.reversed().prefix { $0.time >= current.time }.contains(where: \.isDown)
    }

    private static func weightedSum(
        of events: some Sequence<PointerEvent>,
        around time: Time,
        size: PixelSize
    ) -> WeightedSum {
        var sum = WeightedSum()
        var clickTime: Time?
        for event in events {
            let distance = abs((event.time - time).nanoseconds)
            guard distance < smoothingWindow.nanoseconds, clickTime.map({ $0 == event.time }) ?? true else { break }
            if event.isDown {
                clickTime = event.time
            }
            guard event.isMove else { continue }
            guard let point = visiblePosition(of: event, size: size) else { break }
            let weight = 1 - Double(distance) / Double(smoothingWindow.nanoseconds)
            sum.x += point.x * weight
            sum.y += point.y * weight
            sum.weight += weight
        }
        return sum
    }

    private static func visiblePosition(of event: PointerEvent, size: PixelSize) -> SourcePoint? {
        guard case .move(let position) = event.kind, size.contains(position) else { return nil }
        return SourcePoint(x: Double(position.x), y: Double(position.y))
    }
}

extension Array {
    func partitionIndex(where belongsToFirstPart: (Element) -> Bool) -> Int {
        var low = startIndex
        var high = endIndex
        while low < high {
            let middle = low + (high - low) / 2
            if belongsToFirstPart(self[middle]) {
                low = middle + 1
            } else {
                high = middle
            }
        }
        return low
    }
}
