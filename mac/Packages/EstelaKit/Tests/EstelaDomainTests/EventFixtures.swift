@testable import EstelaDomain

func move(_ milliseconds: Int64, _ x: Int, _ y: Int) -> PointerEvent {
    PointerEvent(time: Time(milliseconds: milliseconds), kind: .move(PixelPosition(x: x, y: y)))
}

func click(_ milliseconds: Int64) -> PointerEvent {
    PointerEvent(time: Time(milliseconds: milliseconds), kind: .down(.left))
}

func seconds(_ value: Double) -> Time {
    Time(seconds: value) ?? .zero
}
