import Foundation
import os

final class ShuffleController: @unchecked Sendable {
    static let shared = ShuffleController()

    private let queue = Lifecycle.queue
    private let lock = OSAllocatedUnfairLock(initialState: [String: Stream]())
    private var timers: [String: any DispatchSourceTimer] = [:]

    private struct Stream {
        var active = false
        var pick: String?
        var frequency: ShuffleFrequencyID = .onWakeup
        var lastAdvance: Date?
        var pendingAdvance = false
        var advancedThisLaunch = false
    }

    private init() {}

    var isActive: Bool {
        lock.withLock { $0.values.contains(where: \.active) }
    }

    func isActive(_ choice: String) -> Bool {
        lock.withLock { $0[choice]?.active ?? false }
    }

    func resolveChoice(_ choice: String?) -> String? {
        guard let choice, isShuffleChoice(choice) else { return choice }
        return currentOrNewPick(for: choice)
    }

    func noteAcquire(choice: String?, frequencyID: String?) {
        guard let choice, isShuffleChoice(choice) else {
            queue.asyncAfter(deadline: .now() + 1.0) { [self] in syncActiveWithSurfaces() }
            return
        }
        let frequency = frequencyID.flatMap(ShuffleFrequencyID.init(rawValue:))
        let (becameActive, frequencyChanged, advanceForLogin) = withStream(choice) { stream in
            let wasActive = stream.active
            let oldFrequency = stream.frequency
            stream.active = true
            if let frequency {
                stream.frequency = frequency
            }
            let login = !wasActive && stream.frequency == .onLogin && !stream.advancedThisLaunch
            if login {
                stream.advancedThisLaunch = true
            }
            return (!wasActive, stream.frequency != oldFrequency, login)
        }
        if becameActive || frequencyChanged {
            extensionLog("[Shuffle] \(choice) active, frequency=\(withStream(choice, \.frequency).rawValue)")
            armTimerIfNeeded(for: choice)
        }
        if advanceForLogin {
            queue.async { [self] in advance(choice, reason: "login") }
        }
    }

    func noteFrequencyChange(_ frequencyID: String?, for choice: String?) {
        guard let frequency = frequencyID.flatMap(ShuffleFrequencyID.init(rawValue:)) else { return }
        let active = lock.withLock { streams in streams.filter(\.value.active).map(\.key) }
        let targets: [String] = if let choice, isShuffleChoice(choice) {
            [choice]
        } else if active.count == 1 {
            active
        } else {
            []
        }
        if targets.isEmpty {
            extensionLog("[Shuffle] frequency \(frequency.rawValue) for an unknown tile ignored — \(active.count) active")
        }
        for choice in targets {
            let changed = withStream(choice) { stream in
                let old = stream.frequency
                stream.frequency = frequency
                return old != frequency
            }
            if changed {
                extensionLog("[Shuffle] \(choice) frequency changed → \(frequency.rawValue)")
                armTimerIfNeeded(for: choice)
            }
        }
    }

    func syncActiveWithSurfaces() {
        let active = lock.withLock { streams in streams.filter(\.value.active).map(\.key) }
        let orphaned = active.filter { !SurfaceRegistry.shared.hasSurface(showing: $0) }
        let deactivated = lock.withLock { streams in
            orphaned.filter { choice in
                guard streams[choice]?.active == true else { return false }
                streams[choice]?.active = false
                return true
            }
        }
        guard !deactivated.isEmpty else { return }
        extensionLog("[Shuffle] no surfaces remain for \(deactivated.joined(separator: ", ")) — deactivated")
        queue.async { [self] in deactivated.forEach(stopTimer) }
    }

    func noteWake() {
        let due = lock.withLock { streams -> [(String, String)] in
            streams.compactMap { choice, stream in
                guard stream.active else { return nil }
                switch stream.frequency {
                case .onWakeup:
                    return (choice, "wake")
                case .onLogin:
                    return nil
                default:
                    if stream.pendingAdvance {
                        return (choice, "pending tick")
                    }
                    if let interval = stream.frequency.interval, let last = stream.lastAdvance,
                       Date().timeIntervalSince(last) > interval {
                        return (choice, "elapsed during sleep")
                    }
                    return nil
                }
            }
        }
        for (choice, reason) in due {
            queue.async { [self] in advance(choice, reason: reason) }
        }
    }

    func skip(_ choice: String?) -> Bool {
        let targets: [String] = if let choice, isShuffleChoice(choice) {
            isActive(choice) ? [choice] : []
        } else {
            lock.withLock { streams in streams.filter(\.value.active).map(\.key) }
        }
        for choice in targets {
            queue.async { [self] in advance(choice, reason: "skip") }
        }
        return !targets.isEmpty
    }

    private func withStream<T>(_ choice: String, _ body: (inout Stream) -> T) -> T {
        let defaults = UserDefaults.standard
        let savedPick = defaults.string(forKey: ShuffleKeys.pick(choice))
        let savedAdvance = defaults.object(forKey: ShuffleKeys.lastAdvance(choice)) as? Date
        return lock.withLockUnchecked { streams in
            var stream = streams[choice] ?? Stream(pick: savedPick, lastAdvance: savedAdvance)
            let result = body(&stream)
            streams[choice] = stream
            return result
        }
    }

    private func withStream<T>(_ choice: String, _ keyPath: KeyPath<Stream, T>) -> T {
        withStream(choice) { $0[keyPath: keyPath] }
    }

    private func currentOrNewPick(for choice: String) -> String? {
        let existing = withStream(choice, \.pick)
        let pool = VideoLibrary.shared.shufflePool(for: choice)
        if let existing, pool.contains(existing) {
            return existing
        }
        let fresh = pool.randomElement()
        guard fresh != existing else { return fresh }
        setPick(fresh, for: choice)
        return fresh
    }

    private func setPick(_ pick: String?, for choice: String) {
        let date = pick == nil ? nil : Date.now
        withStream(choice) { stream in
            stream.pick = pick
            stream.lastAdvance = date
        }
        let defaults = UserDefaults.standard
        defaults.set(pick, forKey: ShuffleKeys.pick(choice))
        defaults.set(date, forKey: ShuffleKeys.lastAdvance(choice))
    }

    private func armTimerIfNeeded(for choice: String) {
        queue.async { [self] in
            stopTimer(choice)
            guard let interval = withStream(choice, \.frequency).interval else { return }
            let source = DispatchSource.makeTimerSource(queue: queue)
            source.schedule(deadline: .now() + interval, repeating: interval)
            source.setEventHandler { [weak self] in self?.tick(choice) }
            timers[choice] = source
            source.resume()
        }
    }

    private func stopTimer(_ choice: String) {
        timers[choice]?.cancel()
        timers[choice] = nil
    }

    private func tick(_ choice: String) {
        guard isActive(choice) else { return }
        if PlaybackStore.snapshot.displaysAsleep {
            withStream(choice) { $0.pendingAdvance = true }
            traceLog("[Shuffle] \(choice) tick deferred — display asleep")
            return
        }
        advance(choice, reason: "timer")
    }

    private func advance(_ choice: String, reason: String) {
        withStream(choice) { $0.pendingAdvance = false }
        let pool = VideoLibrary.shared.shufflePool(for: choice)
        guard pool.count >= 2 else {
            traceLog("[Shuffle] \(choice) advance skipped — \(pool.count) video(s) to shuffle")
            return
        }
        let current = withStream(choice, \.pick)
        var next = pool.randomElement() ?? pool[0]
        if next == current {
            let index = pool.firstIndex(of: next) ?? 0
            next = pool[(index + 1) % pool.count]
        }
        guard let url = VideoLibrary.shared.videoURL(for: next) else {
            extensionLog("[Shuffle] \(choice) advance failed — no file for \(next)")
            return
        }
        setPick(next, for: choice)

        let selector = VideoSourceSelection(choice: next, fallback: url)
        let renderers = SurfaceRegistry.shared.renderers(showing: choice)
        for renderer in renderers {
            renderer.switchVideo(selector: selector)
        }
        PlaybackStore.post(.shufflePicked(next, choice: choice))
        extensionLog("[Shuffle] \(choice) advanced to \(next) on \(renderers.count) renderer(s) (\(reason))")
    }
}
