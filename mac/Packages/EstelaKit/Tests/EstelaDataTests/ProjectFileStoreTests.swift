@testable import EstelaData
import EstelaDomain
import Foundation
import Testing

struct ProjectFileStoreTests {
    private let store = ProjectFileStore()

    private func sampleRecording() -> Recording {
        let events = [
            PointerEvent(time: .zero, kind: .move(PixelPosition(x: 10, y: 20))),
            PointerEvent(time: Time(milliseconds: 500), kind: .down(.left)),
        ]
        let size = PixelSize(width: 1280, height: 720)
        let duration = Time(milliseconds: 3_000)
        return Recording(
            title: "Demo",
            size: size,
            frameRate: .thirty,
            duration: duration,
            audio: .microphone,
            recordedAt: Date(timeIntervalSince1970: 1_700_000_000),
            events: events,
            zooms: AutoZoom.zooms(for: events, size: size, duration: duration)
        )
    }

    private func makeBundle(in directory: borrowing TemporaryDirectory) throws -> ProjectBundle {
        let bundle = ProjectBundle(root: directory.url.appending(path: "Demo.estela", directoryHint: .isDirectory))
        try FileManager.default.createDirectory(at: bundle.media, withIntermediateDirectories: true)
        return bundle
    }

    @Test func savesAndLoadsTheSameRecording() throws {
        let directory = try TemporaryDirectory()
        let bundle = try makeBundle(in: directory)
        let recording = sampleRecording()
        try store.save(recording, in: bundle)
        let project = try store.load(bundle.root)
        #expect(project.recording == recording)
        #expect(project.bundle == bundle)
    }

    @Test func rejectsUnknownFormatVersions() throws {
        let directory = try TemporaryDirectory()
        let bundle = try makeBundle(in: directory)
        try store.save(sampleRecording(), in: bundle)
        let manifest = try String(contentsOf: bundle.manifest, encoding: .utf8)
            .replacingOccurrences(of: #""version" : 1"#, with: #""version" : 99"#)
        try manifest.write(to: bundle.manifest, atomically: true, encoding: .utf8)
        #expect(throws: DomainError.invalidRecording) { try store.load(bundle.root) }
    }

    @Test func rejectsMissingBundles() {
        #expect(throws: DomainError.invalidRecording) {
            try store.load(URL(filePath: "/nonexistent/Missing.estela"))
        }
    }
}
