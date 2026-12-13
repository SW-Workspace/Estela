import EstelaDomain
import Foundation

struct ReservedBundles {
    let partial: ProjectBundle
    let final: ProjectBundle
}

struct RecordingDestination {
    private static let partialSuffix = ".partial"

    let directory: URL

    func reserve(title: String) throws -> ReservedBundles {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let name = availableName(for: title)
        return ReservedBundles(partial: bundle(named: name + Self.partialSuffix), final: bundle(named: name))
    }

    private func availableName(for title: String) -> String {
        let base = title.replacingOccurrences(of: "/", with: "-").replacingOccurrences(of: ":", with: ".")
        let names = sequence(first: 1) { $0 + 1 }.lazy.map { $0 == 1 ? base : "\(base) \($0)" }
        return names.first { name in
            !exists(bundle(named: name)) && !exists(bundle(named: name + Self.partialSuffix))
        } ?? base
    }

    private func bundle(named name: String) -> ProjectBundle {
        let fileName = "\(name).\(ProjectBundle.fileExtension)"
        return ProjectBundle(root: directory.appending(path: fileName, directoryHint: .isDirectory))
    }

    private func exists(_ bundle: ProjectBundle) -> Bool {
        FileManager.default.fileExists(atPath: bundle.root.path(percentEncoded: false))
    }
}
