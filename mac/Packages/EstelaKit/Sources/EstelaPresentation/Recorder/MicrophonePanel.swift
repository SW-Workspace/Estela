import EstelaDesignSystem
import EstelaDomain
import SwiftUI

struct MicrophonePanel: View {
    let model: RecorderViewModel

    var body: some View {
        VStack(spacing: Spacing.gutter) {
            PanelHeading(title: .microphone, model: model)
            if model.phase == .ready {
                Picker(selection: selection) {
                    Text(Copy.noAudio.key).tag(MicrophoneInput.muted)
                    Text(Copy.defaultMicrophone.key).tag(MicrophoneInput.systemDefault)
                    ForEach(model.microphones, id: \.self) { device in
                        Text(verbatim: device.name).tag(MicrophoneInput.device(id: device.id))
                    }
                    if isSelectedDeviceMissing {
                        Text(Copy.microphoneUnavailable.key).tag(model.preferences.microphone)
                    }
                } label: {
                    Text(Copy.microphone.key)
                }
                .labelsHidden()
                .accessibilityIdentifier("recorder.microphonePicker")
            } else {
                Text(verbatim: currentName)
                    .font(.estela(size: FontSize.callout))
            }
        }
    }

    private var selection: Binding<MicrophoneInput> {
        Binding(get: { model.preferences.microphone }, set: { model.setMicrophone($0) })
    }

    private var isSelectedDeviceMissing: Bool {
        guard case .device(let id) = model.preferences.microphone else { return false }
        return !model.microphones.contains { $0.id == id }
    }

    private var currentName: String {
        switch model.preferences.microphone {
        case .muted: Copy.noAudio.text
        case .systemDefault: Copy.defaultMicrophone.text
        case .device(let id): model.microphones.first { $0.id == id }?.name ?? Copy.microphone.text
        }
    }
}
