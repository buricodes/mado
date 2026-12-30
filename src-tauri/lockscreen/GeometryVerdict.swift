import CoreGraphics

nonisolated enum GeometryVerdict: Equatable {
    case matches
    case reframe(size: CGSize, scale: CGFloat)
    case differentPixels

    static func decide(
        laidOutSize: CGSize,
        laidOutScale: CGFloat,
        displaySize: CGSize,
        displayScale: CGFloat,
    ) -> GeometryVerdict {
        if laidOutSize == displaySize, laidOutScale == displayScale {
            return .matches
        }
        let laidOutPixels = CGSize(width: laidOutSize.width * laidOutScale, height: laidOutSize.height * laidOutScale)
        let displayPixels = CGSize(width: displaySize.width * displayScale, height: displaySize.height * displayScale)
        guard samePixels(laidOutPixels, displayPixels) else {
            return .differentPixels
        }
        return .reframe(size: displaySize, scale: displayScale)
    }

    private static func samePixels(_ a: CGSize, _ b: CGSize) -> Bool {
        abs(a.width - b.width) < 1 && abs(a.height - b.height) < 1
    }
}
