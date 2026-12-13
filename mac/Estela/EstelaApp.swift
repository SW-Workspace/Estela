import EstelaPresentation
import SwiftUI

@main
struct EstelaApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate

    var body: some Scene {
        Settings {
            RecorderSettingsView(model: appDelegate.recorder)
                .padding(24)
                .frame(width: 360)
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
