public enum Countdown: String, Codable, Sendable {
    case threeSeconds
    case off
}

public struct RecorderPreferences: Hashable, Codable, Sendable {
    public var countdown: Countdown
    public var frameRate: FrameRate
    public var microphone: MicrophoneInput

    public init(
        countdown: Countdown = .threeSeconds,
        frameRate: FrameRate = .sixty,
        microphone: MicrophoneInput = .muted
    ) {
        self.countdown = countdown
        self.frameRate = frameRate
        self.microphone = microphone
    }
}
