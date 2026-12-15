import EstelaDomain
@testable import EstelaPresentation
import Foundation

let display = CaptureSource(id: 1, name: "Built-in Display", kind: .display)
let window = CaptureSource(id: 7, name: "Safari — Docs", kind: .window)

func sampleProject() -> RecordingProject {
    let recording = Recording(
        title: "Take",
        size: PixelSize(width: 1920, height: 1080),
        frameRate: .sixty,
        duration: Time(milliseconds: 4_000),
        audio: .absent,
        recordedAt: Date(timeIntervalSince1970: 0),
        events: [],
        zooms: []
    )
    return RecordingProject(bundle: ProjectBundle(root: URL(filePath: "/tmp/Take.estela")), recording: recording)
}

struct FakeSources: CaptureSourceProvider {
    var error: DomainError?
    var delay = Duration.zero

    func sources() async throws -> [CaptureSource] {
        try await Task.sleep(for: delay)
        if let error { throw error }
        return [window, display]
    }

    func requestAccess() {}
}

struct FakeMicrophones: MicrophoneProvider {
    func microphones() -> [MicrophoneDevice] {
        [MicrophoneDevice(id: "usb", name: "USB Microphone")]
    }
}

actor FakeSession: RecordingSession {
    private(set) var calls: [String] = []
    private(set) var hasFinishedSaving = false
    private let stopError: DomainError?
    private let saveDuration: Duration

    init(stopError: DomainError? = nil, saveDuration: Duration = .zero) {
        self.stopError = stopError
        self.saveDuration = saveDuration
    }

    func start() async throws { calls.append("start") }
    func pause() async { calls.append("pause") }
    func resume() async { calls.append("resume") }
    func discard() async { calls.append("discard") }

    func stop() async throws -> RecordingProject {
        calls.append("stop")
        if let stopError { throw stopError }
        try await Task.sleep(for: saveDuration)
        hasFinishedSaving = true
        return sampleProject()
    }
}

final class FakeRecorder: ScreenRecorder, @unchecked Sendable {
    let session: FakeSession
    private(set) var requests: [RecordingRequest] = []
    private(set) var interruption: (@Sendable () -> Void)?

    init(session: FakeSession = FakeSession()) {
        self.session = session
    }

    func prepare(_ request: RecordingRequest, onInterruption: @escaping @Sendable () -> Void) async throws
        -> any RecordingSession {
        requests.append(request)
        interruption = onInterruption
        return session
    }
}

struct FakeStore: RecordingStore {
    func load(_ url: URL) throws -> RecordingProject {
        guard url.pathExtension == ProjectBundle.fileExtension else { throw DomainError.invalidRecording }
        return sampleProject()
    }
}

final class MemoryPreferences: PreferencesStore, @unchecked Sendable {
    var stored: RecorderPreferences

    init(_ preferences: RecorderPreferences) {
        stored = preferences
    }

    func load() -> RecorderPreferences { stored }
    func save(_ preferences: RecorderPreferences) { stored = preferences }
}

@MainActor
final class FakeShortcuts: GlobalShortcuts {
    var status: ShortcutStatus
    private(set) var handler: (@MainActor (Shortcut) -> Void)?

    init(status: ShortcutStatus = .ready) {
        self.status = status
    }

    func register(_ handler: @escaping @MainActor (Shortcut) -> Void) -> ShortcutStatus {
        self.handler = handler
        return status
    }
}

@MainActor
final class FakeNavigation: RecorderNavigation {
    private(set) var playback: PlaybackViewModel?
    private(set) var quitCount = 0
    private(set) var focusCount = 0
    var chosenURL: URL?

    func showRecorder() {}
    func focusRecorder() { focusCount += 1 }
    func showPlayback(_ playback: PlaybackViewModel) { self.playback = playback }
    func closePlayback() { playback = nil }
    func chooseRecording() async -> URL? { chosenURL }
    func quit() { quitCount += 1 }
}
