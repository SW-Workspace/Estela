public protocol PreferencesStore: Sendable {
    func load() -> RecorderPreferences
    func save(_ preferences: RecorderPreferences)
}
