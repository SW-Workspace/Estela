import CoreGraphics
import EstelaDomain

enum PointerReader {
    static func sample(in target: CaptureTarget, latched: Set<MouseButton>) -> PointerSample {
        let location = CGEvent(source: nil)?.location
        let held = MouseButton.allCases.filter { button in
            CGEventSource.buttonState(.combinedSessionState, button: button.eventButton)
        }
        return PointerSample(position: location.flatMap(target.pixelPosition), pressedButtons: latched.union(held))
    }
}

private extension MouseButton {
    var eventButton: CGMouseButton {
        switch self {
        case .left: .left
        case .right: .right
        case .middle: .center
        }
    }
}
