import CoreGraphics
import EstelaDomain
import Foundation
import ScreenCaptureKit

public struct ScreenCaptureRecorder: ScreenRecorder {
    private let destination: RecordingDestination

    public init(directory: URL = Self.defaultDirectory) {
        destination = RecordingDestination(directory: directory)
    }

    public static var defaultDirectory: URL {
        let movies = FileManager.default.urls(for: .moviesDirectory, in: .userDomainMask).first
        return (movies ?? FileManager.default.temporaryDirectory).appending(path: "Estela", directoryHint: .isDirectory)
    }

    public func prepare(
        _ request: RecordingRequest,
        onInterruption: @escaping @Sendable () -> Void
    ) async throws -> any RecordingSession {
        guard CGPreflightScreenCaptureAccess() else { throw DomainError.screenCaptureDenied }
        if request.microphone != .muted {
            try await MicrophoneAccess.require()
        }
        let target = try CaptureTarget.resolve(request.source, in: try await SCShareableContent.recordable())
        let bundles = try destination.reserve(title: request.title)
        let session = ScreenCaptureSession(
            request: request,
            target: target,
            bundles: bundles,
            onInterruption: onInterruption
        )
        try await session.open()
        return session
    }
}
