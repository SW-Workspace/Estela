import EstelaDomain
import Foundation
import ScreenCaptureKit

final class ScreenCaptureSession: NSObject, RecordingSession, @unchecked Sendable {
    private enum Phase {
        case armed
        case recording
        case paused
        case stopped
    }

    private static let firstFramePolls = 50
    private static let firstFramePollInterval = Duration.milliseconds(100)

    private let queue = DispatchQueue(label: "com.estela.capture", qos: .userInteractive)
    private let request: RecordingRequest
    private let target: CaptureTarget
    private let bundles: ReservedBundles
    private let onInterruption: @Sendable () -> Void
    private let clicks = ClickLatch()
    private let recordedAt = Date(timeIntervalSince1970: Date().timeIntervalSince1970.rounded(.down))
    private var stream: SCStream?
    private var phase = Phase.armed
    private var timeline = RecordingTimeline()
    private var pointer: PointerTrack
    private var latestFrame: CMSampleBuffer?
    private var video: TrackWriter?
    private var audio: TrackWriter?
    private var pointerTimer: DispatchSourceTimer?

    init(
        request: RecordingRequest,
        target: CaptureTarget,
        bundles: ReservedBundles,
        onInterruption: @escaping @Sendable () -> Void
    ) {
        self.request = request
        self.target = target
        self.bundles = bundles
        self.onInterruption = onInterruption
        pointer = PointerTrack(size: target.size)
    }

    func open() async throws {
        let configuration = SCStreamConfiguration.recording(
            size: target.size,
            frameRate: request.frameRate,
            microphone: request.microphone
        )
        let stream = SCStream(filter: target.filter, configuration: configuration, delegate: self)
        do {
            try stream.addStreamOutput(self, type: .screen, sampleHandlerQueue: queue)
            if configuration.captureMicrophone {
                try stream.addStreamOutput(self, type: .microphone, sampleHandlerQueue: queue)
            }
            try await stream.startCapture()
        } catch {
            throw DomainError.captureFailed(error.localizedDescription)
        }
        self.stream = stream
        try await waitForFirstFrame()
    }

    func start() async throws {
        try queue.sync {
            guard phase == .armed, let frame = latestFrame else { throw DomainError.noFrames }
            try FileManager.default.createDirectory(at: bundles.partial.media, withIntermediateDirectories: true)
            let video = try TrackWriter.video(
                url: bundles.partial.screenRecording,
                size: target.size,
                frameRate: request.frameRate
            )
            timeline.begin(at: .hostNow)
            video.append(frame, at: .zero)
            self.video = video
            phase = .recording
            startPointerTimer()
        }
        await MainActor.run { clicks.start() }
    }

    func pause() async {
        queue.sync {
            guard phase == .recording else { return }
            timeline.pause(at: .hostNow)
            phase = .paused
        }
    }

    func resume() async {
        queue.sync {
            guard phase == .paused else { return }
            timeline.resume(at: .hostNow)
            phase = .recording
            if let latestFrame, let time = timeline.recordedTime(at: .hostNow) {
                video?.append(latestFrame, at: time)
            }
        }
    }

    func stop() async throws -> RecordingProject {
        let end = queue.sync { () -> Time in
            let end = timeline.elapsed(at: .hostNow)
            halt()
            return end
        }
        await stopStream()
        guard let video, end > .zero else {
            await removePartialMedia()
            throw DomainError.emptyRecording
        }
        if let latestFrame {
            video.append(latestFrame, at: end)
        }
        let audio = await finishAudio(at: end)
        try await video.finish(at: end)
        let recording = makeRecording(duration: end, audio: audio)
        try ProjectFileStore().save(recording, in: bundles.partial)
        try FileManager.default.moveItem(at: bundles.partial.root, to: bundles.final.root)
        return RecordingProject(bundle: bundles.final, recording: recording)
    }

    func discard() async {
        queue.sync { halt() }
        await stopStream()
        await removePartialMedia()
    }

    private func halt() {
        phase = .stopped
        pointerTimer?.cancel()
        pointerTimer = nil
    }

    private func stopStream() async {
        await MainActor.run { clicks.stop() }
        try? await stream?.stopCapture()
        stream = nil
        queue.sync {}
    }

    private func removePartialMedia() async {
        video?.cancel()
        audio?.cancel()
        try? FileManager.default.removeItem(at: bundles.partial.root)
    }

    private func finishAudio(at end: Time) async -> AudioTrack {
        guard let audio else { return .absent }
        do {
            try await audio.finish(at: end)
            return .microphone
        } catch {
            try? FileManager.default.removeItem(at: bundles.partial.microphoneRecording)
            return .absent
        }
    }

    private func makeRecording(duration: Time, audio: AudioTrack) -> Recording {
        let events = pointer.events.filter { $0.time <= duration }
        return Recording(
            title: request.title,
            size: target.size,
            frameRate: request.frameRate,
            duration: duration,
            audio: audio,
            recordedAt: recordedAt,
            events: events,
            zooms: AutoZoom.zooms(for: events, size: target.size, duration: duration)
        )
    }

    private func waitForFirstFrame() async throws {
        for _ in 0..<Self.firstFramePolls {
            if queue.sync(execute: { latestFrame != nil }) { return }
            try? await Task.sleep(for: Self.firstFramePollInterval)
        }
        await discard()
        throw DomainError.noFrames
    }

    private func startPointerTimer() {
        let timer = DispatchSource.makeTimerSource(queue: queue)
        let interval = DispatchTimeInterval.nanoseconds(Int(request.frameRate.frameDuration.nanoseconds))
        timer.schedule(deadline: .now(), repeating: interval)
        timer.setEventHandler { [weak self] in self?.samplePointer() }
        timer.resume()
        pointerTimer = timer
    }

    private func samplePointer() {
        let latched = clicks.take()
        guard phase == .recording, let time = timeline.recordedTime(at: .hostNow) else { return }
        pointer.record(PointerReader.sample(in: target, latched: latched), at: time)
    }
}

extension ScreenCaptureSession: SCStreamOutput, SCStreamDelegate {
    func stream(_ stream: SCStream, didOutputSampleBuffer sampleBuffer: CMSampleBuffer, of type: SCStreamOutputType) {
        guard phase != .stopped else { return }
        switch type {
        case .screen:
            receiveFrame(sampleBuffer)
        case .microphone:
            receiveAudio(sampleBuffer)
        default:
            return
        }
    }

    func stream(_ stream: SCStream, didStopWithError error: any Error) {
        onInterruption()
    }

    private func receiveFrame(_ buffer: CMSampleBuffer) {
        guard buffer.isCompleteFrame else { return }
        latestFrame = buffer
        guard let time = recordingTime(of: buffer) else { return }
        video?.append(buffer, at: time)
    }

    private func receiveAudio(_ buffer: CMSampleBuffer) {
        guard let time = recordingTime(of: buffer) else { return }
        if audio == nil, let format = buffer.formatDescription {
            audio = try? TrackWriter.audio(url: bundles.partial.microphoneRecording, format: format)
        }
        audio?.append(buffer, at: time)
    }

    private func recordingTime(of buffer: CMSampleBuffer) -> Time? {
        guard phase == .recording else { return nil }
        return timeline.recordedTime(at: Time(buffer.presentationTimeStamp))
    }
}
