import AVFoundation
@testable import EstelaData
import EstelaDomain
import Testing

struct TrackWriterTests {
    private static let size = PixelSize(width: 128, height: 128)

    private func frame() throws -> CMSampleBuffer {
        var pixelBuffer: CVPixelBuffer?
        CVPixelBufferCreate(nil, Self.size.width, Self.size.height, kCVPixelFormatType_32BGRA, nil, &pixelBuffer)
        let image = try #require(pixelBuffer)
        let format = try CMVideoFormatDescription(imageBuffer: image)
        let timing = CMSampleTimingInfo(
            duration: .invalid,
            presentationTimeStamp: CMTime(value: 42, timescale: 1),
            decodeTimeStamp: .invalid
        )
        return try CMSampleBuffer(imageBuffer: image, formatDescription: format, sampleTiming: timing)
    }

    @Test func writesRetimedFramesUpToTheRequestedEnd() async throws {
        let directory = try TemporaryDirectory()
        let url = directory.url.appending(path: "screen.mp4")
        let writer = try TrackWriter.video(url: url, size: Self.size, frameRate: .thirty)
        let buffer = try frame()
        for index in 0..<10 {
            writer.append(buffer, at: Time(nanoseconds: Int64(index) * FrameRate.thirty.frameDuration.nanoseconds))
        }
        writer.append(buffer, at: Time(milliseconds: 100))
        let end = Time(milliseconds: 2_000)
        writer.append(buffer, at: end)
        try await writer.finish(at: end)
        let duration = try await AVURLAsset(url: url).load(.duration)
        #expect(abs(duration.seconds - end.seconds) < 0.05)
    }

    @Test func reportsAFailedWriterInsteadOfFinishingIt() async throws {
        let directory = try TemporaryDirectory()
        let url = directory.url.appending(path: "screen.mp4")
        let writer = try TrackWriter.video(url: url, size: Self.size, frameRate: .sixty)
        writer.append(try frame(), at: .zero)
        writer.cancel()
        await #expect(throws: DomainError.self) {
            try await writer.finish(at: Time(milliseconds: 100))
        }
    }
}
