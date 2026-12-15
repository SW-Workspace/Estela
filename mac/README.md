# Estela for macOS

Native Swift app (SwiftUI + AppKit), independent of the Rust workspace in `../wl/`.
Rules for contributors and agents: [AGENTS.md](AGENTS.md).

It matches the Windows and Linux recording and preview milestone: a floating
recorder bar records a screen or a window, and stopping opens playback with
automatic zoom and a smoothed cursor.

## Requirements

- macOS 15 or later.
- Xcode 16 or later (Swift 6).
- SwiftLint 0.65.1 (the version CI pins).

## Using it

1. Run the `Estela` scheme. The recorder bar floats above other windows; drag it
   from the grip or its background.
2. The first time, choose **Allow screen recording** in the source panel, enable
   Estela in System Settings › Privacy & Security › Screen & System Audio
   Recording, and reopen Estela.
3. Pick a screen or window, optionally a microphone, and press **Record**.
   Esc cancels the countdown.
4. **⌘⇧8** starts or stops and **⌘⇧9** pauses or resumes from any app.
   Estela's own windows never appear in a recording.
5. Stopping saves the take in `~/Movies/Estela` and opens playback. Recordings
   open from the menu, from **File › Open Recording…** or from Finder.

Debug builds are signed ad hoc, so macOS may ask for the screen recording
permission again after a rebuild.

## Recording format

Each take is a `.estela` folder that Finder shows as a single file:

| Path | Contents |
| --- | --- |
| `project.json` | Title, size, frame rate, duration, audio presence and automatic zooms. |
| `media/screen.mp4` | HEVC video without the system cursor. |
| `media/mic.m4a` | AAC microphone audio, when a microphone was chosen. |
| `media/events.jsonl` | Pointer moves and clicks in source pixels and nanoseconds. |

A take is written to `Name.partial.estela` and renamed only after it finishes.

## Layout

| Path | Contents |
| --- | --- |
| `Estela/` | App target: composition root, windows, `Info.plist` and string catalogs (en, es). |
| `EstelaUITests/` | XCUITest interface tests. |
| `Packages/EstelaKit/` | Layers: `EstelaDomain`, `EstelaData`, `EstelaDesignSystem`, `EstelaPresentation`. |
| `Scripts/generate-tokens.swift` | Generates design tokens from `../assets/design-tokens.json`. |

## Commands

```sh
cd mac
swiftlint --strict
swift test --package-path Packages/EstelaKit
xcodebuild -project Estela.xcodeproj -scheme Estela -destination 'platform=macOS' build test
swift Scripts/generate-tokens.swift
```
