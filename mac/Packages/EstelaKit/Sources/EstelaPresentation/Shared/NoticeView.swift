import EstelaDesignSystem
import SwiftUI

struct NoticeView: View {
    let notice: Notice
    let dismiss: () -> Void

    var body: some View {
        HStack(alignment: .top, spacing: Spacing.sm) {
            VStack(alignment: .leading, spacing: Spacing.xs) {
                Text(Copy.noticeTitle.key)
                    .foregroundStyle(Palette.record)
                Text(notice.message.key)
                    .font(.estela(size: FontSize.small))
                if let detail = notice.detail {
                    Text(verbatim: detail)
                        .font(.estela(size: FontSize.small))
                        .foregroundStyle(Palette.textSecondary)
                        .textSelection(.enabled)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .fixedSize(horizontal: false, vertical: true)
            Button(action: dismiss) {
                Text(Copy.dismiss.key)
                    .padding(.horizontal, Spacing.sm)
                    .padding(.vertical, Spacing.xs)
            }
            .buttonStyle(.estela(.quiet))
        }
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("notice")
    }
}
