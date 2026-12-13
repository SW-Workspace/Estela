import CoreGraphics
import EstelaDomain

enum PointerReader {
    static func sample(in target: CaptureTarget) -> PointerSample {
        let location = CGEvent(source: nil)?.location
        let pressed = MouseButton.allCases.filter { button in
            CGEventSource.buttonState(.combinedSessionState, button: button.eventButton)
        }
        return PointerSample(position: location.flatMap(target.pixelPosition), pressedButtons: Set(pressed))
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
