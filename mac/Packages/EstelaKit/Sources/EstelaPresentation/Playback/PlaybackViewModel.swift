import AVFoundation
import EstelaDomain
import Observation

@MainActor
@Observable
public final class PlaybackViewModel {
    private static let endTolerance = 0.05
    private static let seekTimescale: CMTimeScale = 600

    let project: RecordingProject
    @ObservationIgnored let player = AVPlayer()
    var notice: Notice?
    var autoZoom = true
    private(set) var isLoaded = false
    private var scrubPosition: Double?
    @ObservationIgnored var onNewRecording: () -> Void = {}
    @ObservationIgnored var onOpen: () -> Void = {}
    @ObservationIgnored var onClose: () -> Void = {}

    init(project: RecordingProject, notice: Notice?) {
        self.project = project
        self.notice = notice
    }

    public var title: String { recording.title }
    var recording: Recording { project.recording }
    var duration: Double { recording.duration.seconds }
    var isPlaying: Bool { player.rate != 0 }

    var position: Double {
        scrubPosition ?? min(max(player.currentTime().seconds, 0), duration)
    }

    var currentTime: Time {
        Time(seconds: position) ?? .zero
    }

    func load() async {
        guard !isLoaded else { return }
        do {
            player.replaceCurrentItem(with: AVPlayerItem(asset: try await composition()))
            isLoaded = true
        } catch {
            notice = Notice(error)
        }
    }

    func togglePlay() {
        guard !isPlaying else { return player.pause() }
        if position >= duration - Self.endTolerance {
            seek(to: 0)
        }
        player.play()
    }

    func scrub(to seconds: Double) {
        scrubPosition = seconds
        seek(to: seconds)
    }

    func endScrubbing() {
        scrubPosition = nil
    }

    func step(by frames: Int) {
        player.pause()
        player.currentItem?.step(byCount: frames)
    }

    public func pause() {
        player.pause()
    }

    private func seek(to seconds: Double) {
        player.pause()
        let time = CMTime(seconds: seconds, preferredTimescale: Self.seekTimescale)
        player.seek(to: time, toleranceBefore: .zero, toleranceAfter: .zero)
    }

    private func composition() async throws -> AVComposition {
        let composition = AVMutableComposition()
        try await insert(.video, from: project.bundle.screenRecording, into: composition)
        if recording.audio == .microphone {
            try await insert(.audio, from: project.bundle.microphoneRecording, into: composition)
        }
        return composition
    }

    private func insert(_ type: AVMediaType, from url: URL, into composition: AVMutableComposition) async throws {
        let asset = AVURLAsset(url: url)
        guard let track = try await asset.loadTracks(withMediaType: type).first else {
            throw DomainError.invalidRecording
        }
        let range = try await track.load(.timeRange)
        let target = composition.addMutableTrack(withMediaType: type, preferredTrackID: kCMPersistentTrackID_Invalid)
        try target?.insertTimeRange(range, of: track, at: range.start)
    }
}
