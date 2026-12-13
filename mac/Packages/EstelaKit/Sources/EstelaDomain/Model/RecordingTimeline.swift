public struct RecordingTimeline: Sendable {
    private var origin: Time?
    private var pausedTotal = Time.zero
    private var pausedAt: Time?

    public init() {}

    public var hasBegun: Bool { origin != nil }

    public mutating func begin(at time: Time) {
        origin = time
    }

    public mutating func pause(at time: Time) {
        guard origin != nil, pausedAt == nil else { return }
        pausedAt = time
    }

    public mutating func resume(at time: Time) {
        guard let pausedAt else { return }
        pausedTotal += time - pausedAt
        self.pausedAt = nil
    }

    public func recordedTime(at time: Time) -> Time? {
        guard let origin, pausedAt == nil else { return nil }
        let recorded = time - origin - pausedTotal
        return recorded >= .zero ? recorded : nil
    }

    public func elapsed(at time: Time) -> Time {
        guard let origin else { return .zero }
        return max((pausedAt ?? time) - origin - pausedTotal, .zero)
    }
}
