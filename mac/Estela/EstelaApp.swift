import EstelaDesignSystem
import EstelaPresentation
import SwiftUI

@main
struct EstelaApp: App {
    private static let settingsWidth: CGFloat = 360

    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate

    var body: some Scene {
        Settings {
            RecorderSettingsView(model: appDelegate.recorder)
                .padding(Spacing.lg)
                .frame(width: Self.settingsWidth)
                .preferredColorScheme(.dark)
        }
        .commands {
            CommandGroup(replacing: .newItem) {
                Button("menu.showRecorder") { appDelegate.coordinator.showRecorder() }
                    .keyboardShortcut("n")
                Button("menu.openRecording") { appDelegate.chooseRecording() }
                    .keyboardShortcut("o")
            }
        }
    }
}
