import AVFoundation
import EstelaDesignSystem
import EstelaDomain
import SwiftUI

struct ZoomedStage: View {
    let model: PlaybackViewModel

    var body: some View {
        GeometryReader { proxy in
            let viewport = AVMakeRect(
                aspectRatio: CGSize(width: model.recording.size.width, height: model.recording.size.height),
                insideRect: CGRect(origin: .zero, size: proxy.size).insetBy(dx: Spacing.md, dy: Spacing.md)
            )
            TimelineView(.animation) { _ in
                frame(in: viewport.size)
                    .frame(width: viewport.width, height: viewport.height, alignment: .topLeading)
                    .clipShape(RoundedRectangle(cornerRadius: Radius.lg))
                    .position(x: viewport.midX, y: viewport.midY)
            }
        }
        .background(Gradients.stage, in: RoundedRectangle(cornerRadius: Radius.lg))
        .overlay {
            if !model.isLoaded {
                Text(Copy.loading.key)
                    .foregroundStyle(Palette.textSecondary)
            }
        }
    }

    private func frame(in viewport: CGSize) -> some View {
        let recording = model.recording
        let time = model.currentTime
        let camera = CameraPath.camera(
            zooms: model.autoZoom ? recording.zooms : [],
            events: recording.events,
            at: time,
            size: recording.size
        )
        let layout = StageLayout(
            viewport: viewport,
            camera: camera,
            source: recording.size,
            cursorPoint: CursorPath.position(in: recording.events, at: time, size: recording.size)
        )
        return ZStack(alignment: .topLeading) {
            PlayerLayerView(player: model.player)
                .frame(width: layout.video.width, height: layout.video.height)
                .offset(x: layout.video.minX, y: layout.video.minY)
            if let cursor = layout.cursor {
                CursorArrow()
                    .scaleEffect(layout.cursorScale, anchor: .topLeading)
                    .offset(x: cursor.x, y: cursor.y)
            }
        }
    }
}

private struct PlayerLayerView: NSViewRepresentable {
    let player: AVPlayer

    func makeNSView(context: Context) -> PlayerLayerHost {
        PlayerLayerHost(player: player)
    }

    func updateNSView(_ view: PlayerLayerHost, context: Context) {}
}

private final class PlayerLayerHost: NSView {
    init(player: AVPlayer) {
        super.init(frame: .zero)
        let playerLayer = AVPlayerLayer(player: player)
        playerLayer.videoGravity = .resize
        layer = playerLayer
        wantsLayer = true
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        nil
    }
}
