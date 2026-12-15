public protocol ScreenRecorder: Sendable {
    func prepare(_ request: RecordingRequest, onInterruption: @escaping @Sendable () -> Void) async throws
        -> any RecordingSession
}

public protocol RecordingSession: Sendable {
    func start() async throws
    func pause() async
    func resume() async
    func stop() async throws -> RecordingProject
    func discard() async
}
