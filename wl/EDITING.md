# Camera, system audio, editor and export

This milestone adds a webcam track, system sound capture, a basic editor for
`.estela` recordings and export to a standalone MP4. It targets Windows and
Linux only.

## Recording extra tracks

The recording bar has three input controls next to the source selector:

| Control | Icon | Effect |
| --- | --- | --- |
| Microphone | `mic` / `mic-off` | Records the default or a chosen microphone. |
| Camera | `camera` / `camera-off` | Opens a panel to pick a webcam or turn it off. |
| System sound | `volume` / `volume-off` | Records what the computer plays. |

All three are saved in the local preferences and resolved when the take
starts through `recording::Command::StartWith(TakeOptions)`.

### Camera

The webcam is never drawn into the live screen capture. It is recorded as a
second video stream and only appears in the editor and in exports.

| System | Listing | Capture |
| --- | --- | --- |
| Windows | Media Foundation `MFEnumDeviceSources` friendly names | FFmpeg `dshow`, `video=<name>` |
| Linux | `/sys/class/video4linux` capture nodes (index 0) | FFmpeg `v4l2`, `/dev/videoN` |

FFmpeg scales and crops the webcam to 960×540 RGBA. The engine encodes the
newest webcam frame once for every screen frame, with the same timestamp, so
the two video streams always have the same frame count. When the webcam has
not delivered a new frame the previous one is repeated.

### System sound

| System | Backend |
| --- | --- |
| Windows | WASAPI loopback on the default render endpoint |
| Linux | PipeWire stream with `stream.capture.sink`, the default sink monitor |

System sound is captured as 48 kHz stereo PCM; the microphone stays mono.
Loopback delivers nothing while the output is silent, so missing packets are
written as silence and the track stays aligned with the video.

### File layout

On a clean stop FFmpeg combines the tracks into the fragmented MP4 inside the
`.estela` file, copying video and encoding each PCM track as its own AAC
stream:

| Stream | Content |
| --- | --- |
| `0:v:0` | Screen |
| `0:v:1` | Webcam, when recorded |
| `0:a:N` | Audio in the order listed by `Recording::audio` |

Metadata version 2 adds `camera`, `audio` and `edit`. Version 1 files still
open: their single audio stream, if any, is treated as the microphone.

## Editor

Opening or finishing a recording shows the editor window:

- **Background:** the original frame or one of twelve gradients, with padding.
- **Camera:** show or hide it, circle or rounded shape, and size. Drag the
  camera in the preview to place it anywhere on the canvas.
- **Zoom:** turn automatic zoom on or off.
- **Audio:** keep or mute the microphone and system sound independently.
- **Timeline:** edit the kept range and the zooms directly, as described below.

### Timeline

| Gesture | Effect |
| --- | --- |
| Click or drag on the ruler or the clip | Moves the playhead and the preview |
| Drag a clip edge | Trims the start or the end |
| Drag a zoom | Moves it between its neighbors |
| Drag a zoom edge | Changes when it starts or ends |
| Click a zoom, then `Delete` or the trash button | Removes it |
| `Ctrl+Z`, `Ctrl+Shift+Z` or `Ctrl+Y` | Undoes or redoes any editor change |

The preview also reacts to the pointer and the keyboard:

| Gesture | Effect |
| --- | --- |
| Hover the camera | Outlines it to show it can be edited |
| Drag the camera | Moves it |
| Mouse wheel over the camera | Resizes it |
| `Space` | Plays or pauses |
| `Left`, `Right` | Steps one frame, or ten with `Shift` |
| `Home`, `End` | Jumps to the start or the end of the kept range |

One slider or camera drag is a single undo step. After playback ends the last
frame stays loaded, so later changes are still drawn.

Edges snap to the playhead, the kept range and the zooms. The geometry, hit
testing, snapping and history live in `estela-timeline`; the widget in
`estela-app` only turns pointer events into `TimelineEdit` messages. Edited
zooms replace `Recording::zooms`, so the file format does not change.

The edit is `RecordingEdit` in `estela-model`. It is stored in the recording
metadata with `estela_format::writer::save`, which appends a new metadata box
and index without touching the media. Saving happens when leaving the editor
or before exporting, not on every change, so the file does not grow with each
slider movement.

## Rendering

`estela-render` composes background, content shadow, the zoomed screen, the
cursor and the webcam overlay with `wgpu`. The same code compiles on both
systems; `wgpu` picks the native API at run time:

| System | Graphics API | Software fallback adapter |
| --- | --- | --- |
| Windows | Vulkan when the driver offers it, otherwise Direct3D 12 | WARP |
| Linux | Vulkan, otherwise OpenGL | llvmpipe or lavapipe |

Without any usable adapter the engine falls back to the older CPU path, which
draws the zoomed screen and cursor but no background or webcam.

## Export

`export::Export` renders every kept frame at source size (rounded to even
dimensions), encodes it with the same platform encoder order used for
recording, and then adds the enabled audio, trimmed and mixed, as AAC in a
fast-start MP4:

| System | Video encoder order |
| --- | --- |
| Windows | Media Foundation H.264 |
| Linux | NVENC, VA-API, then FFmpeg software |

The FFmpeg software encoder used on Linux without hardware encoding writes
MPEG-4 Part 2, which some browsers do not play. Progress, remaining time and
cancellation are shown in the editor.

## Validation

With FFmpeg, a webcam and a running audio service:

```sh
cargo test -p estela-engine --lib camera_and_system_audio_become_separate_tracks -- --ignored
cargo test -p estela-render --test golden -- --ignored
```

The first test records a short take with the first webcam and system sound,
checks both extra streams, then exports a trimmed MP4 and checks its duration
and streams. The second renders a scene on the GPU and compares it with
expected colors.
