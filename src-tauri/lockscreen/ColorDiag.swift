import Foundation
import QuartzCore

enum ColorDiag {
    static var enabled: Bool {
        let url = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Documents/COLOR_DIAG")
        return FileManager.default.fileExists(atPath: url.path)
    }

    nonisolated(unsafe) static var installed: Set<SurfaceKey> = []
}

func colorDiagInstall(rootLayer: CALayer, for key: SurfaceKey) {
    guard !ColorDiag.installed.contains(key) else { return }
    ColorDiag.installed.insert(key)

    let bounds = rootLayer.bounds

    CATransaction.begin()
    CATransaction.setDisableActions(true)

    rootLayer.contents = nil
    rootLayer.backgroundColor = CGColor(red: 0.0, green: 0.55, blue: 0.25, alpha: 1.0)

    rootLayer.sublayers?.forEach { $0.removeFromSuperlayer() }

    let fill = CALayer()
    fill.name = "colorDiag.fill"
    fill.anchorPoint = CGPoint(x: 0.0, y: 0.5)
    fill.position = CGPoint(x: 0.0, y: bounds.midY)
    fill.bounds = CGRect(x: 0, y: 0, width: bounds.width, height: bounds.height)
    fill.backgroundColor = CGColor(red: 0.9, green: 0.1, blue: 0.6, alpha: 1.0)
    rootLayer.addSublayer(fill)

    CATransaction.commit()

    let sweep = CABasicAnimation(keyPath: "bounds.size.width")
    sweep.fromValue = 0.0
    sweep.toValue = bounds.width
    sweep.duration = 2.5
    sweep.autoreverses = true
    sweep.repeatCount = .infinity
    sweep.timingFunction = CAMediaTimingFunction(name: .linear)
    sweep.isRemovedOnCompletion = false
    fill.add(sweep, forKey: "colorDiag.sweep")

    CATransaction.flush()
    extensionLog("  [colorDiag] installed sweep on display \(key.displayID) (\(Int(bounds.width))x\(Int(bounds.height)))")
}
