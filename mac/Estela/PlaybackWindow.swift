import AppKit
import EstelaPresentation
import SwiftUI

final class PlaybackWindow: NSWindow {
    let playback: PlaybackViewModel

    init(playback: PlaybackViewModel) {
        self.playback = playback
        super.init(
            contentRect: CGRect(origin: .zero, size: PlaybackView.defaultSize),
            styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView],
            backing: .buffered,
            defer: false
        )
        title = playback.title
        titlebarAppearsTransparent = true
        titleVisibility = .hidden
        isReleasedWhenClosed = false
        minSize = PlaybackView.minimumSize
        collectionBehavior = [.fullScreenPrimary]
        contentView = NSHostingView(rootView: PlaybackView(model: playback))
        fitOnScreen()
        setAccessibilityIdentifier("playback.window")
    }

    override func cancelOperation(_ sender: Any?) {
        guard styleMask.contains(.fullScreen) else { return }
        toggleFullScreen(sender)
    }

    private func fitOnScreen() {
        guard let visible = (screen ?? NSScreen.main)?.visibleFrame else { return center() }
        if frame.width > visible.width || frame.height > visible.height {
            setFrame(visible, display: false)
        } else {
            center()
        }
    }
}
