public struct PointerSample: Sendable {
    public let position: PixelPosition?
    public let pressedButtons: Set<MouseButton>

    public init(position: PixelPosition?, pressedButtons: Set<MouseButton>) {
        self.position = position
        self.pressedButtons = pressedButtons
    }
}

public struct PointerTrack: Sendable {
    private static let outsideSource = PixelPosition(x: -1, y: -1)

    public private(set) var events: [PointerEvent] = []
    private let size: PixelSize
    private var wasInside = false
    private var previousButtons: Set<MouseButton> = []

    public init(size: PixelSize) {
        self.size = size
    }

    public mutating func record(_ sample: PointerSample, at time: Time) {
        defer { previousButtons = sample.pressedButtons }
        guard let position = sample.position, size.contains(position) else {
            if wasInside {
                events.append(PointerEvent(time: time, kind: .move(sample.position ?? Self.outsideSource)))
            }
            wasInside = false
            return
        }
        let before = wasInside ? previousButtons : sample.pressedButtons
        events.append(PointerEvent(time: time, kind: .move(position)))
        for button in MouseButton.allCases where sample.pressedButtons.contains(button) != before.contains(button) {
            let kind: PointerEvent.Kind = sample.pressedButtons.contains(button) ? .down(button) : .up(button)
            events.append(PointerEvent(time: time, kind: kind))
        }
        wasInside = true
    }
}
