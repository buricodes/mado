import Foundation

enum RampMath {
    static func easeInOut(_ t: Double) -> Double {
        t < 0.5
            ? 4.0 * t * t * t
            : 1.0 - pow(-2.0 * t + 2.0, 3) / 2.0
    }

    static func steps(distance: Double, fullDuration: TimeInterval, stepInterval: TimeInterval) -> Int {
        max(1, Int(fullDuration * distance / stepInterval))
    }

    static func rate(from start: Double, to target: Double, progress: Double) -> Double {
        start + (target - start) * easeInOut(min(max(progress, 0), 1))
    }
}
