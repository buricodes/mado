import AVFoundation
import CoreMedia
import ObjectiveC
import os

private func setDisallowsVideoLayerDisplayCompositing(_ layer: CALayer, _ flag: Bool) {
    let sel = NSSelectorFromString("_setDisallowsVideoLayerDisplayCompositing:")
    guard layer.responds(to: sel),
          let imp = class_getMethodImplementation(type(of: layer), sel) else { return }
    typealias SetBoolFn = @convention(c) (AnyObject, Selector, ObjCBool) -> Void
    unsafeBitCast(imp, to: SetBoolFn.self)(layer, sel, ObjCBool(flag))
}

final class VideoRenderer: @unchecked Sendable {
    private static let idCounter = OSAllocatedUnfairLock(initialState: 0)
    let debugID: Int = VideoRenderer.idCounter.withLock { $0 += 1; return $0 }

    let seededStill: Bool
    var displayLayer: AVSampleBufferDisplayLayer
    let timebase: CMTimebase
    var renderer: AVSampleBufferVideoRenderer
    var spareLayer: AVSampleBufferDisplayLayer?
    var spareFlushInFlight = false
    let queue = DispatchQueue(label: "video-renderer", qos: .userInitiated)

    var asset: AVURLAsset
    var videoTrack: AVAssetTrack {
        didSet {
            if oldValue !== videoTrack {
                toneMapTrack = nil
                refreshExternalToneMap()
            }
        }
    }
    private let rootLayer: CALayer
    private var externalToneMap = ExternalWallpaperToneMap()
    private var externalToneMapMode = HDRMode.automatic
    private var externalHDRHeadroom: Float?
    private weak var toneMapTrack: AVAssetTrack?
    private var toneMapTrackIsHDR: Bool?
    var isRunning = true
    var hasStarted = false
    var isPaused = false
    var currentPolicy: PlaybackPolicy = .full
    var rampTimer: (any DispatchSourceTimer)?
    var rampDownPhase: RampPhase?
    var deepPauseTimer: (any DispatchSourceTimer)?
    var variantSelector: VideoSourceSelection?
    var activePair: PairRendition.Playback?
    var wantsDark = false
    var renderingSuspended = false
    var allowsSelectionPlayback = false
    var feedSuspended = false
    var pairReadersReleased = false
    var needsDeepPauseFrameRefresh = false
    var cutTask: Task<Void, Never>?
    var cutGeneration = 0
    var pendingCut: PreparedAppearanceCut?
    let appearanceTransition = AppearanceTransition()
    var movingAppearance: MovingAppearance?
    var frameMatchedTransitions = false
    var matchedDissolve: MatchedDissolve?
    var needsMatchedRecovery = false
    private var decoderObservers: [ObjectIdentifier: [any NSObjectProtocol]] = [:]
    var nextDecoderRetry = DispatchTime.now()

    struct MatchedDissolve {
        let stream: MatchedFrameStream
        let incoming: URL
        var startHostTime: Double?
        var initial: Double = 0
        var target: Double = 1
        var fraction: Double = 0
        var submitted = 0
        var waitingForBufferSince: TimeInterval?
        var finishing = false
    }
    typealias SnapshotDissolve = (fade: AppearanceTransition.Fade, outgoing: SnapshotVideoFile, incoming: SnapshotVideoFile, end: TimeInterval)
    var snapshotDissolves: [SnapshotDissolve] = []
    var currentFade: AppearanceTransition.Fade? {
        guard let last = snapshotDissolves.last, last.end == .infinity else { return nil }
        return last.fade
    }
    var dissolveGeneration = 0
    var useKeyframeCut = false
    var failedSource: FileIdentity?
    typealias VisibleSource = (
        start: CMTime, url: URL, identity: FileIdentity?, playback: PairRendition.Playback?, loopStart: CMTime,
        file: SnapshotVideoFile, fileLoopStart: CMTime,
    )
    var visibleSources: [VisibleSource] = []
    private var snapshotMatchedFrames: [SnapshotMatchedFrame] = []

    private let followTask = OSAllocatedUnfairLock<Task<Void, Never>?>(initialState: nil)

    var openedFile: FileIdentity?
    var currentReader: AVAssetReader?
    var currentOutput: AVAssetReaderTrackOutput?
    var nextReader: AVAssetReader?
    var nextOutput: AVAssetReaderTrackOutput?
    var nextFile: FileIdentity?

    var flushInFlight = false
    enum SourceChange { case selection, reload }
    var pendingRestart = false

    var feedLogBudget = 0
    var feedGeneration = 0
    var pairRefill: (any DispatchSourceTimer)?

    var ptsOffset: CMTime = .zero
    var lastEnqueuedEnd: CMTime = .zero

    private struct InitialMedia {
        let asset: AVURLAsset
        let track: AVAssetTrack
        let identity: FileIdentity?
        let stillBuffer: SendableBox<CMSampleBuffer>?
        let stillSize: (width: Int, height: Int)?
    }

    static func create(
        rootLayer: CALayer,
        videoURL: URL,
        stillImage: CGImage?,
        seedSource: FileIdentity?,
    ) async throws -> VideoRenderer {
        try await create(
            root: SendableBox(value: rootLayer),
            videoURL: videoURL,
            still: SendableBox(value: stillImage),
            seedSource: seedSource,
        )
    }

    @concurrent
    private static func create(
        root: SendableBox<CALayer>,
        videoURL: URL,
        still: SendableBox<CGImage?>,
        seedSource: FileIdentity?,
    ) async throws -> VideoRenderer {
        let asset = AVURLAsset(url: videoURL)
        let tracks = try await asset.loadTracks(withMediaType: .video)
        guard let track = tracks.first else {
            throw CocoaError(.fileReadCorruptFile, userInfo: [
                NSLocalizedDescriptionKey: "No video track found in \(videoURL.lastPathComponent)",
            ])
        }

        let image = seedSource != nil && seedSource == FileIdentity(of: videoURL) ? still.value : nil
        let stillBuffer = image.flatMap(makeStillSampleBuffer(from:))
        let media = InitialMedia(
            asset: asset,
            track: track,
            identity: FileIdentity(of: videoURL),
            stillBuffer: stillBuffer.map { SendableBox(value: $0) },
            stillSize: image.map { ($0.width, $0.height) },
        )
        return await VideoRenderer(root: root, media: media)
    }

    private static func makeVideoLayer(in root: CALayer) -> AVSampleBufferDisplayLayer {
        let layer = AVSampleBufferDisplayLayer()
        layer.videoGravity = .resizeAspectFill
        layer.frame = root.bounds
        layer.contentsScale = root.contentsScale
        layer.isOpaque = true
        setDisallowsVideoLayerDisplayCompositing(layer, true)
        return layer
    }

    @MainActor
    private init(root: SendableBox<CALayer>, media: sending InitialMedia) {
        let rootLayer = root.value
        self.rootLayer = rootLayer
        seededStill = media.stillBuffer != nil
        displayLayer = Self.makeVideoLayer(in: rootLayer)
        renderer = displayLayer.sampleBufferRenderer
        asset = media.asset
        videoTrack = media.track
        let identity = media.identity
        openedFile = identity
        visibleSources = [(.zero, asset.url, identity, nil, .zero, SnapshotVideoFile(url: asset.url, identity: identity), .zero)]

        var tb: CMTimebase?
        CMTimebaseCreateWithSourceClock(
            allocator: kCFAllocatorDefault,
            sourceClock: CMClockGetHostTimeClock(),
            timebaseOut: &tb,
        )
        self.timebase = tb!
        CMTimebaseSetTime(timebase, time: .zero)
        CMTimebaseSetRate(timebase, rate: 0.0)
        displayLayer.controlTimebase = timebase

        CATransaction.begin()
        CATransaction.setDisableActions(true)
        rootLayer.addSublayer(displayLayer)
        traceLog(
            "  [Renderer #\(debugID)] CREATED for \(asset.url.lastPathComponent), " +
                "displayLayer=\(ObjectIdentifier(displayLayer)), rootLayer sublayers=\(rootLayer.sublayers?.count ?? 0)",
        )
        if let size = media.stillSize, let stillBuffer = media.stillBuffer?.value {
            Self.setAttachment(kCMSampleAttachmentKey_DisplayImmediately, on: stillBuffer)
            renderer.enqueue(stillBuffer)
            traceLog("  [Renderer #\(debugID)] Seeded still into display layer (\(size.width)x\(size.height))")
        } else {
            traceLog("  [Renderer #\(debugID)] No still to seed (stillImage present: \(media.stillSize != nil))")
        }
        CATransaction.commit()
        CATransaction.flush()
    }

    private func observeDecoder(_ slot: AVSampleBufferVideoRenderer) {
        let id = ObjectIdentifier(slot)
        guard decoderObservers[id] == nil else { return }
        let notifications = [
            AVSampleBufferVideoRenderer.didFailToDecodeNotification,
            AVSampleBufferVideoRenderer.requiresFlushToResumeDecodingDidChangeNotification,
        ]
        decoderObservers[id] = notifications.map { name in
            NotificationCenter.default.addObserver(forName: name, object: slot, queue: nil) { [weak self] _ in
                self?.queue.async { [weak self] in
                    guard let self, ObjectIdentifier(renderer) == id,
                          renderer.status == .failed || renderer.requiresFlushToResumeDecoding else { return }
                    requestPairedDecoderRecovery()
                }
            }
        }
    }

    private func removeDecoderObservers() {
        for observers in decoderObservers.values {
            for observer in observers {
                NotificationCenter.default.removeObserver(observer)
            }
        }
        decoderObservers.removeAll()
    }

    deinit {
        removeDecoderObservers()
    }

    func start(handoff: StartHandoff? = nil, replacing predecessor: VideoRenderer? = nil) async {
        if let handoff {
            for _ in 0 ..< 2 {
                guard let prepared = await Self.prepareStartHandoff(handoff) else { break }
                let result = await withCheckedContinuation { reply in
                    queue.async { [self] in
                        reply.resume(returning: beginHandoff(prepared))
                    }
                }
                if result == .installed {
                    return
                }
                if result != .retryFrozen {
                    break
                }
            }
        }
        let outgoing = await predecessor?.selectionMotion()
        await withCheckedContinuation { (firstFrame: CheckedContinuation<Void, Never>) in
            queue.async { [self] in
                beginPlayback(outgoing: outgoing) { firstFrame.resume() }
            }
        }
    }

    private func selectionMotion() async -> (rate: Double, ramp: RampPhase?)? {
        await withCheckedContinuation { reply in
            queue.async { [self] in
                let rate = CMTimebaseGetRate(timebase)
                reply.resume(returning: isRunning && hasStarted && !renderingSuspended && rate > 0 ? (rate, rampDownPhase) : nil)
            }
        }
    }

    struct StartHandoff: Sendable {
        let predecessor: VideoRenderer
        let pair: PairRendition
        let wantsDark: Bool
        let isCurrent: @Sendable () -> Bool
    }

    private struct StartPhase: Sendable {
        let playback: PairRendition.Playback
        let url: URL
        let loopStart: CMTime
        let time: CMTime
        let rate: Double
        let ramp: RampPhase?
    }

    struct RampPhase: Sendable {
        let startRate: Double
        let totalSteps: Int
        let firstTick: DispatchTime
        var index = 0
    }

    private struct PreparedStartHandoff: Sendable {
        let source: StartHandoff
        let phase: StartPhase
        let frame: PreparedPausedAppearance

        var frameRange: CMTimeRange {
            CMTimeRange(start: frame.loopStart + frame.frame.presentationTimeStamp, duration: frame.frame.duration)
        }
    }

    private enum HandoffResult: Sendable { case installed, retryFrozen, unavailable }

    private func startPhase(for request: StartHandoff) async -> StartPhase? {
        await withCheckedContinuation { reply in
            queue.async { [self] in
                var time = CMTime.invalid
                var rate = 0.0
                guard isRunning, hasStarted, isPaused, currentPolicy == .paused, !renderingSuspended, !flushInFlight,
                      let pair = variantSelector?.pair, pair.pair.membershipID == request.pair.pair.membershipID,
                      CMTimebaseGetTimeAndRate(timebase, timeOut: &time, rateOut: &rate) == 0, time.isNumeric,
                      rate == 0 || (rate > 0 && rate <= 1 && !feedSuspended && rampDownPhase != nil),
                      let visible = visibleSources.last(where: { $0.start <= time }),
                      let playback = visible.playback, request.pair.retains(playback),
                      let identity = pair.originals.identity(for: visible.url), visible.identity == identity else {
                    reply.resume(returning: nil)
                    return
                }
                let url = visible.url == pair.originals.alternate ? playback.alternate : playback.original
                guard url != request.pair.url(dark: request.wantsDark, in: playback), request.isCurrent() else {
                    reply.resume(returning: nil)
                    return
                }
                reply.resume(returning: StartPhase(
                    playback: playback, url: url, loopStart: visible.loopStart, time: time, rate: rate, ramp: rampDownPhase,
                ))
            }
        }
    }

    private static func prepareStartHandoff(_ source: StartHandoff) async -> PreparedStartHandoff? {
        for _ in 0 ..< 2 {
            guard !Task.isCancelled, source.isCurrent(), let phase = await source.predecessor.startPhase(for: source),
                  let frame = await PreparedPausedAppearance.prepare(
                      playback: phase.playback, url: phase.url, at: phase.time, loopStart: phase.loopStart,
                  ) else { return nil }
            if let latest = await source.predecessor.startPhase(for: source),
               latest.playback == phase.playback, latest.url == phase.url,
               latest.time >= phase.time, latest.rate <= phase.rate {
                let handoff = PreparedStartHandoff(source: source, phase: latest, frame: frame)
                if latest.rate > 0 || handoff.frameRange.containsTime(latest.time) {
                    return handoff
                }
            }
            frame.reader.cancelReading()
        }
        return nil
    }

    private func beginHandoff(_ handoff: PreparedStartHandoff) -> HandoffResult {
        let phase = handoff.phase
        guard isRunning, !hasStarted, isPaused, currentPolicy == .paused, !renderingSuspended, handoff.source.isCurrent(),
              let pair = variantSelector?.pair, pair.pair.membershipID == handoff.source.pair.pair.membershipID,
              pair.retains(phase.playback), phase.url != pair.url(dark: wantsDark, in: phase.playback) else {
            handoff.frame.reader.cancelReading()
            return .unavailable
        }
        let hostTime = CMClockGetTime(CMClockGetHostTimeClock())
        var time = CMTime.invalid
        var rate = 0.0
        guard CMTimebaseGetTimeAndRate(handoff.source.predecessor.timebase, timeOut: &time, rateOut: &rate) == 0,
              time.isNumeric, time >= phase.time, rate >= 0, rate <= phase.rate,
              rate == 0 || allowsSelectionPlayback else {
            handoff.frame.reader.cancelReading()
            return .unavailable
        }
        if rate == 0, !handoff.frameRange.containsTime(time) {
            handoff.frame.reader.cancelReading()
            return .retryFrozen
        }
        guard CMTimebaseSetRateAndAnchorTime(timebase, rate: rate, anchorTime: time, immediateSourceTime: hostTime) == noErr else {
            handoff.frame.reader.cancelReading()
            return .unavailable
        }
        cancelRamp()
        hasStarted = true
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        installAppearanceFrame(handoff.frame, playback: phase.playback, at: time, handoffRate: rate)
        CATransaction.commit()
        CATransaction.flush()
        traceLog("  [start #\(debugID)] inherited pair frame at \(time.seconds), rate=\(rate)")
        if rate > 0, let rampPhase = phase.ramp {
            feedSuspended = false
            rampDown(continuing: rampPhase)
        } else {
            suspendPairFeed()
            scheduleDeepPause()
        }
        prepareNextReader()
        prepareAppearanceCut()
        feedFromCurrentReader()
        return .installed
    }

    private func beginPlayback(outgoing: (rate: Double, ramp: RampPhase?)?, firstFrameShown: () -> Void) {
        traceLog("  [start #\(debugID)] asset=\(asset.url.lastPathComponent) paused=\(isPaused)")
        guard isRunning else {
            traceLog("  [start #\(debugID)] aborted — already stopped")
            firstFrameShown()
            return
        }
        loadInitialSource()
        guard let (reader, output) = startSelectedReader() else {
            firstFrameShown()
            return
        }
        hasStarted = true

        let paired = variantSelector?.pair != nil
        let selectionMotion = allowsSelectionPlayback ? outgoing : nil
        let holdsFrame = renderingSuspended || (isPaused && selectionMotion == nil)
        cancelRamp()
        CMTimebaseSetRate(timebase, rate: 0)
        CMTimebaseSetTime(timebase, time: .zero)

        currentReader = reader
        currentOutput = output
        ptsOffset = .zero
        lastEnqueuedEnd = .zero
        recordSnapshotSource(at: .zero)
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        if holdsFrame {
            enqueueRestartFrame(firstPresentableFrame(from: output), holding: true)
        } else if let first = paired ? firstPresentableFrame(from: output) : output.copyNextSampleBuffer() {
            renderer.enqueue(first)
            if paired, first.numSamples == 1, first.duration.isNumeric {
                lastEnqueuedEnd = first.presentationTimeStamp + first.duration
            }
        }
        CATransaction.commit()
        CATransaction.flush()

        if holdsFrame {
            holdStartedFrame()
        } else if isPaused, let selectionMotion {
            CMTimebaseSetRate(timebase, rate: selectionMotion.rate)
            rampDown(continuing: selectionMotion.ramp)
        } else {
            CMTimebaseSetRate(timebase, rate: 1)
        }
        firstFrameShown()

        prepareNextReader()
        prepareAppearanceCut()
        feedFromCurrentReader()
    }

    private func loadInitialSource() {
        guard let pair = variantSelector?.pair else { return }
        let playback = pair.playback(for: currentPolicy)
        if !loadSource(pair.url(dark: wantsDark, in: playback), pair: playback) {
            _ = loadSource(pair.url(dark: wantsDark), pair: pair.originals)
        }
    }

    func resize(to destSize: CGSize, scale: CGFloat) {
        queue.async { [self] in
            guard isRunning else { return }
            CATransaction.begin()
            CATransaction.setDisableActions(true)
            for layer in [displayLayer, spareLayer].compactMap(\.self) {
                layer.frame = CGRect(origin: .zero, size: destSize)
                layer.contentsScale = scale
            }
            CATransaction.commit()
            CATransaction.flush()
            traceLog("  [resize #\(debugID)] → \(destSize) @\(scale)x")
        }
    }

    func snapshotSelection(requestedAt hostTime: CMTime) async -> WallpaperSnapshotSelection? {
        await withCheckedContinuation { reply in
            queue.async { [self] in
                reply.resume(returning: snapshotSelectionOnQueue(requestedAt: hostTime))
            }
        }
    }

    private func dissolveFile(at requested: TimeInterval, for file: SnapshotVideoFile?) -> SnapshotVideoFile? {
        guard let segment = snapshotDissolves.last(where: { $0.fade.start <= requested && requested < $0.end }),
              file == segment.outgoing || file == segment.incoming else { return nil }
        return segment.fade.opacity(at: requested) >= 0.5 ? segment.incoming : segment.outgoing
    }

    private func snapshotSelectionOnQueue(requestedAt hostTime: CMTime) -> WallpaperSnapshotSelection? {
        guard isRunning else { return nil }
        let clock = CMClockGetHostTimeClock()
        var time = CMTime.invalid
        var rate = 0.0
        guard CMTimebaseGetTimeAndRate(timebase, timeOut: &time, rateOut: &rate) == noErr, time.isNumeric else { return nil }
        var anchor = CMTime.invalid
        if rate > 0, CMSyncGetRelativeRateAndAnchorTime(
               timebase,
               relativeTo: clock,
               relativeRateOut: nil,
               anchorTimeOut: nil,
               relativeToAnchorTimeOut: &anchor,
           ) == noErr,
           anchor.isNumeric, hostTime >= anchor {
            let requestTime = CMSyncConvertTime(hostTime, from: clock, to: timebase)
            if requestTime.isNumeric {
                time = CMTimeMinimum(time, requestTime)
            }
        }

        let visible = visibleSources.last { $0.start <= time }
        var file = visible?.file
        var local = CMTime.zero
        if let visible {
            let end = lastEnqueuedEnd
            let phase = end > visible.fileLoopStart && time >= end ? end - CMTime(value: 1, timescale: 1_000_000_000) : time
            local = CMTimeMaximum(.zero, phase - visible.fileLoopStart)
        }

        var display: AVSampleBufferVideoRenderer? = renderer
        if let predominant = dissolveFile(at: hostTime.seconds, for: file) {
            file = predominant
            if predominant.url != asset.url {
                display = movingAppearance?.file == predominant ? spareLayer?.sampleBufferRenderer : nil
            }
        }

        let frame: WallpaperSnapshotSelection.Frame
        if rate == 0, let pixels = display?.displayedPixelBuffer() {
            frame = .displayed(SendableBox(value: pixels))
        } else if !flushInFlight, let visible,
                  let matched = snapshotMatchedFrames.last(where: { $0.start >= visible.start && $0.covers(time) }) {
            frame = .matched(matched)
            let fallback = matched.fraction < 0.5 ? matched.from : matched.to
            file = SnapshotVideoFile(url: fallback, identity: matched.playback.identity(for: fallback))
            local = matched.localPTS
        } else if !flushInFlight, file != nil {
            frame = .file
        } else {
            return nil
        }
        traceLog(
            "[Snapshot host=\(hostTime.seconds)] renderer=#\(debugID) route=\(snapshotRoute(frame, display: display)) clock=\(time.seconds) rate=\(rate) " +
                "loop=\(visible?.fileLoopStart.seconds ?? 0) frontier=\(lastEnqueuedEnd.seconds) " +
                "file=\(file?.url.lastPathComponent ?? "nil") local=\(local.seconds)",
        )
        return WallpaperSnapshotSelection(
            frame: frame, file: flushInFlight ? nil : file, localTime: local,
            exactFileTime: visible?.playback != nil, hdrMode: externalToneMapMode,
        )
    }

    private func snapshotRoute(_ frame: WallpaperSnapshotSelection.Frame, display: AVSampleBufferVideoRenderer?) -> String {
        switch frame {
        case .displayed: "displayed"
        case let .matched(match): "matched pts=\(match.start.seconds) fraction=\(match.fraction) from=\(match.from.lastPathComponent) to=\(match.to.lastPathComponent)"
        case .file: display === renderer ? "timeline" : "dissolve-dominant"
        }
    }

    func recordMatchedSnapshotFrame(_ frame: SnapshotMatchedFrame) {
        if snapshotMatchedFrames.count == 16 {
            snapshotMatchedFrames.removeFirst()
        }
        snapshotMatchedFrames.append(frame)
    }

    func recordSnapshotSource(at time: CMTime, loopStart: CMTime? = nil) {
        snapshotMatchedFrames.removeAll { $0.end > time }
        if time == .zero {
            visibleSources.removeAll()
        } else {
            visibleSources.removeAll { $0.start >= time }
            let now = CMTimebaseGetTime(timebase)
            if let index = visibleSources.lastIndex(where: { $0.start <= now }), index > 1 {
                visibleSources.removeFirst(index - 1)
            }
        }

        let source: (url: URL, identity: FileIdentity?) = if let activePair, let originals = variantSelector?.pair?.originals {
            asset.url == activePair.alternate
                ? (originals.alternate, originals.validation.alternate)
                : (originals.original, originals.validation.original)
        } else if let selector = variantSelector, asset.url != selector.fallback {
            (selector.fallback, selector.fallbackIdentity)
        } else {
            (asset.url, openedFile)
        }
        let file = SnapshotVideoFile(url: asset.url, identity: openedFile)
        if let last = visibleSources.last, last.url == source.url, last.identity == source.identity, last.playback == activePair,
           last.file == file, last.fileLoopStart == ptsOffset {
            return
        }
        visibleSources.append((time, source.url, source.identity, activePair, loopStart ?? ptsOffset, file, ptsOffset))
    }

    func setVariantSelector(_ selector: VideoSourceSelection) async {
        await withCheckedContinuation { (ready: CheckedContinuation<Void, Never>) in
            queue.async { [self] in
                defer { ready.resume() }
                guard isRunning else { return }
                variantSelector = selector
                guard selector.pair != nil else { return }
                observeDecoder(renderer)
                guard spareLayer == nil, let root = displayLayer.superlayer else { return }
                let spare = Self.makeVideoLayer(in: root)
                spare.controlTimebase = timebase
                spare.opacity = 0
                spare.preferredDynamicRange = displayLayer.preferredDynamicRange
                CATransaction.begin()
                CATransaction.setDisableActions(true)
                root.insertSublayer(spare, below: displayLayer)
                CATransaction.commit()
                CATransaction.flush()
                spareLayer = spare
                observeDecoder(spare.sampleBufferRenderer)
            }
        }
    }

    func switchVideo(to url: URL? = nil, selector: VideoSourceSelection) {
        changeSource(to: url, selector: selector, reason: .selection)
    }

    func reload(to url: URL, selector: VideoSourceSelection) {
        changeSource(to: url, selector: selector, reason: .reload)
    }

    private func changeSource(to requestedURL: URL?, selector: VideoSourceSelection, reason: SourceChange) {
        queue.async { [self] in
            guard isRunning else { return }
            let previous = variantSelector
            variantSelector = selector
            let sameChoice = previous?.choice == selector.choice && previous?.fallback == selector.fallback
            let currentFileMatches = openedFile != nil && openedFile == FileIdentity(of: asset.url)

            if reason == .reload, sameChoice, currentFileMatches, reloadRetainedPair(previous: previous?.pair) {
                return
            }

            cancelAppearanceCut()
            failedSource = nil
            discardNextReader()
            if let pair = selector.pair {
                observeDecoder(renderer)
                let member = reason == .selection ? requestedURL : nil
                if openPair(pair, selecting: member) {
                    return
                }
                variantSelector = previous
                if previous?.pair == nil {
                    removeDecoderObservers()
                }
                prepareNextReader()
                prepareAppearanceCut()
                return
            }

            let url = requestedURL ?? selector.fallback
            if !needsMatchedRecovery, reason == .reload, sameChoice, previous?.pair == nil, currentFileMatches,
               previous?.fallbackIdentity == selector.fallbackIdentity,
               let choice = selector.choice, selector.library.hasPlayableVariant(asset.url, for: choice) {
                prepareNextReader()
                return
            }
            if asset.url == url, currentFileMatches, !flushInFlight, previous?.pair == nil {
                activePair = nil
                if isPaused {
                    scheduleDeepPause()
                }
                if !renderingSuspended, !isPaused {
                    resumeFeed()
                }
                if needsMatchedRecovery {
                    prepareAppearanceCut()
                    return
                }
                prepareNextReader()
                return
            }
            if open(url, pair: nil) {
                if previous?.pair != nil {
                    discardSpareLayer()
                    removeDecoderObservers()
                }
            } else if previous?.pair != nil {
                variantSelector = previous
                prepareNextReader()
                prepareAppearanceCut()
            }
        }
    }

    private func reloadRetainedPair(previous: PairRendition?) -> Bool {
        guard let pair = variantSelector?.pair, let activePair, pair.retains(activePair),
              currentReader != nil || pairReadersReleased || flushInFlight else { return false }
        let rolesChanged = previous?.pair.swapped != pair.pair.swapped
        if rolesChanged {
            cancelAppearanceCut()
        }
        if rolesChanged || previous?.originals != pair.originals || previous?.pair.optimization != pair.pair.optimization {
            failedSource = nil
        }
        prepareNextReader()
        prepareAppearanceCut()
        return true
    }

    private func openPair(_ pair: PairRendition, selecting member: URL?) -> Bool {
        let playback = pair.playback(for: currentPolicy)
        let dark = member.map { $0 == pair.url(dark: true) } ?? wantsDark
        guard open(pair.url(dark: dark, in: playback), pair: playback)
            || (playback != pair.originals && open(pair.url(dark: dark), pair: pair.originals))
        else { return false }
        wantsDark = dark
        return true
    }

    func open(_ url: URL, pair: PairRendition.Playback?) -> Bool {
        guard loadSource(url, pair: pair) else { return false }
        pairReadersReleased = false
        feedSuspended = false
        if hasStarted {
            restartWithCurrentAsset()
        }
        return true
    }

    func startSelectedReader() -> (AVAssetReader, AVAssetReaderTrackOutput)? {
        func startReader() -> (AVAssetReader, AVAssetReaderTrackOutput)? {
            guard openedFile == FileIdentity(of: asset.url), activePair?.filesMatch != false,
                  let reader = try? AVAssetReader(asset: asset) else { return nil }
            let output = AVAssetReaderTrackOutput(track: videoTrack, outputSettings: nil)
            output.alwaysCopiesSampleData = false
            guard reader.canAdd(output) else { return nil }
            reader.add(output)
            guard reader.startReading() else { return nil }
            return (reader, output)
        }
        if let result = startReader() {
            return result
        }
        guard let selector = variantSelector else { return nil }
        let original: URL
        if let pair = selector.pair {
            let dark = activePair.map { asset.url == pair.url(dark: true, in: $0) } ?? wantsDark
            original = pair.url(dark: dark)
        } else {
            original = selector.fallback
        }
        guard original != asset.url, loadSource(original, pair: selector.pair?.originals) else { return nil }
        return startReader()
    }

    func loadSource(_ url: URL, pair: PairRendition.Playback?, matching expected: FileIdentity? = nil) -> Bool {
        guard let identity = FileIdentity(of: url),
              expected.map({ $0 == identity }) ?? true,
              pair.map({ $0.identity(for: url) == identity && $0.filesMatch }) ?? true else { return false }
        if url != asset.url || identity != openedFile {
            let newAsset = AVURLAsset(url: url)
            guard let track = Self.loadFirstVideoTrackBlocking(newAsset), FileIdentity(of: url) == identity,
                  pair?.filesMatch != false else { return false }
            asset = newAsset
            videoTrack = track
            openedFile = identity
        }
        activePair = pair
        return true
    }

    static func setAttachment(_ key: CFString, on sample: CMSampleBuffer) {
        guard let attachments = CMSampleBufferGetSampleAttachmentsArray(sample, createIfNecessary: true) else { return }
        let count = CFArrayGetCount(attachments)
        for i in 0 ..< count {
            let dict = unsafeBitCast(CFArrayGetValueAtIndex(attachments, i), to: CFMutableDictionary.self)
            CFDictionarySetValue(
                dict,
                Unmanaged.passUnretained(key).toOpaque(),
                Unmanaged.passUnretained(kCFBooleanTrue).toOpaque(),
            )
        }
    }

    static func loadFirstVideoTrackBlocking(_ asset: AVURLAsset) -> AVAssetTrack? {
        traceLog("  [load] blocking-load START \(asset.url.lastPathComponent) (queue will block until AVF replies)")
        let sem = DispatchSemaphore(value: 0)
        nonisolated(unsafe) var result: AVAssetTrack?
        asset.loadTracks(withMediaType: .video) { tracks, _ in
            result = tracks?.first
            sem.signal()
        }
        sem.wait()
        traceLog("  [load] blocking-load DONE \(asset.url.lastPathComponent) track=\(result != nil ? "ok" : "nil")")
        return result
    }

    func setExternalHDRHeadroom(_ headroom: Float?) {
        queue.async { [self] in
            guard isRunning, externalHDRHeadroom != headroom else { return }
            externalHDRHeadroom = headroom
            refreshExternalToneMap()
        }
    }

    func setExternalToneMapMode(_ mode: HDRMode) {
        guard externalToneMapMode != mode else { return }
        externalToneMapMode = mode
        refreshExternalToneMap()
    }

    private func refreshExternalToneMap() {
        if externalToneMapMode != .automatic, externalHDRHeadroom != nil, toneMapTrack !== videoTrack {
            toneMapTrack = videoTrack
            toneMapTrackIsHDR = nil
            let track = SendableBox(value: videoTrack)
            Task { [weak self] in
                let isHDR = await VideoProbe.classify(track.value) == true
                self?.queue.async { [weak self] in
                    guard let self, isRunning, toneMapTrack === track.value, videoTrack === track.value else { return }
                    toneMapTrackIsHDR = isHDR
                    refreshExternalToneMap()
                }
            }
        }

        externalToneMap.apply(
            to: rootLayer, mode: externalToneMapMode, headroom: externalHDRHeadroom,
            isHDR: toneMapTrack === videoTrack ? toneMapTrackIsHDR : nil,
        )
    }

    func stop() {
        followTask.withLock { $0?.cancel(); $0 = nil }
        queue.sync {
            extensionLog("  [stop #\(debugID)] stopping renderer for \(asset.url.lastPathComponent)")
            isRunning = false
            setExternalToneMapMode(.automatic)
            cancelPairRefill()
            cancelAppearanceCut()
            appearanceTransition.cancel()
            cancelRamp()
            cancelDeepPauseTimer()
            releaseReaders()
            discardSpareLayer()
            removeDecoderObservers()
            displayLayer.removeFromSuperlayer()
        }
    }

    func setFollowTask(_ task: Task<Void, Never>) {
        followTask.withLock { $0?.cancel(); $0 = task }
    }
}
