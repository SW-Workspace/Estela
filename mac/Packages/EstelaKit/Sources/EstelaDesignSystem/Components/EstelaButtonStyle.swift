import SwiftUI

public struct EstelaButtonStyle: ButtonStyle {
    public enum Variant: Sendable {
        case chip
        case quiet
        case secondary
        case record
        case stop
        case resume
        case muted
        case option
        case selectedOption
    }

    private let variant: Variant

    public init(_ variant: Variant) {
        self.variant = variant
    }

    public func makeBody(configuration: Configuration) -> some View {
        StyledButton(configuration: configuration, appearance: .of(variant))
    }
}

extension ButtonStyle where Self == EstelaButtonStyle {
    public static func estela(_ variant: EstelaButtonStyle.Variant) -> EstelaButtonStyle {
        EstelaButtonStyle(variant)
    }
}

private struct StyledButton: View {
    private static let pressedOpacity = 0.8
    private static let disabledOpacity = 0.5
    private static let glowRadius: CGFloat = 7

    let configuration: ButtonStyleConfiguration
    let appearance: ButtonAppearance
    @Environment(\.isEnabled) private var isEnabled
    @State private var isHovered = false

    var body: some View {
        let shape = RoundedRectangle(cornerRadius: appearance.radius)
        configuration.label
            .foregroundStyle(isEnabled ? appearance.text : Palette.textSecondary)
            .background(fill, in: shape)
            .overlay(shape.strokeBorder(appearance.stroke))
            .shadow(color: isEnabled ? appearance.glow : .clear, radius: Self.glowRadius)
            .contentShape(shape)
            .opacity(configuration.isPressed ? Self.pressedOpacity : 1)
            .opacity(isEnabled || appearance.keepsFillWhenDisabled ? 1 : Self.disabledOpacity)
            .onHover { isHovered = $0 }
    }

    private var fill: Color {
        guard isEnabled else { return appearance.keepsFillWhenDisabled ? Palette.border : appearance.fill }
        return isHovered ? appearance.hoverFill : appearance.fill
    }
}

private struct ButtonAppearance {
    private static let glowOpacity = 0.35
    private static let warningTint = 0.13

    var fill = Palette.surface
    var hoverFill = Palette.border
    var text = Palette.textPrimary
    var stroke = Color.clear
    var glow = Color.clear
    var radius = Radius.xl
    var keepsFillWhenDisabled = false

    static func of(_ variant: EstelaButtonStyle.Variant) -> ButtonAppearance {
        var appearance = ButtonAppearance()
        switch variant {
        case .chip:
            break
        case .quiet:
            (appearance.fill, appearance.text) = (.clear, Palette.textSecondary)
        case .secondary:
            (appearance.stroke, appearance.radius) = (Palette.border, Radius.md)
        case .record:
            (appearance.fill, appearance.hoverFill) = (Palette.record, Palette.record)
            appearance.text = Palette.onAccent
            appearance.glow = Palette.record.opacity(glowOpacity)
            appearance.keepsFillWhenDisabled = true
        case .stop:
            (appearance.fill, appearance.hoverFill) = (Palette.textPrimary, Palette.textSecondary)
            appearance.text = Palette.background
        case .resume:
            (appearance.fill, appearance.hoverFill) = (Palette.accent, Palette.accent.opacity(glowOpacity * 2))
        case .muted:
            (appearance.fill, appearance.text) = (Palette.warning.opacity(warningTint), Palette.warning)
        case .option:
            (appearance.fill, appearance.radius) = (Palette.surfaceRaised, Radius.md)
        case .selectedOption:
            (appearance.fill, appearance.hoverFill) = (Palette.selected, Palette.selected)
            (appearance.stroke, appearance.radius) = (Palette.accent, Radius.md)
        }
        return appearance
    }
}
