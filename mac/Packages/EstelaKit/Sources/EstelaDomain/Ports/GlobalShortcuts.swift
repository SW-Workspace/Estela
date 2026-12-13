@MainActor
public protocol GlobalShortcuts: AnyObject {
    func register(_ handler: @escaping @MainActor (Shortcut) -> Void) -> ShortcutStatus
}
