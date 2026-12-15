import EstelaDomain

public struct RecorderDependencies {
    let sources: any CaptureSourceProvider
    let microphones: any MicrophoneProvider
    let recorder: any ScreenRecorder
    let store: any RecordingStore
    let preferences: any PreferencesStore
    let shortcuts: any GlobalShortcuts

    public init(
        sources: any CaptureSourceProvider,
        microphones: any MicrophoneProvider,
        recorder: any ScreenRecorder,
        store: any RecordingStore,
        preferences: any PreferencesStore,
        shortcuts: any GlobalShortcuts
    ) {
        self.sources = sources
        self.microphones = microphones
        self.recorder = recorder
        self.store = store
        self.preferences = preferences
        self.shortcuts = shortcuts
    }
}
