import EstelaDesignSystem
import SwiftUI

struct WaitingCard: View {
    let model: RecorderViewModel

    var body: some View {
        VStack(spacing: Spacing.md) {
            Spacer()
            ProgressView()
                .controlSize(.small)
            Text((model.phase == .preparing ? Copy.preparing : Copy.saving).key)
                .font(.estela(size: FontSize.headline))
                .multilineTextAlignment(.center)
            Spacer()
            if model.phase == .preparing {
                Button { Task { await model.cancel() } } label: {
                    Text(Copy.cancel.key)
                        .padding(.horizontal, Spacing.md)
                        .padding(.vertical, Spacing.sm)
                }
                .buttonStyle(.estela(.secondary))
            }
        }
        .padding(Spacing.lg)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .panelSurface()
    }
}
