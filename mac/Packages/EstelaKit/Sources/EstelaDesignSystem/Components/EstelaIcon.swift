import AppKit
import SwiftUI

public enum EstelaIcon: String, CaseIterable, Sendable {
    case check
    case chevronDown = "chevron-down"
    case chevronLeft = "chevron-left"
    case chevronRight = "chevron-right"
    case close = "x"
    case film
    case folder
    case grip
    case keyboard
    case maximize
    case mic
    case micOff = "mic-off"
    case monitor
    case more
    case pause
    case play
    case restart
    case settings
    case shield
    case stop
    case window
    case zoom

    @MainActor private static let images: [EstelaIcon: NSImage] = Dictionary(
        uniqueKeysWithValues: allCases.compactMap { icon in icon.loadImage().map { (icon, $0) } }
    )

    @MainActor public var image: Image {
        Self.images[self].map { Image(nsImage: $0) } ?? Image(systemName: "questionmark.square.dashed")
    }

    private func loadImage() -> NSImage? {
        let url = Bundle.module.url(forResource: rawValue, withExtension: "svg", subdirectory: "Icons")
        let image = url.flatMap(NSImage.init(contentsOf:))
        image?.isTemplate = true
        return image
    }
}

public struct IconView: View {
    private let icon: EstelaIcon
    private let size: CGFloat

    public init(_ icon: EstelaIcon, size: CGFloat = 16) {
        self.icon = icon
        self.size = size
    }

    public var body: some View {
        icon.image
            .renderingMode(.template)
            .resizable()
            .scaledToFit()
            .frame(width: size, height: size)
            .accessibilityHidden(true)
    }
}
