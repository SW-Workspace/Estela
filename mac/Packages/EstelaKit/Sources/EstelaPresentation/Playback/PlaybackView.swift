import AppKit
import EstelaDesignSystem
import SwiftUI

public struct PlaybackView: View {
    public static let defaultSize = CGSize(width: 960, height: 600)
    public static let minimumSize = CGSize(width: 640, height: 420)
    private static let transportRefresh = 1.0 / 30

    private let model: PlaybackViewModel

    public init(model: PlaybackViewModel) {
        self.model = model
    }

    public var body: some View {
        VStack(spacing: Spacing.gutter) {
            header
            ZoomedStage(model: model)
            TimelineView(.periodic(from: .now, by: Self.transportRefresh)) { context in
                VStack(spacing: Spacing.gutter) {
                    PlaybackSlider(model: model, tick: context.date)
                    PlaybackTransport(model: model, tick: context.date)
                }
            }
            if let notice = model.notice {
                NoticeView(notice: notice) { model.notice = nil }
            }
        }
        .padding(Spacing.md)
        .frame(minWidth: Self.minimumSize.width, minHeight: Self.minimumSize.height)
        .background(Palette.background)
        .font(.estela(size: FontSize.body))
        .foregroundStyle(Palette.textPrimary)
        .preferredColorScheme(.dark)
        .task { await model.load() }
    }

    private var header: some View {
        HStack(spacing: Spacing.sm) {
            Text(verbatim: model.title)
                .font(.estela(size: FontSize.headline))
                .lineLimit(1)
                .frame(maxWidth: .infinity, alignment: .leading)
            IconButton(icon: .film, label: .newRecording) { model.onNewRecording() }
            IconButton(icon: .folder, label: .openRecording) { model.onOpen() }
            IconButton(icon: .close, label: .close) { model.onClose() }
        }
    }
}

private struct PlaybackSlider: View {
    private static let minimumRange = 0.001

    let model: PlaybackViewModel
    let tick: Date

    var body: some View {
        Slider(
            value: Binding(get: { model.position }, set: { model.scrub(to: $0) }),
            in: 0...max(model.duration, Self.minimumRange)
        ) {
            Text(Copy.position.key)
        } onEditingChanged: { isEditing in
            if !isEditing {
                model.endScrubbing()
            }
        }
        .labelsHidden()
        .tint(Palette.accent)
        .accessibilityIdentifier(Copy.position.rawValue)
    }
}

private struct PlaybackTransport: View {
    let model: PlaybackViewModel
    let tick: Date

    var body: some View {
        HStack(spacing: Spacing.sm) {
            IconButton(icon: .chevronLeft, label: .previousFrame) { model.step(by: -1) }
            IconButton(
                icon: model.isPlaying ? .pause : .play,
                label: model.isPlaying ? .pausePlayback : .play
            ) { model.togglePlay() }
            IconButton(icon: .chevronRight, label: .nextFrame) { model.step(by: 1) }
            Text(verbatim: clock)
                .font(.estela(size: FontSize.callout).monospacedDigit())
            IconButton(icon: .maximize, label: .fullScreen) { NSApp.keyWindow?.toggleFullScreen(nil) }
            Spacer()
            HStack(spacing: Spacing.sm) {
                IconView(.zoom)
                    .foregroundStyle(Palette.textSecondary)
                Text(verbatim: "\(model.recording.zooms.count)")
                    .font(.estela(size: FontSize.small))
                    .foregroundStyle(Palette.textSecondary)
                Toggle(isOn: Binding(get: { model.autoZoom }, set: { model.autoZoom = $0 })) {
                    Text(Copy.autoZoom.key)
                }
                .toggleStyle(.switch)
                .labelsHidden()
                .tint(Palette.accent)
                .accessibilityIdentifier(Copy.autoZoom.rawValue)
            }
            .help(Text(Copy.autoZoom.key))
        }
    }

    private var clock: String {
        "\(ClockFormat.hoursMinutesSeconds(model.position)) / \(ClockFormat.hoursMinutesSeconds(model.duration))"
    }
}
