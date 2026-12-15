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
        let more = app.buttons["recorder.more"]
        report("more-is-hittable", more.isHittable, app)
        more.click()
        let opened = app.buttons["recorder.open"].waitForExistence(timeout: Self.timeout)
        report("more-center-click", opened, app)
        guard !opened else { return }
        more.coordinate(withNormalizedOffset: CGVector(dx: 0.2, dy: 0.5)).click()
        report("more-left-edge-click", app.buttons["recorder.open"].waitForExistence(timeout: Self.timeout), app)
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
    func test5DraggingTheGripMovesTheBar() {
        let app = launch()
        let panel = app.descendants(matching: .any).matching(identifier: "recorder.window").firstMatch
        let before = panel.frame
        let grip = app.descendants(matching: .any).matching(identifier: "recorder.move").firstMatch
        let start = grip.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        start.press(forDuration: 0.3, thenDragTo: start.withOffset(CGVector(dx: -80, dy: 60)))
        report("grip-drag-moves-panel", panel.frame.origin != before.origin, app)
    }

    @MainActor
    func test6DraggingTheBarBackgroundMovesTheBar() {
        let app = launch()
        let panel = app.descendants(matching: .any).matching(identifier: "recorder.window").firstMatch
        let before = panel.frame
        let record = app.buttons["recorder.record"]
        let gap = record.coordinate(withNormalizedOffset: CGVector(dx: -0.4, dy: 0.5))
        gap.press(forDuration: 0.3, thenDragTo: gap.withOffset(CGVector(dx: 80, dy: -40)))
        report("background-drag-moves-panel", panel.frame.origin != before.origin, app)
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
        let state = app.staticTexts["diag.state"]
        let detail = state.exists ? (state.value as? String ?? state.label) : "no-state"
        print("DIAG \(name): \(passed ? "PASS" : "FAIL") appState=\(app.state.rawValue) \(detail)")
        XCTAssertTrue(passed, "DIAG \(name)")
        let attachment = XCTAttachment(string: app.debugDescription)
        attachment.name = "DIAG-\(name)"
        attachment.lifetime = .keepAlways
        add(attachment)
    }
}
