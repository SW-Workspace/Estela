import EstelaDomain
import Foundation

public struct ProjectFileStore: RecordingStore {
    static let formatVersion = 1

    public init() {}

    public func load(_ url: URL) throws -> RecordingProject {
        let bundle = ProjectBundle(root: url)
        do {
            let manifest = try JSONDecoder.manifest.decode(Manifest.self, from: Data(contentsOf: bundle.manifest))
            guard manifest.version == Self.formatVersion else { throw DomainError.invalidRecording }
            let events = try EventLines.decode(Data(contentsOf: bundle.events))
            let recording = manifest.recording(events: events)
            try recording.validate()
            return RecordingProject(bundle: bundle, recording: recording)
        } catch let error as DomainError {
            throw error
        } catch {
            throw DomainError.invalidRecording
        }
    }

    func save(_ recording: Recording, in bundle: ProjectBundle) throws {
        try EventLines.encode(recording.events).write(to: bundle.events, options: .atomic)
        let manifest = Manifest(recording: recording, version: Self.formatVersion)
        try JSONEncoder.manifest.encode(manifest).write(to: bundle.manifest, options: .atomic)
    }
}

private struct Manifest: Codable {
    let version: Int
    let title: String
    let width: Int
    let height: Int
    let fps: FrameRate
    let duration: Time
    let audio: AudioTrack
    let recordedAt: Date
    let zooms: [Zoom]

    init(recording: Recording, version: Int) {
        self.version = version
        title = recording.title
        width = recording.size.width
        height = recording.size.height
        fps = recording.frameRate
        duration = recording.duration
        audio = recording.audio
        recordedAt = recording.recordedAt
        zooms = recording.zooms
    }

    func recording(events: [PointerEvent]) -> Recording {
        Recording(
            title: title,
            size: PixelSize(width: width, height: height),
            frameRate: fps,
            duration: duration,
            audio: audio,
            recordedAt: recordedAt,
            events: events,
            zooms: zooms
        )
    }
}

enum EventLines {
    private static let newline = UInt8(ascii: "\n")

    static func encode(_ events: [PointerEvent]) throws -> Data {
        let encoder = JSONEncoder()
        return try events.reduce(into: Data()) { data, event in
            data.append(try encoder.encode(event))
            data.append(newline)
        }
    }

    static func decode(_ data: Data) throws -> [PointerEvent] {
        let decoder = JSONDecoder()
        return try data.split(separator: newline).map { try decoder.decode(PointerEvent.self, from: Data($0)) }
    }
}

private extension JSONEncoder {
    static var manifest: JSONEncoder {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        encoder.dateEncodingStrategy = .iso8601
        return encoder
    }
}

private extension JSONDecoder {
    static var manifest: JSONDecoder {
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .iso8601
        return decoder
    }
}
