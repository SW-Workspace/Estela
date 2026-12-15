public enum Shortcut: Sendable {
    case recordOrStop
    case pauseOrResume
}

public enum ShortcutStatus: Sendable {
    case pending
    case ready
    case unavailable
}
