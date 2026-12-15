public struct PixelSize: Hashable, Codable, Sendable {
    public let width: Int
    public let height: Int

    public init(width: Int, height: Int) {
        self.width = width
        self.height = height
    }

    public var center: SourcePoint {
        SourcePoint(x: Double(width) / 2, y: Double(height) / 2)
    }

    public var diagonal: Double {
        Double(width).hypotenuse(Double(height))
    }

    public func contains(_ position: PixelPosition) -> Bool {
        (0..<width).contains(position.x) && (0..<height).contains(position.y)
    }
}

public struct PixelPosition: Hashable, Sendable {
    public let x: Int
    public let y: Int

    public init(x: Int, y: Int) {
        self.x = x
        self.y = y
    }

    public func distance(to other: PixelPosition) -> Double {
        Double(x - other.x).hypotenuse(Double(y - other.y))
    }
}

public struct SourcePoint: Hashable, Sendable {
    public let x: Double
    public let y: Double

    public init(x: Double, y: Double) {
        self.x = x
        self.y = y
    }
}

extension Double {
    func hypotenuse(_ other: Double) -> Double {
        (self * self + other * other).squareRoot()
    }
}
