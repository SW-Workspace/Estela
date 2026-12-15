import AVFoundation
import EstelaDomain

public struct CaptureDeviceMicrophones: MicrophoneProvider {
    public init() {}

    public func microphones() -> [MicrophoneDevice] {
        let discovery = AVCaptureDevice.DiscoverySession(
            deviceTypes: [.microphone, .external],
            mediaType: .audio,
            position: .unspecified
        )
        return discovery.devices
            .map { MicrophoneDevice(id: $0.uniqueID, name: $0.localizedName) }
            .sorted { $0.name.localizedStandardCompare($1.name) == .orderedAscending }
    }
}

enum MicrophoneAccess {
    static func require() async throws {
        switch AVCaptureDevice.authorizationStatus(for: .audio) {
        case .authorized:
            return
        case .notDetermined:
            guard await AVCaptureDevice.requestAccess(for: .audio) else { throw DomainError.microphoneDenied }
        default:
            throw DomainError.microphoneDenied
        }
    }
}
