import AVFoundation
import CoreMedia

extension VideoRenderer {

    func apply(_ target: SurfaceTarget) {
        queue.async { [self] in reconcile(to: target) }
    }

    private func reconcile(to target: SurfaceTarget) {
        guard isRunning else { return }
        let dynamicRange = target.hdrMode.dynamicRange
        if displayLayer.preferredDynamicRange != dynamicRange {
            displayLayer.preferredDynamicRange = dynamicRange
            spareLayer?.preferredDynamicRange = dynamicRange
            appearanceTransition.updateDynamicRange(dynamicRange)
            if target.policy == .paused {
                refreshDeepPausedFrame()
            }
        }
        setExternalToneMapMode(target.hdrMode)
        let blendModeChanged = frameMatchedTransitions != target.frameMatchedTransitions
        frameMatchedTransitions = target.frameMatchedTransitions
        let mustHoldSelection = allowsSelectionPlayback && !target.allowsSelectionPlayback && target.policy == .paused
        let waking = renderingSuspended && !target.renderingSuspended
        allowsSelectionPlayback = target.allowsSelectionPlayback
        renderingSuspended = target.renderingSuspended
        let appearanceChanged = wantsDark != target.wantsDark
        wantsDark = target.wantsDark
        let pauseChanged = (target.policy == .paused) != (currentPolicy == .paused)
        let retargetAppearance = appearanceChanged || blendModeChanged || (pauseChanged && movingAppearance == nil)
        if appearanceChanged, currentFade != nil, !renderingSuspended, !mustHoldSelection,
           let leg = movingAppearance, let pair = variantSelector?.pair, let activePair {
            fadeMovingAppearance(leg, towardIncoming: pair.url(dark: wantsDark, in: activePair) != asset.url)
        } else if renderingSuspended || (matchedDissolve == nil && retargetAppearance) {
            cancelAppearanceCut()
        }
        if renderingSuspended || mustHoldSelection {
            if isPaused, rampTimer != nil {
                scheduleDeepPause()
            }
            cancelRamp()
            CMTimebaseSetRate(timebase, rate: 0)
            suspendPairFeed()
            if renderingSuspended {
                appearanceTransition.cancel()
            }
        }
        guard target.policy != currentPolicy else {
            if appearanceChanged || waking || blendModeChanged {
                prepareAppearanceCut()
            }
            return
        }
        extensionLog("  [target #\(debugID)] \(currentPolicy) → \(target.policy)\(target.ramps ? " (ramp)" : "") asset=\(asset.url.lastPathComponent)")
        currentPolicy = target.policy
        switch (target.policy, target.ramps) {
        case (.paused, true): rampDown()
        case (.paused, false): pause()
        case (_, true): rampUp()
        case (_, false): resume()
        }
        prepareAppearanceCut()
    }

    private func pause() {
        guard !isPaused else { return }
        isPaused = true
        cancelRamp()
        CMTimebaseSetRate(timebase, rate: 0.0)
        suspendPairFeed()
        scheduleDeepPause()
    }

    private func resume() {
        guard isPaused else { return }
        isPaused = false
        cancelRamp()
        cancelDeepPauseTimer()
        if currentReader == nil {
            wakeFromDeepPause()
        } else {
            CMTimebaseSetRate(timebase, rate: 1.0)
            resumeFeed()
            prepareAppearanceCut()
        }
    }

    private func wakeFromDeepPause() {
        guard hasStarted, !flushInFlight, !renderingSuspended else { return }
        if pairReadersReleased {
            prepareAppearanceCut()
            return
        }
        feedSuspended = false
        let now = CMTimebaseGetTime(timebase)
        let time = now.isNumeric && lastEnqueuedEnd > .zero && now >= lastEnqueuedEnd
            ? lastEnqueuedEnd - CMTime(value: 1, timescale: 1_000_000_000) : now
        if time.isNumeric, let visible = visibleSources.last(where: { $0.start <= time }),
           let identity = visible.file.identity, loadSource(visible.file.url, pair: nil, matching: identity) {
            ptsOffset = visible.fileLoopStart
            recreatePlayback(resumingAt: time)
        }
        guard currentReader != nil else {
            _ = open(variantSelector?.fallback ?? asset.url, pair: nil)
            return
        }
        CMTimebaseSetRate(timebase, rate: 1.0)
    }

    private static let rampUpDuration: TimeInterval = 2.0
    static let rampDownDuration: TimeInterval = 6.0
    private static let rampStepInterval: TimeInterval = 1.0 / 120.0

    func holdStartedFrame() {
        CMTimebaseSetRate(timebase, rate: 0)
        if variantSelector?.pair == nil {
            feedSuspended = true
        } else {
            suspendPairFeed()
        }
        scheduleDeepPause()
    }

    func firstPresentableFrame(from output: AVAssetReaderTrackOutput) -> CMSampleBuffer? {
        while let sample = output.copyNextSampleBuffer() {
            guard sample.numSamples > 0 else { continue }
            let attachments = CMSampleBufferGetSampleAttachmentsArray(sample, createIfNecessary: false) as? [[CFString: Any]]
            if attachments?.first?[kCMSampleAttachmentKey_DoNotDisplay] as? Bool == true {
                renderer.enqueue(offsetTimingForLoop(sample))
            } else {
                return offsetTimingForLoop(sample)
            }
        }
        return nil
    }

    func rampDown(continuing phase: RampPhase? = nil) {
        isPaused = true
        cancelDeepPauseTimer()
        ramp(to: 0.0, over: Self.rampDownDuration, continuing: phase) { [self] in
            suspendPairFeed()
            scheduleDeepPause()
            if phase != nil {
                prepareAppearanceCut()
            }
        }
    }

    private func rampUp() {
        guard isPaused else { return }
        isPaused = false
        cancelDeepPauseTimer()
        guard currentReader != nil || flushInFlight else {
            cancelRamp()
            wakeFromDeepPause()
            return
        }
        ramp(to: 1.0, over: Self.rampUpDuration)
        resumeFeed()
        prepareAppearanceCut()
    }

    private func ramp(
        to target: Double, over fullDuration: TimeInterval, continuing phase: RampPhase? = nil, then completion: (() -> Void)? = nil,
    ) {
        cancelRamp()
        let liveRate = CMTimebaseGetRate(timebase)
        let distance = abs(target - liveRate)
        guard phase != nil || distance > 0.001 else {
            CMTimebaseSetRate(timebase, rate: target)
            completion?()
            return
        }
        let interval = Self.rampStepInterval
        let start = phase?.startRate ?? liveRate
        let totalSteps = phase?.totalSteps ?? RampMath.steps(distance: distance, fullDuration: fullDuration, stepInterval: interval)
        let firstTick = phase?.firstTick ?? .now() + interval
        var step = phase?.index ?? 0
        if target == 0 {
            rampDownPhase = RampPhase(startRate: start, totalSteps: totalSteps, firstTick: firstTick, index: step)
        }

        if target > start {
            CMTimebaseSetRate(timebase, rate: max(start, 0.01))
        }

        let timer = DispatchSource.makeTimerSource(queue: queue)
        timer.schedule(deadline: firstTick + Double(step) * interval, repeating: interval)
        timer.setEventHandler { [weak self] in
            guard let self, isRunning else {
                timer.cancel()
                return
            }
            step += 1
            if phase != nil {
                let now = DispatchTime.now().uptimeNanoseconds
                let elapsed = max(now, firstTick.uptimeNanoseconds) - firstTick.uptimeNanoseconds
                let scheduled = Int(Double(elapsed) / (interval * 1_000_000_000)) + 1
                step = min(totalSteps, max(step, scheduled))
            }
            rampDownPhase?.index = step
            let progress = Double(step) / Double(totalSteps)
            let rate = RampMath.rate(from: start, to: target, progress: progress)
            CMTimebaseSetRate(timebase, rate: phase == nil ? rate : min(rate, CMTimebaseGetRate(timebase)))

            if step >= totalSteps {
                timer.cancel()
                rampTimer = nil
                rampDownPhase = nil
                completion?()
            }
        }
        rampTimer = timer
        timer.resume()
    }

    func cancelRamp() {
        rampTimer?.cancel()
        rampTimer = nil
        rampDownPhase = nil
    }

    private static let deepPauseDelay: TimeInterval = 30

    func scheduleDeepPause() {
        cancelDeepPauseTimer()
        guard hasStarted, currentReader != nil, !pairReadersReleased else { return }
        let timer = DispatchSource.makeTimerSource(queue: queue)
        timer.schedule(deadline: .now() + Self.deepPauseDelay)
        timer.setEventHandler { [weak self] in
            self?.enterDeepPause()
        }
        deepPauseTimer = timer
        timer.resume()
    }

    func cancelDeepPauseTimer() {
        deepPauseTimer?.cancel()
        deepPauseTimer = nil
    }

    private func enterDeepPause() {
        cancelDeepPauseTimer()
        guard isRunning, isPaused, currentReader != nil, !flushInFlight else { return }
        if variantSelector?.pair != nil {
            pairReadersReleased = true
            feedSuspended = true
            cancelAppearanceCut()
        }
        releaseReaders()
        extensionLog("  [Renderer] Deep-paused — freed asset readers")
        if pairReadersReleased {
            renderer.flush()
            needsDeepPauseFrameRefresh = true
            prepareAppearanceCut()
        }
    }

    private func refreshDeepPausedFrame() {
        guard needsDeepPauseFrameRefresh, pairReadersReleased, currentReader == nil, !flushInFlight,
              CMTimebaseGetRate(timebase) == 0,
              let pixels = renderer.displayedPixelBuffer() else { return }
        let time = CMTimebaseGetTime(timebase)
        let timing = CMSampleTimingInfo(duration: .invalid, presentationTimeStamp: time, decodeTimeStamp: .invalid)
        guard let format = try? CMVideoFormatDescription(imageBuffer: pixels),
              let sample = try? CMSampleBuffer(imageBuffer: pixels, formatDescription: format, sampleTiming: timing) else { return }

        needsDeepPauseFrameRefresh = false
        Self.setAttachment(kCMSampleAttachmentKey_DisplayImmediately, on: sample)
        CATransaction.flush()
        renderer.enqueue(sample)
        traceLog("  [Renderer #\(debugID)] Refreshed deep-paused frame at \(time.seconds)")
    }

    func releaseReaders() {
        cancelPairRefill()
        feedGeneration &+= 1
        renderer.stopRequestingMediaData()
        currentReader?.cancelReading()
        currentReader = nil
        currentOutput = nil
        discardNextReader()
    }

    private func recreatePlayback(resumingAt resumeTime: CMTime? = nil) {
        traceLog("  [recreatePlayback #\(debugID)] seamless=\(resumeTime != nil) asset=\(asset.url.lastPathComponent)")
        renderer.stopRequestingMediaData()
        currentReader?.cancelReading()
        currentReader = nil
        currentOutput = nil
        discardNextReader()

        guard openedFile != nil, openedFile == FileIdentity(of: asset.url), let reader = try? AVAssetReader(asset: asset) else {
            extensionLog("  [recreatePlayback] FAILED to create AVAssetReader for \(asset.url.lastPathComponent)")
            return
        }
        if let resumeTime {
            reader.timeRange = CMTimeRange(start: CMTimeMaximum(.zero, resumeTime - ptsOffset), duration: .positiveInfinity)
        }
        let output = AVAssetReaderTrackOutput(track: videoTrack, outputSettings: nil)
        output.alwaysCopiesSampleData = false
        guard reader.canAdd(output) else { return }
        reader.add(output)
        guard reader.startReading(), FileIdentity(of: asset.url) == openedFile else {
            reader.cancelReading()
            return
        }
        renderer.flush(removingDisplayedImage: resumeTime == nil)
        currentReader = reader
        currentOutput = output

        lastEnqueuedEnd = resumeTime ?? .zero
        if resumeTime == nil {
            ptsOffset = .zero
        }
        CMTimebaseSetTime(timebase, time: lastEnqueuedEnd)
        recordSnapshotSource(at: lastEnqueuedEnd)
        if resumeTime == nil {
            enqueueRestartFrame(firstPresentableFrame(from: output))
        }

        prepareNextReader()
        feedFromCurrentReader()
    }

    func restartWithCurrentAsset() {
        traceLog("  [restart #\(debugID)] ENTER flushInFlight=\(flushInFlight) pending=\(pendingRestart) asset=\(asset.url.lastPathComponent)")
        if flushInFlight {
            pendingRestart = true
            traceLog("  [restart #\(debugID)] flush in flight → coalescing to latest (\(asset.url.lastPathComponent))")
            return
        }
        needsMatchedRecovery = false
        cancelDeepPauseTimer()
        flushInFlight = true
        appearanceTransition.cancel()
        if rampTimer == nil {
            CMTimebaseSetRate(timebase, rate: 0)
        }
        releaseReaders()

        traceLog("  [restart #\(debugID)] flushing decoder for \(asset.url.lastPathComponent)")
        renderer.flush(removingDisplayedImage: false) { [weak self] in
            guard let self else { return }
            queue.async { [weak self] in
                self?.finishRestart()
            }
        }
    }

    private func finishRestart() {
        flushInFlight = false
        guard isRunning else { return }
        traceLog("  [restart #\(debugID)] FLUSH-CB on queue: flushInFlight→false, pending=\(pendingRestart), asset=\(asset.url.lastPathComponent), isRunning=\(isRunning)")
        if pendingRestart {
            pendingRestart = false
            traceLog("  [restart #\(debugID)] coalesced → restarting to \(asset.url.lastPathComponent)")
            restartWithCurrentAsset()
            return
        }
        guard let (reader, output) = startSelectedReader() else {
            extensionLog("  [restart #\(debugID)] FAILED to create AVAssetReader for \(asset.url.lastPathComponent)")
            currentReader = nil
            currentOutput = nil
            return
        }
        currentReader = reader
        currentOutput = output

        let rate = rampTimer.map { _ in CMTimebaseGetRate(timebase) }
        let holdsFrame = renderingSuspended || (isPaused && rate == nil)
        CMTimebaseSetRate(timebase, rate: 0)

        ptsOffset = .zero
        lastEnqueuedEnd = .zero
        CMTimebaseSetTime(timebase, time: .zero)
        recordSnapshotSource(at: .zero)

        enqueueRestartFrame(firstPresentableFrame(from: output), holding: holdsFrame)

        if holdsFrame {
            holdStartedFrame()
        } else {
            CMTimebaseSetRate(timebase, rate: rate ?? 1)
            feedSuspended = false
        }
        traceLog(
            "  [restart #\(debugID)] playing \(asset.url.lastPathComponent) rate=\(CMTimebaseGetRate(timebase)) " +
                "rendererStatus=\(renderer.status.rawValue) requiresFlush=\(renderer.requiresFlushToResumeDecoding) " +
                "readerStatus=\(reader.status.rawValue) err=\(renderer.error?.localizedDescription ?? "-")",
        )
        prepareAppearanceCut()
        feedLogBudget = 4
        prepareNextReader()
        feedFromCurrentReader()
    }

    func enqueueRestartFrame(_ frame: CMSampleBuffer?, holding: Bool = false) {
        guard let frame else { return }
        let time = frame.outputPresentationTimeStamp
        if holding, time.isNumeric, time > .zero {
            CMTimebaseSetTime(timebase, time: time)
        }
        Self.setAttachment(kCMSampleAttachmentKey_DisplayImmediately, on: frame)
        renderer.enqueue(frame)
        if let end = sampleEnd(frame) {
            lastEnqueuedEnd = end
        }
    }

    func prepareNextReader() {
        queue.async { [weak self] in
            guard let self, isRunning, currentReader != nil, !flushInFlight, !renderingSuspended, !pairReadersReleased else { return }
            if let pair = variantSelector?.pair {
                _ = preloadLoopReader(for: pair.url(dark: nextLoopIsDark(for: pair), in: nextPlayback(for: pair)))
            } else {
                _ = preloadLoopReader(for: nextSingleURL())
            }
        }
    }

    private func nextLoopIsDark(for pair: PairRendition) -> Bool {
        guard !useKeyframeCut, let activePair else { return wantsDark }
        return asset.url == pair.url(dark: true, in: activePair)
    }

    private func nextPlayback(for pair: PairRendition) -> PairRendition.Playback {
        if isPaused || movingAppearance != nil || matchedDissolve != nil || cutTask != nil, let activePair, pair.retains(activePair) {
            return activePair
        }
        return pair.playback(for: currentPolicy)
    }

    private func nextSingleURL() -> URL {
        variantSelector?.variant(for: currentPolicy) ?? asset.url
    }

    func discardNextReader() {
        nextReader?.cancelReading()
        nextReader = nil
        nextOutput = nil
        nextFile = nil
    }

    private func preloadLoopReader(for url: URL) -> Bool {
        guard let identity = FileIdentity(of: url) else { return false }
        if (nextReader?.asset as? AVURLAsset)?.url == url, nextFile == identity {
            return true
        }
        discardNextReader()

        let sameFile = asset.url == url && openedFile == identity
        let nextAsset = sameFile ? asset : AVURLAsset(url: url)
        guard let track = sameFile ? videoTrack : Self.loadFirstVideoTrackBlocking(nextAsset),
              FileIdentity(of: url) == identity,
              let reader = try? AVAssetReader(asset: nextAsset) else {
            return false
        }
        let output = AVAssetReaderTrackOutput(track: track, outputSettings: nil)
        output.alwaysCopiesSampleData = false
        guard reader.canAdd(output) else { return false }
        reader.add(output)
        nextReader = reader
        nextOutput = output
        nextFile = identity
        return true
    }

    private func startLoopReader(for url: URL, pair: PairRendition.Playback?) -> Bool {
        guard preloadLoopReader(for: url), let nextReader,
              nextReader.startReading(), nextFile == FileIdentity(of: url),
              pair.map({ $0.identity(for: url) == nextFile && $0.filesMatch }) ?? true else {
            discardNextReader()
            return false
        }
        return true
    }

    private func swapToNextReader() {
        guard isRunning, !flushInFlight, !feedSuspended else { return }
        renderer.stopRequestingMediaData()

        let playback: PairRendition.Playback?
        if let pair = variantSelector?.pair {
            let desired = nextPlayback(for: pair)
            let dark = nextLoopIsDark(for: pair)
            if startLoopReader(for: pair.url(dark: dark, in: desired), pair: desired) {
                playback = desired
            } else if desired != pair.originals, startLoopReader(for: pair.url(dark: dark), pair: pair.originals) {
                playback = pair.originals
            } else {
                extensionLog("  [Renderer #\(debugID)] No validated pair reader for next loop")
                return
            }
        } else {
            let desired = nextSingleURL()
            let original = variantSelector?.fallback ?? asset.url
            guard startLoopReader(for: desired, pair: nil)
                || (desired != original && startLoopReader(for: original, pair: nil)) else {
                extensionLog("  [Renderer #\(debugID)] No reader for next loop")
                return
            }
            playback = nil
        }

        guard let reader = nextReader, let output = nextOutput, let nextAsset = reader.asset as? AVURLAsset else { return }
        if activePair != playback || useKeyframeCut {
            cancelAppearanceCut()
        }
        if asset.url != nextAsset.url {
            traceLog("  [Renderer] Switched variant: \(nextAsset.url.lastPathComponent)")
        }
        ptsOffset = lastEnqueuedEnd
        currentReader = reader
        currentOutput = output
        asset = nextAsset
        videoTrack = output.track
        openedFile = nextFile
        activePair = playback
        nextReader = nil
        nextOutput = nil
        nextFile = nil
        recordSnapshotSource(at: ptsOffset)
        prepareNextReader()
        prepareAppearanceCut()
        feedFromCurrentReader()
    }

    func cancelPairRefill() {
        guard let timer = pairRefill else { return }
        pairRefill = nil
        if let source = timer as? DispatchSource {
            CMTimebaseRemoveTimerDispatchSource(timebase, timerSource: source)
        }
        timer.cancel()
    }

    private func deferPairFeedIfFull(_ playback: PairRendition.Playback, generation: Int) -> Bool {
        let frame = CMTime(value: playback.validation.frameTicks, timescale: playback.validation.timescale)
        let reserve: CMTime
        if matchedDissolve != nil {
            reserve = CMTimeMultiply(frame, multiplier: 2)
        } else {
            let minimum = CMTime(value: 1, timescale: frameMatchedTransitions ? 24 : 8)
            reserve = CMTimeMaximum(minimum, CMTimeMultiply(frame, multiplier: 3))
        }
        guard lastEnqueuedEnd - CMTimebaseGetTime(timebase) >= reserve + reserve else { return false }
        let timer = DispatchSource.makeTimerSource(queue: queue)
        timer.setEventHandler { [weak self] in
            guard let self, feedGeneration == generation, isRunning, !flushInFlight, !feedSuspended else { return }
            feedFromCurrentReader()
        }
        timer.resume()
        guard let source = timer as? DispatchSource,
              CMTimebaseAddTimerDispatchSource(timebase, timerSource: source) == noErr else {
            timer.cancel()
            return false
        }
        guard CMTimebaseSetTimerDispatchSourceNextFireTime(timebase, timerSource: source, fireTime: lastEnqueuedEnd - reserve, flags: 0) == noErr else {
            CMTimebaseRemoveTimerDispatchSource(timebase, timerSource: source)
            timer.cancel()
            return false
        }
        pairRefill = timer
        renderer.stopRequestingMediaData()
        return true
    }

    func feedFromCurrentReader() {
        guard !feedSuspended, !needsMatchedRecovery else { return }
        cancelPairRefill()
        feedGeneration &+= 1
        let generation = feedGeneration
        renderer.requestMediaDataWhenReady(on: queue) { [weak self] in
            guard self?.feedGeneration == generation else { return }
            guard let self, isRunning, !feedSuspended, !flushInFlight else {
                self?.renderer.stopRequestingMediaData()
                return
            }
            feedReadyFrames(generation: generation)
        }
    }

    private func feedReadyFrames(generation: Int) {
        guard decoderAllowsFeed(generation: generation), pairRefill == nil else { return }
        if let activePair, deferPairFeedIfFull(activePair, generation: generation) {
            return
        }
        var enqueuedThisTick = 0
        while renderer.isReadyForMoreMediaData, activePair == nil || enqueuedThisTick < 8 {
            if let blend = matchedDissolve, lastEnqueuedEnd >= blend.stream.frontier {
                autoreleasepool { enqueueMatchedFrame() }
                return
            }
            guard let input = currentOutput?.copyNextSampleBuffer() else {
                finishLoop(generation: generation, enqueuedThisTick: enqueuedThisTick)
                return
            }
            if variantSelector?.pair != nil, input.numSamples == 0 {
                continue
            }
            let sample = appearanceSample(input)
            let adjusted = offsetTimingForLoop(sample)
            enqueuedThisTick += 1

            if let end = sampleEnd(adjusted), end > lastEnqueuedEnd {
                lastEnqueuedEnd = end
            }
            renderer.enqueue(adjusted)
        }
        if feedLogBudget > 0 {
            feedLogBudget -= 1
            traceLog(
                "  [feed #\(debugID)] tick enqueued=\(enqueuedThisTick) status=\(renderer.status.rawValue) " +
                    "requiresFlush=\(renderer.requiresFlushToResumeDecoding) ready=\(renderer.isReadyForMoreMediaData) " +
                    "timebase=\(CMTimebaseGetTime(timebase).seconds)",
            )
        }
    }

    private func decoderAllowsFeed(generation: Int) -> Bool {
        if variantSelector?.pair != nil, renderer.status == .failed || renderer.requiresFlushToResumeDecoding {
            requestPairedDecoderRecovery()
            return false
        }

        if renderer.status == .failed {
            extensionLog("  [Renderer] Status failed: \(renderer.error?.localizedDescription ?? "unknown"), recovering")
            renderer.stopRequestingMediaData()
            queue.async { [weak self] in
                guard self?.feedGeneration == generation else { return }
                self?.recoverFromError()
            }
            return false
        }

        if renderer.requiresFlushToResumeDecoding {
            traceLog(
                "  [feed #\(debugID)] requiresFlushToResumeDecoding=YES → renderer.flush() " +
                    "(frames enqueued after may be discarded); status=\(renderer.status.rawValue)",
            )
            renderer.flush()
        }
        return true
    }

    private func finishLoop(generation: Int, enqueuedThisTick: Int) {
        if feedLogBudget > 0 {
            traceLog(
                "  [feed #\(debugID)] reader exhausted after enqueuing this tick=\(enqueuedThisTick); " +
                    "status=\(renderer.status.rawValue) → swapToNextReader",
            )
        }
        renderer.stopRequestingMediaData()
        queue.async { [weak self] in
            guard self?.feedGeneration == generation else { return }
            self?.swapToNextReader()
        }
    }

    private func sampleEnd(_ sample: CMSampleBuffer) -> CMTime? {
        let pts = CMSampleBufferGetPresentationTimeStamp(sample)
        guard pts.isValid else { return nil }
        let duration = CMSampleBufferGetDuration(sample)
        return pts + (duration.isValid && duration > .zero ? duration : CMTime(value: 1, timescale: 60))
    }

    func offsetTimingForLoop(_ sample: CMSampleBuffer) -> CMSampleBuffer {
        offsetSampleTiming(sample, by: ptsOffset) ?? sample
    }

    func requestPairedDecoderRecovery() {
        guard isRunning, hasStarted, !flushInFlight, !pairReadersReleased, variantSelector?.pair != nil, !needsMatchedRecovery else { return }
        cancelAppearanceCut()
        needsMatchedRecovery = true
        renderer.stopRequestingMediaData()
        cancelPairRefill()
        feedGeneration &+= 1
        let generation = cutGeneration
        let deadline = max(.now(), nextDecoderRetry)
        nextDecoderRetry = deadline + .seconds(1)
        extensionLog("[Appearance #\(debugID)] Recovering paired decoder from a sync frame")
        queue.asyncAfter(deadline: deadline) { [weak self] in
            guard let self, cutGeneration == generation, needsMatchedRecovery else { return }
            prepareAppearanceCut()
        }
    }

    private func recoverFromError() {
        recreatePlayback()
        CMTimebaseSetRate(timebase, rate: isPaused ? 0.0 : 1.0)
    }
}
