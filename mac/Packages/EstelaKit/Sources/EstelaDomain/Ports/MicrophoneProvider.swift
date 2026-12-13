public protocol MicrophoneProvider: Sendable {
    func microphones() -> [MicrophoneDevice]
}
