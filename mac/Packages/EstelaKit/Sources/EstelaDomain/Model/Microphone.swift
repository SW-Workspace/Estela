public struct MicrophoneDevice: Hashable, Sendable {
    public let id: String
    public let name: String

    public init(id: String, name: String) {
        self.id = id
        self.name = name
    }
}

public enum MicrophoneInput: Hashable, Codable, Sendable {
    case muted
    case systemDefault
    case device(id: String)
}
