import Foundation
import Observation
import os

@MainActor @Observable
final class SurfaceTargetCell {
    var target: SurfaceTarget

    init(_ target: SurfaceTarget) {
        self.target = target
    }
}

@MainActor @Observable
final class PlaybackStore {
    static let shared = PlaybackStore()

    private(set) var state: PlaybackState

    @ObservationIgnored private var cells: [SurfaceKey: SurfaceTargetCell] = [:]
    @ObservationIgnored private var publisher: Task<Void, Never>?

    private nonisolated static let mirror = OSAllocatedUnfairLock(initialState: PlaybackState())

    private enum Keys {
        static let lastVideoID = "selectedVideoID"
    }

    private static var stateURL: URL {
        FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("mado-state.json")
    }

    private init() {
        var seed = PlaybackState()
        seed.lastVideoID = UserDefaults.standard.string(forKey: Keys.lastVideoID)
        let initial = seed
        state = initial
        Self.mirror.withLock { $0 = initial }
    }

    nonisolated static func post(_ event: PlaybackEvent) {
        if Thread.isMainThread {
            MainActor.assumeIsolated { shared.send(event) }
        } else {
            DispatchQueue.main.async { MainActor.assumeIsolated { shared.send(event) } }
        }
    }

    func send(_ event: PlaybackEvent) {
        let next = PlaybackReducer.reduce(state, event)
        traceLog("[Store] \(event)")
        guard next != state else { return }
        let previousPicks = state.shufflePicks
        let hdrModeChanged = next.prefs.hdrMode != state.prefs.hdrMode
        state = next
        Self.mirror.withLock { $0 = next }
        if hdrModeChanged {
            DisplayReconfiguration.refreshHDRHeadroom()
        }
        republishTargets(previousPicks: previousPicks)
    }

    private func republishTargets(previousPicks: [String: String]) {
        let targets = PlaybackReducer.targets(state)
        for (key, target) in targets {
            if let cell = cells[key] {
                if cell.target.wantsDark != target.wantsDark || shuffleChanged(for: key, from: previousPicks) {
                    refreshBMPSnapshot(for: key)
                }
                if cell.target != target {
                    cell.target = target
                }
            } else {
                cells[key] = SurfaceTargetCell(target)
            }
        }
        for key in cells.keys where targets[key] == nil {
            cells[key] = nil
        }
    }

    private func shuffleChanged(for key: SurfaceKey, from previousPicks: [String: String]) -> Bool {
        guard let choice = state.surfaces[key]?.choice, isShuffleChoice(choice) else { return false }
        return state.shufflePicks[choice] != previousPicks[choice]
    }

    func follow(_ renderer: VideoRenderer, surface key: SurfaceKey) {
        guard let cell = cells[key] else {
            extensionLog("[Store] follow: no surface \(key) — renderer #\(renderer.debugID) held paused")
            renderer.apply(.paused)
            return
        }
        if let surface = SurfaceRegistry.shared.surface(for: key) {
            DisplayReconfiguration.refreshHDRHeadroom(for: surface)
        }
        renderer.apply(cell.target)
        renderer.setFollowTask(Task(name: "Follow \(key)") {
            for await target in Observations({ cell.target }) {
                renderer.apply(target)
            }
        })
    }

    nonisolated static var snapshot: PlaybackState {
        mirror.withLock { $0 }
    }

    nonisolated static var currentVideoID: String? {
        PlaybackReducer.published(snapshot).currentVideoID
    }

    func startPublishing() {
        guard publisher == nil else { return }
        publisher = Task(name: "Publish extension state") {
            var last: PublishedState?
            for await published in Observations({ PlaybackReducer.published(self.state) }) {
                guard published != last else { continue }
                last = published
                Self.write(published)
            }
        }
    }

    private struct StateFile: Encodable {
        struct Context: Encodable {
            let displayID: UInt32
            let videoID: String?
            let videoName: String?
        }

        let isActive: Bool
        let currentVideoID: String?
        let currentVideoName: String?
        let contexts: [Context]
    }

    private static func write(_ published: PublishedState) {
        let library = VideoLibrary.shared
        let file = StateFile(
            isActive: published.isActive,
            currentVideoID: published.currentVideoID,
            currentVideoName: published.currentVideoID.flatMap { library.entry(for: $0)?.name },
            contexts: published.displays.map {
                StateFile.Context(displayID: $0.displayID, videoID: $0.videoID, videoName: $0.videoID.flatMap { library.entry(for: $0)?.name })
            },
        )
        if let data = try? JSONEncoder().encode(file) {
            try? data.write(to: stateURL, options: .atomic)
        }
        UserDefaults.standard.set(published.currentVideoID, forKey: Keys.lastVideoID)
        CFNotificationCenterPostNotification(
            CFNotificationCenterGetDarwinNotifyCenter(),
            CFNotificationName("app.mado.live.wallpaper.stateChanged" as CFString),
            nil, nil, true,
        )
        extensionLog("[Store] published: active=\(published.isActive) video=\(file.currentVideoName ?? "nil")")
    }
}
