import EstelaDomain
import Foundation
import Observation

@MainActor
@Observable
public final class RecorderViewModel {
    static let countdownSeconds = 3

    public internal(set) var phase = RecorderPhase.ready
    var panel: RecorderPanel?
    private(set) var sourceKind = SourceKind.display
    private(set) var sources: [CaptureSource] = []
    private(set) var selectedSource: CaptureSource?
    private(set) var microphones: [MicrophoneDevice] = []
    private(set) var shortcutStatus = ShortcutStatus.pending
    var notice: Notice?
    var countdownRemaining = countdownSeconds
    var countdownStartedAt: Date?
    private(set) var preferences: RecorderPreferences
    var diagnosticMoreTaps = 0
    @ObservationIgnored public weak var navigation: (any RecorderNavigation)?

    @ObservationIgnored let dependencies: RecorderDependencies
    @ObservationIgnored let countdownStep: Duration
    @ObservationIgnored let now: () -> Time
    @ObservationIgnored var clock = RecordingTimeline()
    @ObservationIgnored var session: (any RecordingSession)?
    @ObservationIgnored var countdownTask: Task<Void, Never>?
    @ObservationIgnored var savingTask: Task<RecordingProject, any Error>?
    @ObservationIgnored var playback: PlaybackViewModel?

    public init(
        dependencies: RecorderDependencies,
        countdownStep: Duration = .seconds(1),
        now: @escaping () -> Time = { Time(nanoseconds: Int64(DispatchTime.now().uptimeNanoseconds)) }
    ) {
        self.dependencies = dependencies
        self.countdownStep = countdownStep
        self.now = now
        preferences = dependencies.preferences.load()
    }

    var visibleSources: [CaptureSource] {
        sources.filter { $0.kind == sourceKind }
    }

    var elapsedSeconds: Double {
        clock.elapsed(at: now()).seconds
    }

    public func launch() async {
        registerShortcuts()
        await refreshSources()
    }

    func refreshSources() async {
        guard phase == .ready else { return }
        do {
            sources = try await dependencies.sources.sources()
            selectFirstSource()
        } catch {
            notice = Notice(error)
            panel = panel ?? .source
        }
    }

    func requestScreenAccess() {
        dependencies.sources.requestAccess()
    }

    func selectKind(_ kind: SourceKind) {
        guard phase == .ready else { return }
        sourceKind = kind
        selectFirstSource()
        panel = .source
    }

    func select(_ source: CaptureSource) {
        guard phase == .ready else { return }
        selectedSource = source
        panel = nil
    }

    func togglePanel(_ requested: RecorderPanel) {
        panel = panel == requested ? nil : requested
        if panel == .microphone, phase == .ready {
            microphones = dependencies.microphones.microphones()
        }
    }

    func setMicrophone(_ microphone: MicrophoneInput) {
        updatePreferences { $0.microphone = microphone }
    }

    func setFrameRate(_ frameRate: FrameRate) {
        updatePreferences { $0.frameRate = frameRate }
    }

    func setCountdown(_ countdown: Countdown) {
        updatePreferences { $0.countdown = countdown }
    }

    func dismissNotice() {
        notice = nil
    }

    func retryShortcuts() {
        registerShortcuts()
    }

    func show(_ notice: Notice, in panel: RecorderPanel) {
        self.notice = notice
        self.panel = panel
    }

    private func updatePreferences(_ change: (inout RecorderPreferences) -> Void) {
        guard phase == .ready else { return }
        change(&preferences)
        dependencies.preferences.save(preferences)
    }

    private func selectFirstSource() {
        selectedSource = visibleSources.first
    }

    private func registerShortcuts() {
        shortcutStatus = dependencies.shortcuts.register { [weak self] shortcut in
            self?.handle(shortcut)
        }
        if shortcutStatus == .unavailable, phase == .ready {
            panel = .shortcuts
        }
    }

    private func handle(_ shortcut: Shortcut) {
        Task {
            switch shortcut {
            case .recordOrStop where phase == .ready:
                await record()
            case .recordOrStop:
                await stop()
            case .pauseOrResume:
                await togglePause()
            }
        }
    }
}
