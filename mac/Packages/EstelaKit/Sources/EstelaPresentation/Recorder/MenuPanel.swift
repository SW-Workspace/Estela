import EstelaDesignSystem
import SwiftUI

struct MenuPanel: View {
    let model: RecorderViewModel

    var body: some View {
        VStack(spacing: Spacing.xs) {
            item(.folder, .openRecording, enabled: model.phase == .ready) { Task { await model.chooseRecording() } }
            item(.settings, .settings, enabled: model.phase == .ready) { model.togglePanel(.settings) }
            item(.keyboard, .shortcuts) { model.togglePanel(.shortcuts) }
            item(.close, .quit) { Task { await model.quit() } }
        }
    }

    private func item(
        _ icon: EstelaIcon,
        _ label: Copy,
        enabled: Bool = true,
        action: @escaping () -> Void
    ) -> some View {
        Button(action: action) {
            HStack(spacing: Spacing.gutter) {
                IconView(icon)
                Text(label.key)
            }
            .padding(.horizontal, Spacing.gutter)
            .padding(.vertical, Spacing.sm)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .buttonStyle(.estela(.quiet))
        .disabled(!enabled)
        .accessibilityIdentifier(label.rawValue)
    }
}
