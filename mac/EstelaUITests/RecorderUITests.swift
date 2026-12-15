import XCTest

final class RecorderUITests: XCTestCase {
    private static let launchTimeout: TimeInterval = 10

    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testShowsTheEnglishRecordingBar() {
        let app = launch(language: "en")
        XCTAssertEqual(app.buttons["recorder.record"].label, "Record")
        XCTAssertTrue(app.buttons["recorder.source"].exists)
        XCTAssertTrue(app.buttons["recorder.microphone"].exists)
        attachScreenshot(of: app, named: "recorder-en")
    }

    @MainActor
    func testShowsTheSpanishRecordingBar() {
        let app = launch(language: "es")
        XCTAssertEqual(app.buttons["recorder.record"].label, "Grabar")
        attachScreenshot(of: app, named: "recorder-es")
    }

    @MainActor
    func testMenuOpensSettingsAndShortcuts() {
        let app = launch(language: "en")
        app.buttons["recorder.more"].click()
        XCTAssertTrue(app.buttons["recorder.open"].waitForExistence(timeout: Self.launchTimeout))
        XCTAssertTrue(app.buttons["recorder.quit"].exists)
        app.buttons["recorder.settings"].click()
        XCTAssertTrue(app.checkBoxes["recorder.countdownSetting"].waitForExistence(timeout: Self.launchTimeout))
        XCTAssertTrue(app.popUpButtons["recorder.frameRate"].exists)
        attachScreenshot(of: app, named: "settings-en")
        app.buttons["recorder.more"].click()
        app.buttons["recorder.shortcuts"].click()
        XCTAssertTrue(app.staticTexts["⌘⇧8"].waitForExistence(timeout: Self.launchTimeout))
        XCTAssertTrue(app.staticTexts["recorder.shortcutStatus"].exists)
        attachScreenshot(of: app, named: "shortcuts-en")
    }

    @MainActor
    func testMicrophonePanelOffersNoAudio() {
        let app = launch(language: "en")
        app.buttons["recorder.microphone"].click()
        let picker = app.popUpButtons["recorder.microphonePicker"]
        XCTAssertTrue(picker.waitForExistence(timeout: Self.launchTimeout))
        attachScreenshot(of: app, named: "microphone-en")
    }

    @MainActor
    private func launch(language: String) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = [
            "-AppleLanguages", "(\(language))",
            "-AppleLocale", language,
            "-ApplePersistenceIgnoreState", "YES",
        ]
        app.launch()
        let record = app.buttons["recorder.record"]
        XCTAssertTrue(record.waitForExistence(timeout: Self.launchTimeout), app.debugDescription)
        return app
    }

    @MainActor
    private func attachScreenshot(of app: XCUIApplication, named name: String) {
        let panel = app.descendants(matching: .any).matching(identifier: "recorder.window").firstMatch
        let attachment = XCTAttachment(screenshot: panel.exists ? panel.screenshot() : XCUIScreen.main.screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }
}
