import EstelaDesignSystem
import SwiftUI

struct RecorderPanelView: View {
    let panel: RecorderPanel
    let model: RecorderViewModel

    var body: some View {
        ScrollView {
            content
                .padding(Spacing.gutter)
        }
        .scrollIndicators(.never)
        .frame(width: panel.size.width, height: panel.size.height)
        .panelSurface()
    }

    @ViewBuilder private var content: some View {
        switch panel {
        case .source:
            SourcePanel(model: model)
        case .microphone:
            MicrophonePanel(model: model)
        case .menu:
            MenuPanel(model: model)
        case .settings:
            VStack(spacing: Spacing.md) {
                PanelHeading(title: .settings, model: model)
                RecorderSettingsView(model: model)
            }
        case .shortcuts:
            ShortcutsPanel(model: model)
        }
    }
}

struct PanelHeading: View {
    private static let sideWidth: CGFloat = 32

    let title: Copy
    let model: RecorderViewModel

    var body: some View {
        HStack {
            Color.clear
                .frame(width: Self.sideWidth, height: 1)
            Text(title.key)
                .foregroundStyle(Palette.textSecondary)
                .frame(maxWidth: .infinity)
            IconButton(icon: .close, label: .back) { model.panel = nil }
        }
    }
}

private extension RecorderPanel {
    var size: CGSize {
        switch self {
        case .source: CGSize(width: 360, height: 340)
        case .microphone: CGSize(width: 300, height: 200)
        case .menu: CGSize(width: 260, height: 200)
        case .settings: CGSize(width: 360, height: 220)
        case .shortcuts: CGSize(width: 480, height: 340)
        }
    }
}
