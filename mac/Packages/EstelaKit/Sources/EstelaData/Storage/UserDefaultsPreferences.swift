import EstelaDomain
import Foundation

public struct UserDefaultsPreferences: PreferencesStore, @unchecked Sendable {
    private static let key = "recorderPreferences"

    private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
    }

    public func load() -> RecorderPreferences {
        guard let data = defaults.data(forKey: Self.key) else { return RecorderPreferences() }
        return (try? JSONDecoder().decode(RecorderPreferences.self, from: data)) ?? RecorderPreferences()
    }

    public func save(_ preferences: RecorderPreferences) {
        guard let data = try? JSONEncoder().encode(preferences) else { return }
        defaults.set(data, forKey: Self.key)
    }
}
