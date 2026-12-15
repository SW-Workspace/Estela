import AppKit
import EstelaDomain
import ScreenCaptureKit

public struct ScreenCaptureSources: CaptureSourceProvider, @unchecked Sendable {
    private static let minimumWindowSide: CGFloat = 64
    private static let requestedKey = "screenCaptureRequested"
    private static let settingsURL = URL(
        string: "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
    )

    private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
    }

    public func sources() async throws -> [CaptureSource] {
        guard CGPreflightScreenCaptureAccess() else { throw DomainError.screenCaptureDenied }
        let content = try await SCShareableContent.recordable()
        let names = await MainActor.run { Self.displayNames() }
        let displays = content.displays.map { display in
            CaptureSource(id: display.displayID, name: names[display.displayID] ?? "", kind: .display)
        }
        let windows = content.windows.filter(Self.isRecordable).map { window in
            CaptureSource(id: window.windowID, name: Self.name(of: window), kind: .window)
        }
        return displays + windows.sorted { $0.name.localizedStandardCompare($1.name) == .orderedAscending }
    }

    public func requestAccess() {
        let hasAskedBefore = defaults.bool(forKey: Self.requestedKey)
        defaults.set(true, forKey: Self.requestedKey)
        guard !CGRequestScreenCaptureAccess(), hasAskedBefore, let settingsURL = Self.settingsURL else { return }
        NSWorkspace.shared.open(settingsURL)
    }

    @MainActor
    private static func displayNames() -> [CGDirectDisplayID: String] {
        let key = NSDeviceDescriptionKey("NSScreenNumber")
        let pairs = NSScreen.screens.compactMap { screen in
            (screen.deviceDescription[key] as? CGDirectDisplayID).map { ($0, screen.localizedName) }
        }
        return Dictionary(pairs) { first, _ in first }
    }

    private static func isRecordable(_ window: SCWindow) -> Bool {
        window.windowLayer == 0
            && window.isOnScreen
            && window.frame.width >= minimumWindowSide
            && window.frame.height >= minimumWindowSide
            && window.owningApplication?.processID != ProcessInfo.processInfo.processIdentifier
            && !name(of: window).isEmpty
    }

    private static func name(of window: SCWindow) -> String {
        let application = window.owningApplication?.applicationName ?? ""
        let title = window.title ?? ""
        return [application, title].filter { !$0.isEmpty }.joined(separator: " — ")
    }
}

extension SCShareableContent {
    static func recordable() async throws -> SCShareableContent {
        do {
            return try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
        } catch {
            throw DomainError.captureFailed(error.localizedDescription)
        }
    }
}
