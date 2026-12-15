import EstelaDesignSystem
import EstelaDomain
import SwiftUI

struct RecordingBar: View {
    static let height: CGFloat = 56
    private static let sourceChipWidth: CGFloat = 168
    private static let timerTint = 0.13
    private static let elapsedRefresh = 0.25
    private static let chevronSize: CGFloat = 10
    private static let badgeIconSize: CGFloat = 14
    private static let stopIconSize: CGFloat = 13

    let model: RecorderViewModel

    var body: some View {
        HStack(spacing: Spacing.sm) {
            IconView(.grip)
                .foregroundStyle(Palette.textSecondary)
                .padding(Spacing.sm)
                .contentShape(Rectangle())
                .gesture(WindowDragGesture())
                .help(Text(Copy.move.key))
                .accessibilityElement()
                .accessibilityLabel(Text(Copy.move.key))
                .accessibilityIdentifier(Copy.move.rawValue)
            if model.phase.isCapturing {
                activeControls
            } else {
                readyControls
            }
            IconButton(icon: .more, label: .more) { model.togglePanel(.menu) }
        }
        .padding(.horizontal, Spacing.gutter)
        .frame(height: Self.height)
        .frame(maxWidth: .infinity)
        .background {
            Capsule()
                .fill(.clear)
                .contentShape(Capsule())
                .gesture(WindowDragGesture())
        }
        .pillSurface()
    }

    @ViewBuilder private var readyControls: some View {
        Button { model.togglePanel(.source) } label: {
            HStack(spacing: Spacing.sm) {
                IconView(model.sourceKind.icon)
                    .foregroundStyle(Palette.textSecondary)
                Text(verbatim: sourceName)
                    .lineLimit(1)
                    .frame(maxWidth: .infinity, alignment: .leading)
                IconView(.chevronDown, size: Self.chevronSize)
                    .foregroundStyle(Palette.textSecondary)
            }
            .padding(.horizontal, Spacing.gutter)
            .padding(.vertical, Spacing.sm)
            .frame(width: Self.sourceChipWidth)
        }
        .buttonStyle(.estela(.chip))
        .accessibilityIdentifier("recorder.source")
        MicrophoneChip(model: model)
        Spacer(minLength: 0)
        Button { Task { await model.record() } } label: {
            HStack(spacing: Spacing.sm) {
                IconView(.film, size: Self.badgeIconSize)
                Text(Copy.record.key)
            }
            .padding(.horizontal, Spacing.md)
            .padding(.vertical, Spacing.sm)
        }
        .buttonStyle(.estela(.record))
        .disabled(model.selectedSource == nil)
        .accessibilityIdentifier(Copy.record.rawValue)
    }

    @ViewBuilder private var activeControls: some View {
        let isPaused = model.phase == .paused
        let tint = isPaused ? Palette.warning : Palette.record
        TimelineView(.periodic(from: .now, by: Self.elapsedRefresh)) { _ in
            HStack(spacing: Spacing.sm) {
                IconView(.film, size: Self.badgeIconSize)
                    .foregroundStyle(tint)
                Text(verbatim: ClockFormat.minutesSeconds(model.elapsedSeconds))
                    .font(.estela(size: FontSize.callout).monospacedDigit())
                if isPaused {
                    Text(Copy.paused.key)
                        .font(.estela(size: FontSize.caption))
                        .foregroundStyle(tint)
                }
            }
            .padding(.horizontal, Spacing.gutter)
            .padding(.vertical, Spacing.sm)
            .background(tint.opacity(Self.timerTint), in: Capsule())
        }
        MicrophoneChip(model: model)
        Spacer(minLength: 0)
        IconButton(
            icon: isPaused ? .play : .pause,
            label: isPaused ? .resume : .pause,
            variant: isPaused ? .resume : .chip
        ) { Task { await model.togglePause() } }
        Button { Task { await model.stop() } } label: {
            HStack(spacing: Spacing.sm) {
                IconView(.stop, size: Self.stopIconSize)
                    .foregroundStyle(Palette.record)
                Text(Copy.stop.key)
            }
            .padding(.horizontal, Spacing.gutter)
            .padding(.vertical, Spacing.sm)
        }
        .buttonStyle(.estela(.stop))
        .accessibilityIdentifier(Copy.stop.rawValue)
        IconButton(icon: .restart, label: .restart) { Task { await model.restart() } }
    }

    private var sourceName: String {
        guard let name = model.selectedSource?.name, !name.isEmpty else { return model.sourceKind.title.text }
        return name
    }
}

private struct MicrophoneChip: View {
    private static let iconSize: CGFloat = 15

    let model: RecorderViewModel

    var body: some View {
        let isMuted = model.preferences.microphone == .muted
        Button { model.togglePanel(.microphone) } label: {
            HStack(spacing: Spacing.sm) {
                IconView(isMuted ? .micOff : .mic, size: Self.iconSize)
                Text((isMuted ? Copy.noAudio : Copy.microphone).key)
                    .font(.estela(size: FontSize.small))
            }
            .padding(Spacing.sm)
        }
        .buttonStyle(.estela(isMuted ? .muted : .chip))
        .accessibilityIdentifier(Copy.microphone.rawValue)
    }
}

extension SourceKind {
    var icon: EstelaIcon {
        switch self {
        case .display: .monitor
        case .window: .window
        }
    }

    var title: Copy {
        switch self {
        case .display: .sourceDisplay
        case .window: .sourceWindow
        }
    }
}
