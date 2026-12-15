@testable import EstelaData
import EstelaDomain
import Foundation
import Testing

struct RecordingDestinationTests {
    @Test func reservesPartialAndFinalBundlesWithoutReplacingExistingOnes() throws {
        let directory = try TemporaryDirectory()
        let destination = RecordingDestination(directory: directory.url)
        let first = try destination.reserve(title: "Take 10:30")
        #expect(first.final.root.lastPathComponent == "Take 10.30.estela")
        #expect(first.partial.root.lastPathComponent == "Take 10.30.partial.estela")
        try FileManager.default.createDirectory(at: first.final.root, withIntermediateDirectories: true)
        let second = try destination.reserve(title: "Take 10:30")
        #expect(second.final.root.lastPathComponent == "Take 10.30 2.estela")
    }
}
