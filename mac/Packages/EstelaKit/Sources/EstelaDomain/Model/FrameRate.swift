public enum FrameRate: Int, Codable, CaseIterable, Sendable {
    case thirty = 30
    case sixty = 60

    public var framesPerSecond: Int { rawValue }

    public var frameDuration: Time {
        Time(nanoseconds: 1_000_000_000 / Int64(rawValue))
    }
}
