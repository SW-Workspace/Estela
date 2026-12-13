import EstelaDomain
import Foundation

extension RecorderViewModel {
    public func open(_ url: URL) {
        guard phase == .ready || phase == .playback else { return }
        do {
            presentPlayback(of: try dependencies.store.load(url), notice: nil)
        } catch let error where phase == .playback {
            playback?.notice = Notice(error)
        } catch {
            fail(with: error)
        }
    }

    func chooseRecording() async {
        guard phase == .ready || phase == .playback, let url = await navigation?.chooseRecording() else { return }
        open(url)
    }

    public func playbackDidClose() {
        guard phase == .playback else { return }
        returnToRecorder()
    }

    public func prepareForTermination() async {
        if let savingTask {
            _ = await savingTask.result
        } else if phase.isCapturing {
            await finishCapture(presenting: .none)
        } else {
            await discardSession()
        }
    }

    func quit() async {
        await prepareForTermination()
        navigation?.quit()
    }

    func presentPlayback(of project: RecordingProject, notice: Notice?) {
        panel = nil
        let playback = PlaybackViewModel(project: project, notice: notice)
        playback.onNewRecording = { [weak self] in self?.startNewRecording() }
        playback.onOpen = { [weak self] in Task { await self?.chooseRecording() } }
        playback.onClose = { [weak self] in Task { await self?.quit() } }
        self.playback = playback
        phase = .playback
        navigation?.showPlayback(playback)
    }

    private func startNewRecording() {
        navigation?.closePlayback()
        returnToRecorder()
    }

    private func returnToRecorder() {
        playback = nil
        phase = .ready
        navigation?.showRecorder()
        Task { await refreshSources() }
    }
}
