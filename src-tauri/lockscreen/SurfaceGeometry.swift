import AppKit
import CoreGraphics
import Foundation
import QuartzCore

nonisolated struct DisplayGeometry: Equatable {
    let size: CGSize
    let scale: CGFloat

    init?(displayID: UInt32) {
        let bounds = CGDisplayBounds(displayID)
        let pixelsWide = CGDisplayPixelsWide(displayID)
        guard bounds.width > 0, bounds.height > 0, pixelsWide > 0 else { return nil }
        size = bounds.size
        scale = CGFloat(pixelsWide) / bounds.width
    }
}

func layOutSurface(_ surface: HostedSurface, destSize: CGSize, scaleFactor: CGFloat) {
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    surface.rootLayer.frame = CGRect(origin: .zero, size: destSize)
    surface.rootLayer.contentsScale = scaleFactor
    CATransaction.commit()
    CATransaction.flush()
    surface.renderer?.resize(to: destSize, scale: scaleFactor)
}

@discardableResult
func reconcileSurfaceGeometry(for key: SurfaceKey, because reason: String) -> Bool {
    let registry = SurfaceRegistry.shared
    guard let surface = registry.surface(for: key), !surface.isPreview,
          let displayID = surface.displayID,
          let display = DisplayGeometry(displayID: displayID)
    else { return false }
    let laidOut = "\(surface.destSize) @\(surface.scaleFactor)x"
    let verdict = GeometryVerdict.decide(
        laidOutSize: surface.destSize, laidOutScale: surface.scaleFactor,
        displaySize: display.size, displayScale: display.scale,
    )
    switch verdict {
    case .matches:
        return false
    case .differentPixels:
        extensionLog("  [geometry] \(reason): \(key) laid out at \(laidOut), display \(displayID) is \(display.size) @\(display.scale)x — different pixel count, left for the agent to re-acquire")
        return false
    case let .reframe(size, scale):
        guard let resized = registry.updateGeometryIfChanged(destSize: size, scaleFactor: scale, for: key) else { return false }
        layOutSurface(resized, destSize: size, scaleFactor: scale)
        extensionLog("  [geometry] \(reason): \(key) laid out at \(laidOut), display \(displayID) is \(size) @\(scale)x — re-framed")
        return true
    }
}

enum DisplayReconfiguration {
    private static let settleDelay: TimeInterval = 1.0
    private nonisolated(unsafe) static var pendingPass: DispatchWorkItem?

    static func start() {
        let callback: CGDisplayReconfigurationCallBack = { displayID, flags, _ in
            if flags.contains(.beginConfigurationFlag) {
                return
            }
            DisplayReconfiguration.schedule(displayID: displayID, flags: flags)
        }
        let error = CGDisplayRegisterReconfigurationCallback(callback, nil)
        if error != .success {
            extensionLog("[Geometry] CGDisplayRegisterReconfigurationCallback failed: \(error.rawValue)")
        }
        NotificationCenter.default.addObserver(
            forName: NSApplication.didChangeScreenParametersNotification, object: nil, queue: .main,
        ) { _ in
            MainActor.assumeIsolated { refreshHDRHeadroom() }
        }
    }

    @MainActor
    static func refreshHDRHeadroom(for surface: HostedSurface) {
        guard !surface.isPreview, let renderer = surface.renderer else { return }
        renderer.setExternalHDRHeadroom(ExternalWallpaperToneMap.headroom(for: surface.displayID))
    }

    @MainActor
    static func refreshHDRHeadroom() {
        let registry = SurfaceRegistry.shared
        for key in registry.surfaceKeys {
            if let surface = registry.surface(for: key) {
                refreshHDRHeadroom(for: surface)
            }
        }
    }

    private static func schedule(displayID: CGDirectDisplayID, flags: CGDisplayChangeSummaryFlags) {
        traceLog("  [geometry] display \(displayID) reconfigured (flags 0x\(String(flags.rawValue, radix: 16)))")
        let pass = DispatchWorkItem {
            for key in SurfaceRegistry.shared.surfaceKeys {
                reconcileSurfaceGeometry(for: key, because: "display reconfigured")
            }
            DispatchQueue.main.async { refreshHDRHeadroom() }
        }
        Lifecycle.queue.async {
            pendingPass?.cancel()
            pendingPass = pass
            Lifecycle.queue.asyncAfter(deadline: .now() + settleDelay, execute: pass)
        }
    }
}
