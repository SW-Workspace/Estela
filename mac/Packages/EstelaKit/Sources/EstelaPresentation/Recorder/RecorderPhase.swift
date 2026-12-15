public enum RecorderPhase: Sendable {
    case ready
    case preparing
    case countdown
    case recording
    case paused
    case saving
    case playback

    var showsControls: Bool {
        self == .ready || self == .recording || self == .paused
    }

    var isCapturing: Bool {
        self == .recording || self == .paused
    }

    public var isActive: Bool {
        self != .ready && self != .playback
    }
}

public enum RecorderPanel: Sendable {
    case source
    case microphone
    case menu
    case settings
    case shortcuts
}
