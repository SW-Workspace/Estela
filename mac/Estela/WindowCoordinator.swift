import AppKit
import EstelaData
import EstelaPresentation
import SwiftUI
import UniformTypeIdentifiers

@MainActor
final class WindowCoordinator: NSObject, RecorderNavigation {
    private static let recorderFrameName = "RecorderPanel"

    private let recorder: RecorderViewModel
    private let recorderPanel: RecorderPanel
    private var playbackWindow: PlaybackWindow?

    init(recorder: RecorderViewModel) {
        self.recorder = recorder
        recorderPanel = RecorderPanel(contentSize: RecorderView.windowSize)
        super.init()
        recorderPanel.contentView = FirstClickHostingView(rootView: RecorderView(model: recorder))
        recorderPanel.onCancel = { Task { await recorder.cancel() } }
        if !recorderPanel.setFrameUsingName(Self.recorderFrameName) {
            recorderPanel.center()
        }
        recorderPanel.setFrameAutosaveName(Self.recorderFrameName)
    }

    func showRecorder() {
        if let playbackWindow {
            playbackWindow.makeKeyAndOrderFront(nil)
        } else {
            recorderPanel.orderFrontRegardless()
        }
    }

    func focusRecorder() {
        recorderPanel.makeKeyAndOrderFront(nil)
    }

    func showPlayback(_ playback: PlaybackViewModel) {
        recorderPanel.orderOut(nil)
        closePlayback()
        let window = PlaybackWindow(playback: playback)
        window.delegate = self
        window.makeKeyAndOrderFront(nil)
        NSApp.activate()
        playbackWindow = window
    }

    func closePlayback() {
        guard let window = playbackWindow else { return }
        playbackWindow = nil
        window.delegate = nil
        window.playback.pause()
        window.close()
    }

    func chooseRecording() async -> URL? {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.estelaRecording]
        panel.canChooseDirectories = false
        panel.allowsMultipleSelection = false
        panel.treatsFilePackagesAsDirectories = false
        panel.directoryURL = ScreenCaptureRecorder.defaultDirectory
        NSApp.activate()
        return await panel.begin() == .OK ? panel.url : nil
    }

    func quit() {
        NSApp.terminate(nil)
    }
}

extension WindowCoordinator: NSWindowDelegate {
    func windowWillClose(_ notification: Notification) {
        guard let window = notification.object as? PlaybackWindow, window === playbackWindow else { return }
        playbackWindow = nil
        window.playback.pause()
        recorder.playbackDidClose()
    }
}

extension UTType {
    static let estelaRecording = UTType(exportedAs: "com.estela.recording", conformingTo: .package)
}
