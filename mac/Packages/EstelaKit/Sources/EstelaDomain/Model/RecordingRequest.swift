public struct RecordingRequest: Hashable, Sendable {
    public let source: CaptureSource
    public let frameRate: FrameRate
    public let microphone: MicrophoneInput
    public let title: String

    public init(source: CaptureSource, frameRate: FrameRate, microphone: MicrophoneInput, title: String) {
        self.source = source
        self.frameRate = frameRate
        self.microphone = microphone
        self.title = title
    }
}
