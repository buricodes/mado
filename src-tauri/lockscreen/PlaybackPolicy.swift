import Foundation

nonisolated enum PresentationMode: Equatable, Sendable, CustomStringConvertible {
    case `default`
    case locked
    case idle
    case other(String)

    init(caseName: String) {
        switch caseName {
        case "default": self = .default
        case "locked": self = .locked
        case "idle": self = .idle
        default: self = .other(caseName)
        }
    }

    var description: String {
        switch self {
        case .default: "default"
        case .locked: "locked"
        case .idle: "idle"
        case let .other(name): name
        }
    }
}

nonisolated enum ActivityState: Equatable, Sendable, CustomStringConvertible {
    case active
    case suspended
    case other(String)

    init(caseName: String) {
        if caseName == "active" {
            self = .active
        } else if caseName.contains("suspended") {
            self = .suspended
        } else {
            self = .other(caseName)
        }
    }

    var description: String {
        switch self {
        case .active: "active"
        case .suspended: "suspended"
        case let .other(name): name
        }
    }
}

nonisolated struct PowerState: Equatable, Sendable, CustomStringConvertible {
    var thermalState: ProcessInfo.ThermalState = .nominal
    var isOnBattery = false
    var batteryLevel: Int = 100
    var isGameModeActive = false
    var displayBrightness: Float = 1.0

    var description: String {
        "thermal \(thermalState.rawValue), battery \(isOnBattery ? "\(batteryLevel)%" : "off"), gameMode \(isGameModeActive), brightness \(displayBrightness)"
    }
}

nonisolated enum PlaybackPolicy: Int, Comparable, Sendable {
    case full = 0
    case reduced = 1
    case minimal = 2
    case paused = 3

    static func < (lhs: PlaybackPolicy, rhs: PlaybackPolicy) -> Bool {
        lhs.rawValue < rhs.rawValue
    }

    static let brightnessPauseThreshold: Float = 0.05

    static func compute(
        presentationMode: PresentationMode,
        activityState: ActivityState,
        userPaused: Bool,
        alwaysPauseDesktop: Bool,
        pauseForOcclusion: Bool,
        displayHasFullscreenApp: Bool = false,
        screenSaverIsOurs: Bool,
        power: PowerState = PowerState(),
    ) -> PlaybackPolicy {
        var worst: PlaybackPolicy = .full

        let fullScreenPresentation = presentationMode == .locked
            || (presentationMode == .idle && screenSaverIsOurs)

        if userPaused {
            worst = max(worst, .paused)
        }
        if power.thermalState == .critical {
            worst = max(worst, .paused)
        }
        if power.batteryLevel < 10 {
            worst = max(worst, .paused)
        }
        if activityState == .suspended {
            worst = max(worst, .paused)
        }
        if presentationMode == .idle, !screenSaverIsOurs {
            worst = max(worst, .paused)
        }
        if power.isGameModeActive {
            worst = max(worst, .paused)
        }
        if power.displayBrightness < Self.brightnessPauseThreshold {
            worst = max(worst, .paused)
        }
        if pauseForOcclusion, !fullScreenPresentation {
            worst = max(worst, .paused)
        }
        if displayHasFullscreenApp, !fullScreenPresentation {
            worst = max(worst, .paused)
        }
        if alwaysPauseDesktop, !fullScreenPresentation {
            worst = max(worst, .paused)
        }

        if power.thermalState == .serious {
            worst = max(worst, .minimal)
        }
        if power.isOnBattery, power.batteryLevel < 20 {
            worst = max(worst, .minimal)
        }

        if power.thermalState == .fair {
            worst = max(worst, .reduced)
        }
        if power.isOnBattery {
            worst = max(worst, .reduced)
        }

        return worst
    }
}
