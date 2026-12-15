import Carbon.HIToolbox
import EstelaDomain

@MainActor
public final class CarbonShortcuts: GlobalShortcuts {
    private static let signature: OSType = 0x4553_544C
    private struct Binding {
        let id: UInt32
        let keyCode: Int
        let shortcut: Shortcut
    }

    private static let bindings = [
        Binding(id: 1, keyCode: kVK_ANSI_8, shortcut: .recordOrStop),
        Binding(id: 2, keyCode: kVK_ANSI_9, shortcut: .pauseOrResume),
    ]

    private var handler: (@MainActor (Shortcut) -> Void)?
    private var hotKeys: [EventHotKeyRef] = []
    private var eventHandler: EventHandlerRef?

    public init() {}

    public func register(_ handler: @escaping @MainActor (Shortcut) -> Void) -> ShortcutStatus {
        unregisterHotKeys()
        self.handler = handler
        guard installEventHandler() else { return .unavailable }
        for binding in Self.bindings {
            var reference: EventHotKeyRef?
            let identifier = EventHotKeyID(signature: Self.signature, id: binding.id)
            let modifiers = UInt32(cmdKey | shiftKey)
            let status = RegisterEventHotKey(
                UInt32(binding.keyCode),
                modifiers,
                identifier,
                GetApplicationEventTarget(),
                0,
                &reference
            )
            guard status == noErr, let reference else {
                unregisterHotKeys()
                return .unavailable
            }
            hotKeys.append(reference)
        }
        return .ready
    }

    fileprivate func fire(_ identifier: UInt32) {
        guard let binding = Self.bindings.first(where: { $0.id == identifier }) else { return }
        handler?(binding.shortcut)
    }

    private func installEventHandler() -> Bool {
        guard eventHandler == nil else { return true }
        var eventType = EventTypeSpec(eventClass: OSType(kEventClassKeyboard), eventKind: UInt32(kEventHotKeyPressed))
        let status = InstallEventHandler(
            GetApplicationEventTarget(),
            hotKeyCallback,
            1,
            &eventType,
            Unmanaged.passUnretained(self).toOpaque(),
            &eventHandler
        )
        return status == noErr
    }

    private func unregisterHotKeys() {
        hotKeys.forEach { UnregisterEventHotKey($0) }
        hotKeys.removeAll()
    }
}

private let hotKeyCallback: EventHandlerUPP = { _, event, context in
    guard let event, let context else { return OSStatus(eventNotHandledErr) }
    var identifier = EventHotKeyID()
    let status = GetEventParameter(
        event,
        EventParamName(kEventParamDirectObject),
        EventParamType(typeEventHotKeyID),
        nil,
        MemoryLayout<EventHotKeyID>.size,
        nil,
        &identifier
    )
    guard status == noErr else { return status }
    let shortcuts = Unmanaged<CarbonShortcuts>.fromOpaque(context).takeUnretainedValue()
    MainActor.assumeIsolated { shortcuts.fire(identifier.id) }
    return noErr
}
