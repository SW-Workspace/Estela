public struct Time: Hashable, Comparable, Codable, Sendable {
    public static let zero = Time(nanoseconds: 0)

    private static let nanosecondsPerSecond: Double = 1_000_000_000
    private static let representableNanoseconds = Double(Int64.min)..<Double(Int64.max)

    public let nanoseconds: Int64

    public init(nanoseconds: Int64) {
        self.nanoseconds = nanoseconds
    }

    public init?(seconds: Double) {
        let nanoseconds = (seconds * Self.nanosecondsPerSecond).rounded()
        guard Self.representableNanoseconds.contains(nanoseconds) else { return nil }
        self.nanoseconds = Int64(nanoseconds)
    }

    public init(milliseconds: Int64) {
        self.nanoseconds = milliseconds * 1_000_000
    }

    public init(from decoder: any Decoder) throws {
        nanoseconds = try decoder.singleValueContainer().decode(Int64.self)
    }

    public func encode(to encoder: any Encoder) throws {
        var container = encoder.singleValueContainer()
        try container.encode(nanoseconds)
    }

    public var seconds: Double {
        Double(nanoseconds) / Self.nanosecondsPerSecond
    }

    public static func < (lhs: Time, rhs: Time) -> Bool {
        lhs.nanoseconds < rhs.nanoseconds
    }

    public static func + (lhs: Time, rhs: Time) -> Time {
        Time(nanoseconds: lhs.nanoseconds + rhs.nanoseconds)
    }

    public static func - (lhs: Time, rhs: Time) -> Time {
        Time(nanoseconds: lhs.nanoseconds - rhs.nanoseconds)
    }

    public static func += (lhs: inout Time, rhs: Time) {
        lhs = lhs + rhs
    }
}
