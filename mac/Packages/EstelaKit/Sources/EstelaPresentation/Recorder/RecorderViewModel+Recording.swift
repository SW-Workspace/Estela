import EstelaDomain
import Foundation

extension RecorderViewModel {
    private static let titleFormatter: DateFormatter = {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "yyyy-MM-dd HH.mm.ss"
        return formatter
    }()

    func record() async {
        guard phase == .ready, let source = selectedSource else { return }
        panel = nil
        notice = nil
        phase = .preparing
        let request = RecordingRequest(
            source: source,
            frameRate: preferences.frameRate,
            microphone: preferences.microphone,
            title: String(format: Copy.defaultTitle.text, Self.titleFormatter.string(from: Date()))
        )
        do {
            let prepared = try await dependencies.recorder.prepare(request) { [weak self] in
                Task { @MainActor in await self?.handleInterruption() }
            }
            guard phase == .preparing else { return await prepared.discard() }
            session = prepared
            if preferences.countdown == .threeSeconds {
                runCountdown()
            } else {
                await begin()
            }
        } catch {
            fail(with: error)
        }
    }

    func togglePause() async {
        switch phase {
        case .recording:
            phase = .paused
            clock.pause(at: now())
            await session?.pause()
        case .paused:
            phase = .recording
            clock.resume(at: now())
            await session?.resume()
        default:
            return
        }
    }

    func stop() async {
        await finishCapture(presenting: .playback)
    }

    func restart() async {
        guard phase.isCapturing else { return }
        phase = .saving
        await discardSession()
        phase = .ready
        await record()
    }

    public func cancel() async {
        if panel != nil, phase.showsControls {
            panel = nil
            return
        }
        guard phase == .countdown || phase == .preparing else { return }
        await discardSession()
        phase = .ready
    }

    func finishCapture(presenting destination: SavedRecordingDestination) async {
        guard phase.isCapturing else { return await cancel() }
        guard let session else { return }
        self.session = nil
        phase = .saving
        do {
            let project = try await save(session)
            phase = .ready
            if destination == .playback {
                presentPlayback(of: project, notice: nil)
            }
        } catch DomainError.emptyRecording {
            phase = .ready
        } catch {
            phase = .ready
            fail(with: error)
        }
    }

    func save(_ session: any RecordingSession) async throws -> RecordingProject {
        let saving = Task { try await session.stop() }
        savingTask = saving
        defer { savingTask = nil }
        return try await saving.value
    }

    func discardSession() async {
        countdownTask?.cancel()
        countdownTask = nil
        let discarded = session
        session = nil
        await discarded?.discard()
    }

    func fail(with error: any Error) {
        phase = .ready
        show(Notice(error), in: .source)
    }

    private func runCountdown() {
        phase = .countdown
        countdownRemaining = Self.countdownSeconds
        countdownStartedAt = Date()
        navigation?.focusRecorder()
        countdownTask = Task { [weak self, countdownStep] in
            for remaining in stride(from: Self.countdownSeconds, to: 0, by: -1) {
                self?.countdownRemaining = remaining
                try? await Task.sleep(for: countdownStep)
                guard !Task.isCancelled else { return }
            }
            await self?.begin()
        }
    }

    private func begin() async {
        guard let session, phase == .countdown || phase == .preparing else { return }
        countdownTask = nil
        countdownStartedAt = nil
        phase = .recording
        do {
            try await session.start()
            clock = RecordingTimeline()
            clock.begin(at: now())
        } catch {
            await discardSession()
            fail(with: error)
        }
    }

    private func handleInterruption() async {
        switch phase {
        case .recording, .paused:
            guard let session else { return }
            self.session = nil
            phase = .saving
            await saveInterrupted(session)
        case .countdown, .preparing:
            await discardSession()
            fail(with: DomainError.sourceUnavailable)
        default:
            return
        }
    }

    private func saveInterrupted(_ session: any RecordingSession) async {
        do {
            let project = try await save(session)
            phase = .ready
            presentPlayback(of: project, notice: Notice(.sourceClosed))
        } catch {
            fail(with: error)
        }
    }
}

enum SavedRecordingDestination {
    case playback
    case none
}
