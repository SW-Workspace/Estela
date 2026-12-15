import EstelaDesignSystem
import SwiftUI

public struct RecorderView: View {
    public static let windowSize = CGSize(width: 600, height: 440)
    static let cardSize = CGSize(width: 320, height: 380)

    private let model: RecorderViewModel

    public init(model: RecorderViewModel) {
        self.model = model
    }

    public var body: some View {
        content
            .frame(width: Self.windowSize.width, height: Self.windowSize.height, alignment: .top)
            .font(.estela(size: FontSize.body))
            .foregroundStyle(Palette.textPrimary)
            .preferredColorScheme(.dark)
            .overlay(alignment: .bottomLeading) {
                Text(verbatim: "taps=\(model.diagnosticMoreTaps) panel=\(String(describing: model.panel))")
                    .font(.system(size: 9))
                    .foregroundStyle(.white)
                    .accessibilityIdentifier("diag.state")
            }
    }

    @ViewBuilder private var content: some View {
        switch model.phase {
        case .ready, .recording, .paused:
            VStack(spacing: Spacing.gutter) {
                RecordingBar(model: model)
                if let panel = model.panel {
                    RecorderPanelView(panel: panel, model: model)
                }
            }
            .padding(Spacing.md)
        case .countdown:
            CountdownCard(model: model)
                .frame(width: Self.cardSize.width, height: Self.cardSize.height)
                .frame(maxHeight: .infinity)
        case .preparing, .saving:
            WaitingCard(model: model)
                .frame(width: Self.cardSize.width, height: Self.cardSize.height)
                .frame(maxHeight: .infinity)
        case .playback:
            Color.clear
        }
    }
}
