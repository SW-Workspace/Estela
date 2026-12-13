import EstelaDesignSystem
import SwiftUI

struct CountdownCard: View {
    private static let ringDiameter: CGFloat = 164
    private static let ringWidth: CGFloat = 5
    private static let dotDiameter: CGFloat = 10
    private static let fillOpacity = 0.68
    private static let trackOpacity = 0.22
    private static let progressOpacity = 0.8

    let model: RecorderViewModel

    var body: some View {
        ZStack {
            TimelineView(.animation) { context in
                ring(fraction: fraction(at: context.date))
            }
            VStack {
                Text(Copy.countdown.key)
                    .font(.estela(size: FontSize.callout))
                    .foregroundStyle(Palette.textPrimary.opacity(Self.progressOpacity))
                Spacer()
                Button { Task { await model.cancel() } } label: {
                    Text(Copy.escapeToCancel.key)
                        .font(.estela(size: FontSize.small))
                        .padding(.horizontal, Spacing.md)
                        .padding(.vertical, Spacing.sm)
                }
                .buttonStyle(.estela(.chip))
            }
            .padding(Spacing.lg)
        }
        .background(Gradients.countdown, in: RoundedRectangle(cornerRadius: Radius.xl))
    }

    private func ring(fraction: Double) -> some View {
        let radius = Self.ringDiameter / 2
        let angle = Angle.degrees(fraction * 360 - 90)
        return ZStack {
            Circle()
                .fill(Palette.background.opacity(Self.fillOpacity))
            Circle()
                .stroke(Palette.textPrimary.opacity(Self.trackOpacity), lineWidth: Self.ringWidth)
            Circle()
                .trim(from: 0, to: fraction)
                .stroke(Palette.textPrimary.opacity(Self.progressOpacity), lineWidth: Self.ringWidth)
                .rotationEffect(.degrees(-90))
            Circle()
                .fill(Palette.textPrimary)
                .frame(width: Self.dotDiameter, height: Self.dotDiameter)
                .offset(x: radius * cos(angle.radians), y: radius * sin(angle.radians))
            Text(verbatim: "\(model.countdownRemaining)")
                .font(.estela(size: FontSize.hero, weight: .semibold))
                .monospacedDigit()
        }
        .frame(width: Self.ringDiameter, height: Self.ringDiameter)
    }

    private func fraction(at date: Date) -> Double {
        guard let start = model.countdownStartedAt else { return 0 }
        let total = Double(RecorderViewModel.countdownSeconds)
        return min(max(1 - date.timeIntervalSince(start) / total, 0), 1)
    }
}
