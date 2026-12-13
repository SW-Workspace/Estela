import EstelaDesignSystem
import SwiftUI

struct CursorArrow: View {
    private static let size = CGSize(width: 20, height: 29)
    private static let outline: [CGPoint] = [
        CGPoint(x: 0, y: 0), CGPoint(x: 20, y: 16), CGPoint(x: 12, y: 17), CGPoint(x: 17, y: 26),
        CGPoint(x: 12, y: 29), CGPoint(x: 7, y: 20), CGPoint(x: 1, y: 26),
    ]
    private static let fill: [CGPoint] = [
        CGPoint(x: 2, y: 4), CGPoint(x: 15, y: 14.8), CGPoint(x: 9, y: 15.7), CGPoint(x: 14.5, y: 25.3),
        CGPoint(x: 12.8, y: 26.3), CGPoint(x: 7.4, y: 16.8), CGPoint(x: 2.8, y: 21.8),
    ]

    var body: some View {
        ZStack(alignment: .topLeading) {
            Self.polygon(Self.outline)
                .fill(Palette.cursorOutline)
            Self.polygon(Self.fill)
                .fill(Palette.cursorFill)
        }
        .frame(width: Self.size.width, height: Self.size.height, alignment: .topLeading)
        .allowsHitTesting(false)
    }

    private static func polygon(_ points: [CGPoint]) -> Path {
        Path { path in
            path.addLines(points)
            path.closeSubpath()
        }
    }
}
