import EstelaDomain

struct Notice: Equatable, Sendable {
    let message: Copy
    let detail: String?

    init(_ message: Copy, detail: String? = nil) {
        self.message = message
        self.detail = detail
    }

    init(_ error: any Error) {
        switch error as? DomainError {
        case .screenCaptureDenied:
            self.init(.screenPermissionError)
        case .microphoneDenied:
            self.init(.microphonePermissionError)
        case .sourceUnavailable:
            self.init(.sourceUnavailableError)
        case .noFrames:
            self.init(.noFramesError)
        case .invalidRecording:
            self.init(.invalidRecordingError)
        case .captureFailed(let detail), .writingFailed(let detail):
            self.init(.unexpectedError, detail: detail)
        case .emptyRecording, nil:
            self.init(.unexpectedError, detail: error.localizedDescription)
        }
    }
}
