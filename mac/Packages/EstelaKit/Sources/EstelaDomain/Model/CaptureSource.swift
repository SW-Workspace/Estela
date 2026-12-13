public enum SourceKind: String, CaseIterable, Sendable {
    case display
    case window
}

public struct CaptureSource: Hashable, Sendable {
    public let id: UInt32
    public let name: String
    public let kind: SourceKind

    public init(id: UInt32, name: String, kind: SourceKind) {
        self.id = id
        self.name = name
        self.kind = kind
    }
}
