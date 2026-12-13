import SwiftUI

public enum Gradients {
    public static let countdown = LinearGradient(
        colors: [Palette.countdownGlow, Palette.accent],
        startPoint: .topLeading,
        endPoint: .bottomTrailing
    )

    public static let stage = LinearGradient(
        colors: [Palette.stageTop, Palette.stageBottom],
        startPoint: .topLeading,
        endPoint: .bottomTrailing
    )

    public static let sourceTile = LinearGradient(
        colors: [Palette.accent, Palette.tileEnd],
        startPoint: .topLeading,
        endPoint: .bottomTrailing
    )
}
