import SwiftUI

public enum Palette {
    public static let accent = Color(hex: 0x7C5CFF)
    public static let background = Color(hex: 0x0E0F12)
    public static let border = Color(hex: 0x2A2E36)
    public static let countdownGlow = Color(hex: 0xFF6CC1)
    public static let cursorFill = Color(hex: 0xFFFFFF)
    public static let cursorOutline = Color(hex: 0x141418)
    public static let onAccent = Color(hex: 0xFFFFFF)
    public static let record = Color(hex: 0xFF453A)
    public static let selected = Color(hex: 0x362D4E)
    public static let shadow = Color(hex: 0x000000)
    public static let stageBottom = Color(hex: 0x14253D)
    public static let stageTop = Color(hex: 0x392764)
    public static let surface = Color(hex: 0x17191E)
    public static let surfaceRaised = Color(hex: 0x1F2228)
    public static let textPrimary = Color(hex: 0xF2F3F5)
    public static let textSecondary = Color(hex: 0xA1A6B0)
    public static let tileEnd = Color(hex: 0x4464A0)
    public static let warning = Color(hex: 0xFFD60A)
}

public enum Spacing {
    public static let gutter: CGFloat = 12
    public static let lg: CGFloat = 24
    public static let md: CGFloat = 16
    public static let sm: CGFloat = 8
    public static let xl: CGFloat = 32
    public static let xs: CGFloat = 4
}

public enum Radius {
    public static let lg: CGFloat = 12
    public static let md: CGFloat = 8
    public static let pill: CGFloat = 28
    public static let sm: CGFloat = 4
    public static let xl: CGFloat = 16
}

public enum FontSize {
    public static let body: CGFloat = 13
    public static let callout: CGFloat = 14
    public static let caption: CGFloat = 11
    public static let display: CGFloat = 28
    public static let headline: CGFloat = 16
    public static let hero: CGFloat = 96
    public static let small: CGFloat = 12
    public static let title: CGFloat = 20
}

public enum FontFamily {
    public static let primary = "Inter Variable"
}
