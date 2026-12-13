import EstelaDesignSystem
import SwiftUI

struct ShortcutsPanel: View {
    private static let keysWidth: CGFloat = 48

    let model: RecorderViewModel

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.md) {
            PanelHeading(title: .shortcuts, model: model)
            shortcut("⌘⇧8", .shortcutRecord)
            shortcut("⌘⇧9", .shortcutPause)
            Text(status.key)
                .font(.estela(size: FontSize.small))
                .foregroundStyle(model.shortcutStatus == .ready ? Palette.textSecondary : Palette.warning)
                .accessibilityIdentifier("recorder.shortcutStatus")
            if model.shortcutStatus == .unavailable {
                Button { model.retryShortcuts() } label: {
                    Text(Copy.retryShortcuts.key)
                        .padding(.horizontal, Spacing.gutter)
                        .padding(.vertical, Spacing.sm)
                }
                .buttonStyle(.estela(.secondary))
            }
        }
    }

    private var status: Copy {
        switch model.shortcutStatus {
        case .ready: .shortcutsReady
        case .pending: .shortcutsPending
        case .unavailable: .shortcutsFailed
        }
    }

    private func shortcut(_ keys: String, _ label: Copy) -> some View {
        HStack(spacing: Spacing.gutter) {
            Text(verbatim: keys)
                .font(.estela(size: FontSize.body, weight: .semibold))
                .frame(width: Self.keysWidth, alignment: .leading)
            Text(label.key)
        }
    }
}
