import AppKit
import EstelaData
import EstelaDesignSystem
import EstelaPresentation
import OSLog

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private static let logger = Logger(subsystem: "com.estela.app", category: "launch")

    let recorder: RecorderViewModel
    let coordinator: WindowCoordinator

    override init() {
        do {
            try FontRegistry.registerBundledFonts()
        } catch {
            Self.logger.error("Bundled font registration failed: \(String(describing: error))")
        }
        recorder = RecorderViewModel(dependencies: RecorderDependencies(
            sources: ScreenCaptureSources(),
            microphones: CaptureDeviceMicrophones(),
            recorder: ScreenCaptureRecorder(),
            store: ProjectFileStore(),
            preferences: UserDefaultsPreferences(),
            shortcuts: CarbonShortcuts()
        ))
        coordinator = WindowCoordinator(recorder: recorder)
        super.init()
        recorder.navigation = coordinator
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        coordinator.showRecorder()
        Task { await recorder.launch() }
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        guard let url = urls.last else { return }
        recorder.open(url)
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if !flag {
            coordinator.showRecorder()
        }
        return true
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        guard recorder.phase.isActive else { return .terminateNow }
        Task {
            await recorder.prepareForTermination()
            sender.reply(toApplicationShouldTerminate: true)
        }
        return .terminateLater
    }

    func chooseRecording() {
        Task {
            guard let url = await coordinator.chooseRecording() else { return }
            recorder.open(url)
        }
    }
}
