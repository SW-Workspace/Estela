public protocol CaptureSourceProvider: Sendable {
    func sources() async throws -> [CaptureSource]
    func requestAccess()
}
