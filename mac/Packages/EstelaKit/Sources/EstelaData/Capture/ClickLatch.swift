import AppKit
import EstelaDomain
import os

final class ClickLatch: @unchecked Sendable {
    private static let middleButtonNumber = 2
    private static let mask: NSEvent.EventTypeMask = [.leftMouseDown, .rightMouseDown, .otherMouseDown]

    private let pressed = OSAllocatedUnfairLock(initialState: Set<MouseButton>())
    private var monitor: Any?

    @MainActor
    func start() {
        monitor = NSEvent.addGlobalMonitorForEvents(matching: Self.mask) { [weak self] event in
            guard let button = Self.button(for: event) else { return }
            self?.pressed.withLock { _ = $0.insert(button) }
        }
    }

    @MainActor
    func stop() {
        monitor.map(NSEvent.removeMonitor)
        monitor = nil
    }

    func take() -> Set<MouseButton> {
        pressed.withLock { buttons in
            defer { buttons.removeAll() }
            return buttons
        }
    }

    private static func button(for event: NSEvent) -> MouseButton? {
        switch event.type {
        case .leftMouseDown: .left
        case .rightMouseDown: .right
        case .otherMouseDown where event.buttonNumber == middleButtonNumber: .middle
        default: nil
        }
    }
}
