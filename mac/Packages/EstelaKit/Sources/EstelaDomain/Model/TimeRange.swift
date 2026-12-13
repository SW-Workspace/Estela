public struct TimeRange: Hashable, Codable, Sendable {
    public var start: Time
    public var end: Time

    public init(start: Time, end: Time) {
        self.start = start
        self.end = end
    }

    public var duration: Time { end - start }

    public func contains(_ time: Time) -> Bool {
        time >= start && time <= end
    }
}
