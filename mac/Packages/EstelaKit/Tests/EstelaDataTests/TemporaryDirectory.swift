import Foundation

struct TemporaryDirectory: ~Copyable {
    let url: URL

    init() throws {
        let name = "EstelaTests-\(UUID().uuidString)"
        url = FileManager.default.temporaryDirectory.appending(path: name, directoryHint: .isDirectory)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
    }

    deinit {
        try? FileManager.default.removeItem(at: url)
    }
}
