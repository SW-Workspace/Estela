import XCTest

final class ClickDiagnosticsUITests: XCTestCase {
    private static let timeout: TimeInterval = 5

    override func setUp() {
        continueAfterFailure = true
    }

    @MainActor
    func test1MicrophoneAsFirstClickOfTheSession() {
        let app = launch()
        app.buttons["recorder.microphone"].click()
        let picker = app.popUpButtons["recorder.microphonePicker"].waitForExistence(timeout: Self.timeout)
        report("mic-first-click-first-test", picker, app)
    }

    @MainActor
    func test2MoreAsFirstClickOfALaterLaunch() {
        let app = launch()
        app.buttons["recorder.more"].click()
        let opened = app.buttons["recorder.open"].waitForExistence(timeout: Self.timeout)
        report("more-first-click", opened, app)
        guard !opened else { return }
        app.buttons["recorder.more"].click()
        report("more-second-click", app.buttons["recorder.open"].waitForExistence(timeout: Self.timeout), app)
    }

    @MainActor
    func test3MoreAfterAnotherClick() {
        let app = launch()
        app.buttons["recorder.microphone"].click()
        let picker = app.popUpButtons["recorder.microphonePicker"].waitForExistence(timeout: Self.timeout)
        report("mic-before-more", picker, app)
        app.buttons["recorder.more"].click()
        report("more-after-mic", app.buttons["recorder.open"].waitForExistence(timeout: Self.timeout), app)
    }

    @MainActor
    func test4BackIconButtonAsFirstClick() {
        let app = launch()
        let panelOpen = app.buttons["recorder.source.display"].waitForExistence(timeout: Self.timeout)
        report("source-panel-open-at-launch", panelOpen, app)
        app.buttons["recorder.back"].firstMatch.click()
        let closed = app.buttons["recorder.source.display"].waitForNonExistence(timeout: Self.timeout)
        report("back-first-click-closes-panel", closed, app)
    }

    @MainActor
    private func launch() -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-AppleLanguages", "(en)", "-AppleLocale", "en", "-ApplePersistenceIgnoreState", "YES"]
        app.launch()
        XCTAssertTrue(app.buttons["recorder.record"].waitForExistence(timeout: Self.timeout))
        return app
    }

    @MainActor
    private func report(_ name: String, _ passed: Bool, _ app: XCUIApplication) {
        print("DIAG \(name): \(passed ? "PASS" : "FAIL") appState=\(app.state.rawValue)")
        XCTAssertTrue(passed, "DIAG \(name)")
        let attachment = XCTAttachment(string: app.debugDescription)
        attachment.name = "DIAG-\(name)"
        attachment.lifetime = .keepAlways
        add(attachment)
    }
}
