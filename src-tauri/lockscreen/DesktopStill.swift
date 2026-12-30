import AppKit
import ImageIO

enum DesktopStill {
    private static let name = "desktop-still"
    private static let inFront: CGFloat = 10

    static func cover(_ root: CALayer, on displayID: UInt32?, longestSide: CGFloat) {
        guard let displayID, !SystemEvents.isScreenLockedNow(),
              let picture = picture(on: displayID, longestSide: longestSide) else { return }
        let still = CALayer()
        still.name = name
        still.frame = root.bounds
        still.autoresizingMask = [.layerWidthSizable, .layerHeightSizable]
        still.contentsGravity = .resizeAspectFill
        still.masksToBounds = true
        still.zPosition = inFront
        still.contents = picture
        root.addSublayer(still)
        extensionLog("  [DesktopStill] covers display \(displayID) until the screen locks")
    }

    static func uncover(_ root: CALayer) {
        guard let stills = root.sublayers?.filter({ $0.name == name }), !stills.isEmpty else { return }
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        stills.forEach { $0.removeFromSuperlayer() }
        CATransaction.commit()
        CATransaction.flush()
    }

    static func uncoverAll() {
        Lifecycle.queue.async {
            let registry = SurfaceRegistry.shared
            registry.surfaceKeys.compactMap { registry.surface(for: $0)?.rootLayer }.forEach(uncover)
        }
    }

    private static func picture(on displayID: UInt32, longestSide: CGFloat) -> CGImage? {
        let file = madoFolder.appendingPathComponent("desktops/\(LiveScreens.name(of: displayID)).jpg")
        guard let source = CGImageSourceCreateWithURL(file as CFURL, nil) else { return nil }
        return CGImageSourceCreateThumbnailAtIndex(source, 0, [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceShouldCacheImmediately: true,
            kCGImageSourceThumbnailMaxPixelSize: longestSide,
        ] as CFDictionary)
    }
}
