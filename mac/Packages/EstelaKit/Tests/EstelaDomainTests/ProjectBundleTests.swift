@testable import EstelaDomain
import Foundation
import Testing

struct ProjectBundleTests {
    private let bundle = ProjectBundle(root: URL(filePath: "/tmp/Demo.estela", directoryHint: .isDirectory))

    @Test func placesManifestAtRoot() {
        #expect(bundle.manifest.path() == "/tmp/Demo.estela/project.json")
    }

    @Test func placesRecordingsInMediaFolder() {
        #expect(bundle.screenRecording.path() == "/tmp/Demo.estela/media/screen.mp4")
        #expect(bundle.microphoneRecording.path() == "/tmp/Demo.estela/media/mic.m4a")
        #expect(bundle.events.path() == "/tmp/Demo.estela/media/events.jsonl")
    }

    @Test func placesThumbnailsFolderAtRoot() {
        #expect(bundle.thumbnails.path() == "/tmp/Demo.estela/thumbnails/")
    }
}
