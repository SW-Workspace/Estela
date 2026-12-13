import Foundation

public protocol RecordingStore: Sendable {
    func load(_ url: URL) throws -> RecordingProject
}
