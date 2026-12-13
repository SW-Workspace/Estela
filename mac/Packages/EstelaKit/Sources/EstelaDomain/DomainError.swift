public enum DomainError: Error, Equatable, Sendable {
    case screenCaptureDenied
    case microphoneDenied
    case sourceUnavailable
    case noFrames
    case emptyRecording
    case invalidRecording
    case captureFailed(String)
    case writingFailed(String)
}
