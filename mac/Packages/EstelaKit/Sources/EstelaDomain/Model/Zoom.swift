import Foundation

public struct Zoom: Hashable, Codable, Sendable, Identifiable {
    public static let levels: ClosedRange<Double> = 1...3

    public let id: UUID
    public var range: TimeRange
    public var level: Double

    public init(id: UUID = UUID(), range: TimeRange, level: Double) {
        self.id = id
        self.range = range
        self.level = level
    }
}
