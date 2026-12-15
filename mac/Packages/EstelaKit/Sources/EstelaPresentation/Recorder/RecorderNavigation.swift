import Foundation

@MainActor
public protocol RecorderNavigation: AnyObject {
    func showRecorder()
    func focusRecorder()
    func showPlayback(_ playback: PlaybackViewModel)
    func closePlayback()
    func chooseRecording() async -> URL?
    func quit()
}
