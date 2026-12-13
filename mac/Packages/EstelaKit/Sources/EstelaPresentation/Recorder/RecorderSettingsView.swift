import EstelaDesignSystem
import EstelaDomain
import SwiftUI

public struct RecorderSettingsView: View {
    private let model: RecorderViewModel

    public init(model: RecorderViewModel) {
        self.model = model
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Spacing.md) {
            HStack {
                Text(Copy.frameRate.key)
                Spacer()
                Picker(selection: frameRate) {
                    ForEach(FrameRate.allCases, id: \.self) { rate in
                        Text(verbatim: "\(rate.framesPerSecond)").tag(rate)
                    }
                } label: {
                    Text(Copy.frameRate.key)
                }
                .labelsHidden()
                .fixedSize()
                .accessibilityIdentifier(Copy.frameRate.rawValue)
            }
            Toggle(isOn: countdown) {
                Text(Copy.countdownSetting.key)
            }
            .toggleStyle(.checkbox)
            .accessibilityIdentifier(Copy.countdownSetting.rawValue)
        }
        .disabled(model.phase != .ready)
    }

    private var frameRate: Binding<FrameRate> {
        Binding(get: { model.preferences.frameRate }, set: { model.setFrameRate($0) })
    }

    private var countdown: Binding<Bool> {
        Binding(
            get: { model.preferences.countdown == .threeSeconds },
            set: { model.setCountdown($0 ? .threeSeconds : .off) }
        )
    }
}
