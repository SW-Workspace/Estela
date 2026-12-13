import CoreGraphics
import EstelaDomain
import Foundation
import ScreenCaptureKit

struct CaptureTarget: @unchecked Sendable {
    private enum Locator {
        case display(CGDirectDisplayID)
        case window(CGWindowID)
    }

    let filter: SCContentFilter
    let size: PixelSize
    private let locator: Locator

    static func resolve(_ source: CaptureSource, in content: SCShareableContent) throws -> CaptureTarget {
        switch source.kind {
        case .display:
            guard let display = content.displays.first(where: { $0.displayID == source.id }) else {
                throw DomainError.sourceUnavailable
            }
            let ownApplications = content.applications.filter {
                $0.processID == ProcessInfo.processInfo.processIdentifier
            }
            let filter = SCContentFilter(display: display, excludingApplications: ownApplications, exceptingWindows: [])
            return CaptureTarget(filter: filter, locator: .display(display.displayID))
        case .window:
            guard let window = content.windows.first(where: { $0.windowID == source.id }) else {
                throw DomainError.sourceUnavailable
            }
            let filter = SCContentFilter(desktopIndependentWindow: window)
            return CaptureTarget(filter: filter, locator: .window(window.windowID))
        }
    }

    private init(filter: SCContentFilter, locator: Locator) {
        let info = SCShareableContent.info(for: filter)
        let scale = CGFloat(info.pointPixelScale)
        self.filter = filter
        self.locator = locator
        size = PixelSize(
            width: Self.evenPixels(info.contentRect.width * scale),
            height: Self.evenPixels(info.contentRect.height * scale)
        )
    }

    func pixelPosition(of location: CGPoint) -> PixelPosition? {
        guard let frame = currentFrame(), frame.width > 0, frame.height > 0 else { return nil }
        return PixelPosition(
            x: Int(((location.x - frame.minX) * CGFloat(size.width) / frame.width).rounded(.down)),
            y: Int(((location.y - frame.minY) * CGFloat(size.height) / frame.height).rounded(.down))
        )
    }

    private func currentFrame() -> CGRect? {
        switch locator {
        case .display(let id):
            return CGDisplayBounds(id)
        case .window(let id):
            let descriptions = CGWindowListCopyWindowInfo(.optionIncludingWindow, id) as? [[String: Any]]
            guard let bounds = descriptions?.first?[kCGWindowBounds as String] as? NSDictionary else { return nil }
            return CGRect(dictionaryRepresentation: bounds)
        }
    }

    private static func evenPixels(_ value: CGFloat) -> Int {
        max(2, Int(value.rounded()) & ~1)
    }
}
