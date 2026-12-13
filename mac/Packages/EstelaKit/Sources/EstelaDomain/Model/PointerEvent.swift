public enum MouseButton: String, Codable, CaseIterable, Sendable {
    case left
    case right
    case middle
}

public struct PointerEvent: Hashable, Sendable {
    public enum Kind: Hashable, Sendable {
        case move(PixelPosition)
        case down(MouseButton)
        case up(MouseButton)
    }

    public let time: Time
    public let kind: Kind

    public init(time: Time, kind: Kind) {
        self.time = time
        self.kind = kind
    }

    var isMove: Bool {
        if case .move = kind { return true }
        return false
    }

    var isDown: Bool {
        if case .down = kind { return true }
        return false
    }
}

extension PointerEvent: Codable {
    private enum CodingKeys: String, CodingKey {
        case time = "t"
        case type
        case x
        case y
        case button
    }

    private enum EventType: String, Codable {
        case move
        case down
        case up
    }

    public init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        time = try container.decode(Time.self, forKey: .time)
        switch try container.decode(EventType.self, forKey: .type) {
        case .move:
            let x = try container.decode(Int.self, forKey: .x)
            let y = try container.decode(Int.self, forKey: .y)
            kind = .move(PixelPosition(x: x, y: y))
        case .down:
            kind = .down(try container.decode(MouseButton.self, forKey: .button))
        case .up:
            kind = .up(try container.decode(MouseButton.self, forKey: .button))
        }
    }

    public func encode(to encoder: any Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(time, forKey: .time)
        switch kind {
        case .move(let position):
            try container.encode(EventType.move, forKey: .type)
            try container.encode(position.x, forKey: .x)
            try container.encode(position.y, forKey: .y)
        case .down(let button):
            try container.encode(EventType.down, forKey: .type)
            try container.encode(button, forKey: .button)
        case .up(let button):
            try container.encode(EventType.up, forKey: .type)
            try container.encode(button, forKey: .button)
        }
    }
}
