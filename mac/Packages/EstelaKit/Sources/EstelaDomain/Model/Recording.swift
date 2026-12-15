import Foundation

public enum AudioTrack: String, Codable, Sendable {
    case absent
    case microphone
}

public struct Recording: Hashable, Sendable {
    private static let dimensions = 1...16_384

    public var title: String
    public let size: PixelSize
    public let frameRate: FrameRate
    public let duration: Time
    public let audio: AudioTrack
    public let recordedAt: Date
    public var events: [PointerEvent]
    public var zooms: [Zoom]

    public init(
        title: String,
        size: PixelSize,
        frameRate: FrameRate,
        duration: Time,
        audio: AudioTrack,
        recordedAt: Date,
        events: [PointerEvent],
        zooms: [Zoom]
    ) {
        self.title = title
        self.size = size
        self.frameRate = frameRate
        self.duration = duration
        self.audio = audio
        self.recordedAt = recordedAt
        self.events = events
        self.zooms = zooms
    }

    public func validate() throws(DomainError) {
        guard Self.dimensions.contains(size.width), Self.dimensions.contains(size.height), duration > .zero else {
            throw .invalidRecording
        }
        guard eventsAreOrderedWithinDuration, zooms.allSatisfy(isValid) else {
            throw .invalidRecording
        }
    }

    private var eventsAreOrderedWithinDuration: Bool {
        let times = events.map(\.time)
        let recorded = TimeRange(start: .zero, end: duration)
        return times.allSatisfy(recorded.contains) && zip(times, times.dropFirst()).allSatisfy { $0 <= $1 }
    }

    private func isValid(_ zoom: Zoom) -> Bool {
        zoom.range.start >= .zero
            && zoom.range.end <= duration
            && zoom.range.start < zoom.range.end
            && zoom.level.isFinite
            && Zoom.levels.contains(zoom.level)
    }
}

public struct RecordingProject: Hashable, Sendable {
    public let bundle: ProjectBundle
    public let recording: Recording

    public init(bundle: ProjectBundle, recording: Recording) {
        self.bundle = bundle
        self.recording = recording
    }
}
