# Recording and preview milestone

This milestone records a screen or window, saves one local `.estela` file and
plays it inside Estela with automatic zoom. The webcam, system sound, editor
and MP4 export are described in [EDITING.md](EDITING.md). The database library
is outside this milestone.
The original media remains unchanged when automatic zoom is toggled in preview.

## Run

Use the Rust version in `rust-toolchain.toml`. From `wl/`:

```sh
cargo run -p estela-app
cargo run -p estela-app -- /path/to/recording.estela
```

Estela searches for FFmpeg in this order: `ESTELA_FFMPEG`, beside the Estela
executable, in its `ffmpeg/` subdirectory, then on `PATH`. Bundle `ffmpeg.exe`
and its matching DLLs on Windows, or `ffmpeg` and its runtime libraries on Linux.
Paths beside Estela are resolved from its executable, not the working directory.
An explicit `ESTELA_FFMPEG` override is authoritative, including when invalid.
Use a dynamically linked **LGPL** build. The initial recording encoder uses
FFmpeg's native MPEG-4 encoder rather than a GPL encoder. FFmpeg is a runtime
requirement and is not downloaded by the application.

Linux also requires PipeWire development headers, libclang, a C compiler,
pkg-config, a working graphics driver and xdg-desktop-portal with the desktop's
ScreenCast and GlobalShortcuts backends. For example:

```sh
# Fedora.
sudo dnf install pipewire-devel clang clang-devel pkgconf-pkg-config gcc ffmpeg-free

# Ubuntu.
sudo apt install libpipewire-0.3-dev libclang-dev pkg-config build-essential \
    libxkbcommon-dev libwayland-dev mesa-vulkan-drivers ffmpeg
```

GlobalShortcuts also requires an installed desktop entry matching Estela's app
ID with an executable that the portal can find. For a local `cargo run` on
Linux, build and install the supplied entry with the development executable:

```sh
cargo build -p estela-app
install -Dm644 packaging/linux/app.estela.Estela.desktop \
    "$HOME/.local/share/applications/app.estela.Estela.desktop"
sed -i "s|^Exec=.*|Exec=$PWD/target/debug/estela-app %f|" \
    "$HOME/.local/share/applications/app.estela.Estela.desktop"
```

The packaged entry uses `Exec=estela-app %f`, which works when `estela-app` is
installed on the portal service's PATH, but not for an uninstalled development
build. The portal's host-app Registry rejects missing entries and entries with
an unavailable executable. Restart Estela after changing the entry; until
then, global shortcuts will be unavailable.

Windows requires the Windows SDK and the MSVC Rust toolchain for the normal
native build. Capture uses Windows Graphics Capture on Windows 10 2004 or newer.
The workspace can also be checked for the Windows GNU target from Linux.

Windows builds use the GUI subsystem, including development builds. Launch
`estela-app.exe` directly from Explorer without keeping CMD open. To build a
portable folder containing the required FFmpeg executable, run from `wl/`:

```powershell
./ci/package-windows.ps1 -FfmpegDirectory C:/Dependencies/ffmpeg/bin
```

The supplied directory must include a runnable dynamically linked LGPL build,
its DLLs and legal notices. The script validates the runtime and MPEG-4 encoder
and copies the whole directory to `target/windows-portable/ffmpeg/` alongside
`target/windows-portable/estela-app.exe`. Distribute the complete portable folder.
Verify its licenses and source information before distributing it.

## Flow

1. Choose Screen or Window and a source. Wayland offers a direct Choose window/display action that opens the system
   picker before recording. The prepared session is reused when Record starts;
   selecting a source does not create a recording file. The portal controls which
   sources are available.
2. Choose 30 or 60 fps and whether to use the three-second countdown.
3. Record, pause/resume, restart or stop. Escape cancels source preparation and
   the countdown. Restart discards the current take and starts selection again.
4. Stopping saves the recording in the user's Videos/Estela directory and opens
   preview. Open recording also reopens an existing `.estela` file.
5. Preview supports play/pause, seeking, frame stepping, full screen and an
   automatic zoom switch. There are no editing or export controls.

The interface supports English and Spanish using the existing locale precedence.
The recorder remembers its position, countdown preference and frame rate.
Inter is bundled with its OFL license.

## Recording location

Recordings use the system video directory with an `Estela` subfolder, created
when recording starts. Windows resolves the Videos known folder, including
relocated folders. Linux resolves `XDG_VIDEOS_DIR`, including localized paths
such as `~/Videos` or `~/Vídeos`. The interface language does not rename the
system folder. If no video directory is configured, Estela uses `~/Videos/Estela`,
then the temporary directory's `Estela` subfolder if no home directory is available.

This default is centralized in `recording_directory` in
`crates/estela-app/src/app/flow.rs` so it can change later. Recordings keep the
`.estela` extension.

## Desktop differences

| Capability | Windows | Linux X11 | Linux Wayland |
| --- | --- | --- | --- |
| Source selection | Monitor/window list | Monitor/window list | System ScreenCast picker |
| Capture | Windows Graphics Capture | X11 and Composite window pixmaps | Portal and PipeWire |
| Automatic zoom | Mouse clicks | Mouse button transitions | Cursor dwell when metadata is available |
| Cursor | Recorded separately | Recorded separately | Metadata when supported; embedded fallback |
| Exclude recorder from full-screen capture | Window display affinity | Hide recorder | Hide recorder |
| Global controls | Native hotkeys | X11 key grabs | GlobalShortcuts portal |

Default shortcuts are **Ctrl+Shift+8** to start/stop and **Ctrl+Shift+9** to
pause/resume. The Wayland compositor may ask for shortcut permission or choose a
different binding. Full-screen capture without window exclusion requires working
global controls before recording is enabled. Pausing restores the controls only
after the recording worker acknowledges the pause.

Wayland does not expose global clicks through ScreenCast. Cursor dwell is an
explicitly identified alternative, not a fabricated click log. If the compositor
only supplies an embedded cursor, automatic zoom is unavailable and the interface
explains that limitation. X11 window capture uses a Composite pixmap so overlapping
controls are not included in the selected window's image.

## Encoding backends

The recording engine uses the shared `RecordingEncoder` contract. The platform
adapter supplies the candidate order; the engine retains timing, pause/resume,
cursor events and project finalization.

Linux tries NVENC when an NVIDIA device is present, then VA-API for the discovered
DRM render nodes, followed by FFmpeg's LGPL MPEG-4 software encoder. Device
presence is only a candidate hint: each FFmpeg candidate must encode and decode frames
at the actual source dimensions and frame rate before it can be selected.
Windows first tries native Media Foundation H.264 with hardware transforms
enabled, then falls back to FFmpeg's software MPEG-4 encoder if native
initialization fails. Media Foundation may select a native software transform
when the machine does not provide a usable hardware transform.

Capability probes run during preparation, before the recorder reports readiness
and before the countdown. Each FFmpeg probe subprocess has a ten-second timeout. The native Windows probe
runs on a dedicated COM thread with a ten-second response deadline and verifies
that finalization produced nonempty fragmented media. A stalled native thread
cannot be forcibly terminated and may remain until the driver returns. Probes
use temporary files and do not create the recording destination. A failed
hardware probe falls through to the next candidate. The selected backend and
rejection reasons are written to standard error.

All current paths accept CPU RGBA frames and produce fragmented MP4 media.
Windows converts RGBA to padded NV12 using limited-range BT.709 color and uses
Media Foundation timestamps in 100-nanosecond units at the API boundary. They
validate frame size and timestamps against the configured frame rate. There is
no mid-recording encoder switch: a failure preserves the partial recording and
reports an error. GPU texture and DMA-BUF transport remain a later optimization.
Preview continues to use FFmpeg independently of the recording encoder choice.
Windows native recording itself can prepare without FFmpeg, but the complete
record-and-preview workflow still needs the bundled runtime.

See [platform encoding](PLATFORM-ENCODING.md) for the implementation boundaries.

## Microphone audio

The recorder can use the system default microphone or a listed capture device.
The microphone starts muted for new preferences. The selected device is saved
locally and resolved when the take starts.

Windows enumerates capture endpoints with MMDevice and captures with shared,
event-driven WASAPI. Packet timestamps use the Windows performance counter.
Linux enumerates PipeWire audio sources and captures from the selected node
through the PipeWire session. Packet timing uses the graph clock and latency.

Both backends feed 48 kHz mono PCM into the same recording clock as the video.
Pauses remove the corresponding interval from every track. On a clean stop,
FFmpeg encodes the microphone as AAC and adds it to the fragmented MP4 inside
the `.estela` file while copying the existing video stream. System sound and
the webcam follow the same path; see [EDITING.md](EDITING.md).

## Persistence and failures

A take is written as fragmented media to a unique `.partial.estela` file. A clean
stop finalizes metadata with checksums and two metadata indexes, syncs the file,
and renames it to `.estela`. Existing destinations are never intentionally
replaced. The reader checks metadata bounds and checksums and falls back to the
other index if one is damaged.

Capture/encoder failure retains the partial media and reports an error. Partial
files are not listed as completed recordings and cannot yet be repaired through
the interface. Closing during an active recording requests a clean stop first.
Changing source dimensions ends capture with an error rather than writing frames
with an incompatible layout. Playback errors are surfaced in the interface.

This is an initial implementation, not a published interoperability specification
or a completed implementation of the broader editor and library architecture.

## Validation

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
cargo xtask check-deps
cargo xtask check-sqlx
```

With FFmpeg installed, run the explicit media integration checks:

```sh
cargo test -p estela-engine --lib -- --ignored \
    --skip selected_microphone_stays_aligned_across_a_pause \
    --skip camera_and_system_audio_become_separate_tracks
cargo test -p estela-engine --test recording_roundtrip -- --ignored
```

Run the microphone integration check with the ID of a test input that plays a
continuous tone. Use a PipeWire node name on Linux or an MMDevice endpoint ID
on Windows.

```sh
ESTELA_TEST_MICROPHONE=estela_tone_microphone \
    cargo test -p estela-engine selected_microphone_stays_aligned_across_a_pause -- --ignored
```

The X11 overlap regression must run on an isolated server, never the real desktop:

```sh
Xvfb :97 -screen 0 1280x900x24 -nolisten tcp &
env -u WAYLAND_DISPLAY DISPLAY=:97 ESTELA_TEST_X11=1 \
    cargo test -p estela-platform-linux --test x11_capture -- --ignored
```

On both real desktops, verify display and window selection, canceled permission
requests, countdown cancellation, pause/resume, restart, stopping via shortcuts,
reopening a saved recording, seeking, automatic zoom, and source closure. On
Windows, confirm the floating controls are absent from a full-screen recording.
On Wayland, check the actual compositor's cursor metadata and shortcut support.

The dependency audit has scoped maintenance exceptions for RUSTSEC-2026-0192
(`ttf-parser`, through cosmic-text) and RUSTSEC-2026-0206 (`rustybuzz`, through
Iced's SVG renderer). Both are inherited from pinned Iced and have no safe upgrade
in the current dependency chain. Other advisories remain checked.

The platform adapter selects WGPU on Windows and Wayland for alpha-capable
presentation, and tiny-skia on X11 together with native bounding/input shapes.
Mesa's software Vulkan driver can be used on Wayland without a hardware GPU.
Tiny-skia/softbuffer is not used on Wayland because its XRGB buffers lose alpha.

## Recorder controls on Linux

The source selector, microphone status, Record button and options menu stay in
one persistent row. Panels below it provide screen and window selection,
microphone selection, frame rate and countdown settings, and shortcuts.

The recorder keeps one transparent surface throughout its lifetime. Panels are
centered below the bar without resizing or replacing its native window. Preview
uses a separate window while retaining the recorder and its clipboard connection.
Native Wayland input regions, X11 shapes and Windows regions pass pointer input
to underlying applications outside the visible controls. Dragging starts on
pointer press at the grip or unused bar background and follows the compositor's
window placement rules. Icons come directly from the root assets/icons directory.
Missing shortcut permissions are explained below the controls.

The Linux portal connection uses a persistent runtime, including after failed
shortcut registration. Host applications register their application identity when
the portal supports it.

An isolated visual regression check exercises the recorder's option panels,
verifies that Record remains visible, and exits through the options menu. The
Wayland check also drags the bar, checks focus through transparent regions,
stresses clipboard offers, and rejects native protocol errors:

```sh
cargo build -p estela-app
python3 ci/check-recorder-ui.py
python3 ci/check-recorder-ui.py --wayland
```

The check requires Xvfb, FFmpeg and xdotool; the Wayland variant also requires
Weston and wl-clipboard. It creates its own display, runtime and configuration directories, and
uses an unavailable test D-Bus address to exercise the permission failure state.
Screenshots and logs are written under `target/recorder-x11/` and
`target/recorder-wayland/`. It does not interact with the user's desktop.
