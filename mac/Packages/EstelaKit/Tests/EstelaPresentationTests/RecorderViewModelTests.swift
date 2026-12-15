import EstelaDomain
@testable import EstelaPresentation
import Foundation
import Testing

@MainActor
struct RecorderViewModelTests {
    private let recorder: FakeRecorder
    private let preferences: MemoryPreferences
    private let shortcuts: FakeShortcuts
    private let navigation = FakeNavigation()
    private let model: RecorderViewModel

    init() {
        self.init(countdown: .off)
    }

    init(
        countdown: Countdown,
        session: FakeSession = FakeSession(),
        sourcesError: DomainError? = nil,
        sourcesDelay: Duration = .zero,
        shortcutStatus: ShortcutStatus = .ready
    ) {
        recorder = FakeRecorder(session: session)
        preferences = MemoryPreferences(RecorderPreferences(countdown: countdown))
        shortcuts = FakeShortcuts(status: shortcutStatus)
        let dependencies = RecorderDependencies(
            sources: FakeSources(error: sourcesError, delay: sourcesDelay),
            microphones: FakeMicrophones(),
            recorder: recorder,
            store: FakeStore(),
            preferences: preferences,
            shortcuts: shortcuts
        )
        model = RecorderViewModel(dependencies: dependencies, countdownStep: .zero) { Time(milliseconds: 1_000) }
        model.navigation = navigation
    }

    @Test func launchSelectsTheFirstDisplayAndRegistersShortcuts() async {
        await model.launch()
        #expect(model.selectedSource == display)
        #expect(model.shortcutStatus == .ready)
        #expect(model.panel == nil)
    }

    @Test func unavailableShortcutsOpenTheShortcutsPanel() async {
        let model = Self(countdown: .off, shortcutStatus: .unavailable).model
        await model.launch()
        #expect(model.panel == .shortcuts)
    }

    @Test func missingScreenPermissionExplainsItInTheSourcePanel() async {
        let model = Self(countdown: .off, sourcesError: .screenCaptureDenied).model
        await model.launch()
        #expect(model.panel == .source)
        #expect(model.notice == Notice(.screenPermissionError))
    }

    @Test func lateSourceFailureKeepsThePanelTheUserOpened() async {
        let model = Self(countdown: .off, sourcesError: .screenCaptureDenied, sourcesDelay: .milliseconds(100)).model
        let launching = Task { await model.launch() }
        await Task.yield()
        model.togglePanel(.menu)
        await launching.value
        #expect(model.panel == .menu)
        #expect(model.notice == Notice(.screenPermissionError))
    }

    @Test func switchingKindSelectsTheFirstSourceOfThatKind() async {
        await model.launch()
        model.selectKind(.window)
        #expect(model.selectedSource == window)
        #expect(model.panel == .source)
    }

    @Test func recordsAndStopsIntoPlayback() async {
        await model.launch()
        await model.record()
        #expect(model.phase == .recording)
        #expect(recorder.requests.first?.source == display)
        await model.stop()
        #expect(model.phase == .playback)
        #expect(navigation.playback?.title == "Take")
        #expect(await recorder.session.calls == ["start", "stop"])
    }

    @Test func countdownFocusesTheRecorderThenStarts() async {
        let fixture = Self(countdown: .threeSeconds)
        await fixture.model.launch()
        await fixture.model.record()
        #expect(fixture.model.phase == .countdown)
        #expect(fixture.navigation.focusCount == 1)
        await fixture.model.countdownTask?.value
        #expect(fixture.model.phase == .recording)
    }

    @Test func escapeDuringCountdownDiscardsTheTake() async {
        let fixture = Self(countdown: .threeSeconds)
        await fixture.model.launch()
        await fixture.model.record()
        await fixture.model.cancel()
        #expect(fixture.model.phase == .ready)
        #expect(await fixture.recorder.session.calls == ["discard"])
    }

    @Test func pauseAndResumeReachTheSession() async {
        await model.launch()
        await model.record()
        await model.togglePause()
        #expect(model.phase == .paused)
        await model.togglePause()
        #expect(model.phase == .recording)
        #expect(await recorder.session.calls == ["start", "pause", "resume"])
    }

    @Test func restartDiscardsAndRecordsAgain() async {
        await model.launch()
        await model.record()
        await model.restart()
        #expect(model.phase == .recording)
        #expect(recorder.requests.count == 2)
        #expect(await recorder.session.calls == ["start", "discard", "start"])
    }

    @Test func shortcutsStartAndStopRecording() async throws {
        await model.launch()
        let handler = try #require(shortcuts.handler)
        handler(.recordOrStop)
        await waitUntil { model.phase == .recording }
        handler(.recordOrStop)
        await waitUntil { model.phase == .playback }
        #expect(model.phase == .playback)
    }

    @Test func interruptedCaptureIsSavedAndExplained() async throws {
        await model.launch()
        await model.record()
        let interrupt = try #require(recorder.interruption)
        interrupt()
        await waitUntil { model.phase == .playback }
        #expect(navigation.playback?.notice == Notice(.sourceClosed))
    }

    @Test func emptyTakesReturnToReadyWithoutNotice() async {
        let model = Self(countdown: .off, session: FakeSession(stopError: .emptyRecording)).model
        await model.launch()
        await model.record()
        await model.stop()
        #expect(model.phase == .ready)
        #expect(model.notice == nil)
    }

    @Test func preferencesPersistOnlyWhileReady() async {
        await model.launch()
        model.setFrameRate(.thirty)
        #expect(preferences.stored.frameRate == .thirty)
        await model.record()
        model.setMicrophone(.systemDefault)
        #expect(preferences.stored.microphone == .muted)
    }

    @Test func openingAnInvalidFileExplainsTheProblem() async {
        await model.launch()
        model.open(URL(filePath: "/tmp/notes.txt"))
        #expect(model.phase == .ready)
        #expect(model.notice == Notice(.invalidRecordingError))
    }

    @Test func newRecordingFromPlaybackReturnsToReady() async throws {
        await model.launch()
        model.open(URL(filePath: "/tmp/Take.estela"))
        let playback = try #require(navigation.playback)
        playback.onNewRecording()
        #expect(model.phase == .ready)
        #expect(navigation.playback == nil)
    }

    @Test func openingAtLaunchStillLoadsSourcesForTheNextTake() async throws {
        model.open(URL(filePath: "/tmp/Take.estela"))
        await model.launch()
        #expect(model.sources.isEmpty)
        try #require(navigation.playback).onNewRecording()
        await waitUntil { model.selectedSource != nil }
        #expect(model.selectedSource == display)
    }

    @Test func quittingWhileRecordingSavesWithoutPlayback() async {
        await model.launch()
        await model.record()
        await model.quit()
        #expect(navigation.quitCount == 1)
        #expect(navigation.playback == nil)
        #expect(await recorder.session.calls == ["start", "stop"])
    }

    @Test func quittingWhileSavingWaitsForTheSave() async {
        let fixture = Self(countdown: .off, session: FakeSession(saveDuration: .milliseconds(200)))
        await fixture.model.launch()
        await fixture.model.record()
        let stopping = Task { await fixture.model.stop() }
        await waitUntil { fixture.model.phase == .saving }
        await fixture.model.prepareForTermination()
        #expect(await fixture.recorder.session.hasFinishedSaving)
        await stopping.value
    }

    private func waitUntil(_ condition: () -> Bool) async {
        for _ in 0..<1_000 where !condition() {
            await Task.yield()
        }
    }
}
