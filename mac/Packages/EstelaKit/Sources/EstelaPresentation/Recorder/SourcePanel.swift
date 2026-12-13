import EstelaDesignSystem
import EstelaDomain
import SwiftUI

struct SourcePanel: View {
    let model: RecorderViewModel

    var body: some View {
        VStack(alignment: .leading, spacing: Spacing.sm) {
            HStack(spacing: Spacing.sm) {
                kindButton(.display)
                kindButton(.window)
                IconButton(icon: .restart, label: .refresh) { Task { await model.refreshSources() } }
                IconButton(icon: .close, label: .back) { model.panel = nil }
            }
            if model.visibleSources.isEmpty {
                Text(Copy.noSources.key)
                    .foregroundStyle(Palette.textSecondary)
            }
            ForEach(model.visibleSources, id: \.self) { source in
                SourceRow(source: source, isSelected: source == model.selectedSource) { model.select(source) }
            }
            if let notice = model.notice {
                NoticeView(notice: notice) { model.dismissNotice() }
                if notice.message == .screenPermissionError {
                    Button { model.requestScreenAccess() } label: {
                        Label { Text(Copy.allowScreenRecording.key) } icon: { IconView(.shield) }
                            .padding(.horizontal, Spacing.gutter)
                            .padding(.vertical, Spacing.sm)
                    }
                    .buttonStyle(.estela(.secondary))
                    .accessibilityIdentifier(Copy.allowScreenRecording.rawValue)
                }
            }
        }
    }

    private func kindButton(_ kind: SourceKind) -> some View {
        Button { model.selectKind(kind) } label: {
            HStack(spacing: Spacing.sm) {
                IconView(kind.icon)
                    .foregroundStyle(Palette.textSecondary)
                Text(kind.title.key)
            }
            .padding(.horizontal, Spacing.gutter)
            .padding(.vertical, Spacing.sm)
            .frame(maxWidth: .infinity)
        }
        .buttonStyle(.estela(model.sourceKind == kind ? .selectedOption : .option))
        .accessibilityIdentifier(kind.title.rawValue)
    }
}

private struct SourceRow: View {
    private static let tileSide: CGFloat = 44
    private static let tileIconSize: CGFloat = 22

    let source: CaptureSource
    let isSelected: Bool
    let select: () -> Void

    var body: some View {
        Button(action: select) {
            HStack(spacing: Spacing.gutter) {
                IconView(source.kind.icon, size: Self.tileIconSize)
                    .frame(width: Self.tileSide, height: Self.tileSide)
                    .background(Gradients.sourceTile, in: RoundedRectangle(cornerRadius: Radius.md))
                VStack(alignment: .leading, spacing: Spacing.xs) {
                    Text(verbatim: source.name.isEmpty ? source.kind.title.text : source.name)
                        .lineLimit(1)
                    Text((isSelected ? Copy.selected : source.kind.title).key)
                        .font(.estela(size: FontSize.small))
                        .foregroundStyle(isSelected ? Palette.accent : Palette.textSecondary)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                if isSelected {
                    IconView(.check)
                        .foregroundStyle(Palette.accent)
                }
            }
            .padding(Spacing.sm)
        }
        .buttonStyle(.estela(isSelected ? .selectedOption : .option))
    }
}
