import EstelaDesignSystem
import SwiftUI

struct IconButton: View {
    let icon: EstelaIcon
    let label: Copy
    var variant = EstelaButtonStyle.Variant.quiet
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            IconView(icon)
                .padding(Spacing.sm)
        }
        .buttonStyle(.estela(variant))
        .help(Text(label.key))
        .accessibilityLabel(Text(label.key))
        .accessibilityIdentifier(label.rawValue)
    }
}
