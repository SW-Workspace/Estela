import SwiftUI

extension View {
    public func panelSurface() -> some View {
        background(Palette.surfaceRaised, in: RoundedRectangle(cornerRadius: Radius.xl))
            .overlay(RoundedRectangle(cornerRadius: Radius.xl).strokeBorder(Palette.border))
    }

    public func pillSurface() -> some View {
        background(Palette.surfaceRaised, in: Capsule())
            .overlay(Capsule().strokeBorder(Palette.border))
            .shadow(color: Palette.shadow.opacity(Shadow.opacity), radius: Shadow.radius, y: Shadow.offset)
    }
}

private enum Shadow {
    static let opacity = 0.4
    static let radius: CGFloat = 9
    static let offset: CGFloat = 6
}
