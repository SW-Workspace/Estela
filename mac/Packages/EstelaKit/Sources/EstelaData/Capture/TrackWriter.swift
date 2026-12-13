import AVFoundation
import EstelaDomain
import ScreenCaptureKit

final class TrackWriter {
    private static let fragmentInterval = CMTime(seconds: 10, preferredTimescale: 600)
    private static let videoBitsPerPixel = 0.06
    private static let keyFrameIntervalSeconds = 2
    private static let audioSampleRate = 48_000
    private static let audioBitRate = 128_000
    private static let maximumAudioChannels: UInt32 = 2

    private let writer: AVAssetWriter
    private let input: AVAssetWriterInput
    private var lastTime: Time?

    private init(url: URL, fileType: AVFileType, input: AVAssetWriterInput) throws {
        writer = try AVAssetWriter(outputURL: url, fileType: fileType)
        writer.movieFragmentInterval = Self.fragmentInterval
        input.expectsMediaDataInRealTime = true
        guard writer.canAdd(input) else { throw DomainError.writingFailed(url.lastPathComponent) }
        writer.add(input)
        self.input = input
        guard writer.startWriting() else {
            throw DomainError.writingFailed(writer.error?.localizedDescription ?? url.lastPathComponent)
        }
        writer.startSession(atSourceTime: .zero)
    }

    static func video(url: URL, size: PixelSize, frameRate: FrameRate) throws -> TrackWriter {
        let pixelsPerSecond = Double(size.width * size.height * frameRate.framesPerSecond)
        let compression: [String: Any] = [
            AVVideoAverageBitRateKey: Int(pixelsPerSecond * videoBitsPerPixel),
            AVVideoExpectedSourceFrameRateKey: frameRate.framesPerSecond,
            AVVideoMaxKeyFrameIntervalKey: frameRate.framesPerSecond * keyFrameIntervalSeconds,
            AVVideoAllowFrameReorderingKey: false,
        ]
        let settings: [String: Any] = [
            AVVideoCodecKey: AVVideoCodecType.hevc,
            AVVideoWidthKey: size.width,
            AVVideoHeightKey: size.height,
            AVVideoCompressionPropertiesKey: compression,
            AVVideoColorPropertiesKey: [
                AVVideoColorPrimariesKey: AVVideoColorPrimaries_ITU_R_709_2,
                AVVideoTransferFunctionKey: AVVideoTransferFunction_ITU_R_709_2,
                AVVideoYCbCrMatrixKey: AVVideoYCbCrMatrix_ITU_R_709_2,
            ],
        ]
        let input = AVAssetWriterInput(mediaType: .video, outputSettings: settings)
        return try TrackWriter(url: url, fileType: .mp4, input: input)
    }

    static func audio(url: URL, format: CMFormatDescription) throws -> TrackWriter {
        let sourceChannels = CMAudioFormatDescriptionGetStreamBasicDescription(format)?.pointee.mChannelsPerFrame ?? 1
        let settings: [String: Any] = [
            AVFormatIDKey: kAudioFormatMPEG4AAC,
            AVSampleRateKey: audioSampleRate,
            AVNumberOfChannelsKey: min(max(sourceChannels, 1), maximumAudioChannels),
            AVEncoderBitRateKey: audioBitRate,
        ]
        let input = AVAssetWriterInput(mediaType: .audio, outputSettings: settings, sourceFormatHint: format)
        return try TrackWriter(url: url, fileType: .m4a, input: input)
    }

    func append(_ buffer: CMSampleBuffer, at time: Time) {
        guard lastTime.map({ time > $0 }) ?? true, input.isReadyForMoreMediaData,
              let retimed = try? buffer.retimed(to: time), input.append(retimed) else { return }
        lastTime = time
    }

    func finish(at end: Time) async throws {
        guard writer.status == .writing else {
            throw DomainError.writingFailed(writer.error?.localizedDescription ?? writer.outputURL.lastPathComponent)
        }
        input.markAsFinished()
        writer.endSession(atSourceTime: end.mediaTime)
        await writer.finishWriting()
        guard writer.status == .completed else {
            throw DomainError.writingFailed(writer.error?.localizedDescription ?? writer.outputURL.lastPathComponent)
        }
    }

    func cancel() {
        writer.cancelWriting()
    }
}

extension CMSampleBuffer {
    var isCompleteFrame: Bool {
        let attachments = CMSampleBufferGetSampleAttachmentsArray(self, createIfNecessary: false)
            as? [[SCStreamFrameInfo: Any]]
        guard let rawStatus = attachments?.first?[.status] as? Int else { return false }
        return SCFrameStatus(rawValue: rawStatus) == .complete
    }

    func retimed(to time: Time) throws -> CMSampleBuffer {
        let offset = time.mediaTime - presentationTimeStamp
        let timing = try sampleTimingInfos().map { info in
            var shifted = info
            shifted.presentationTimeStamp = info.presentationTimeStamp + offset
            if info.decodeTimeStamp.isValid {
                shifted.decodeTimeStamp = info.decodeTimeStamp + offset
            }
            return shifted
        }
        return try CMSampleBuffer(copying: self, withNewTiming: timing)
    }
}

extension Time {
    private static let nanosecondTimescale: CMTimeScale = 1_000_000_000

    init(_ mediaTime: CMTime) {
        let converted = CMTimeConvertScale(mediaTime, timescale: Self.nanosecondTimescale, method: .default)
        self.init(nanoseconds: converted.value)
    }

    var mediaTime: CMTime {
        CMTime(value: nanoseconds, timescale: Self.nanosecondTimescale)
    }

    static var hostNow: Time {
        Time(CMClockGetTime(CMClockGetHostTimeClock()))
    }
}
