@testable import EstelaData
import EstelaDomain
import Foundation
import Testing

struct UserDefaultsPreferencesTests {
    private func makeDefaults() throws -> UserDefaults {
        let suite = "EstelaTests-\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suite))
        defaults.removePersistentDomain(forName: suite)
        return defaults
    }

    @Test func startsWithTheDefaults() throws {
        #expect(UserDefaultsPreferences(defaults: try makeDefaults()).load() == RecorderPreferences())
    }

    @Test func remembersSavedPreferences() throws {
        let store = UserDefaultsPreferences(defaults: try makeDefaults())
        let preferences = RecorderPreferences(countdown: .off, frameRate: .thirty, microphone: .device(id: "usb"))
        store.save(preferences)
        #expect(store.load() == preferences)
    }
}
