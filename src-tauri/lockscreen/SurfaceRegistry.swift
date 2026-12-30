import Foundation
import os
import QuartzCore

struct HostedSurface: @unchecked Sendable {
    let caContext: AnyObject
    let contextId: UInt32
    let rootLayer: CALayer
    var renderer: VideoRenderer?
    let displayID: UInt32?
    var videoID: String?
    let isPreview: Bool
    var destSize: CGSize
    var scaleFactor: CGFloat
    var rendererPending = false
    var reloadOnInstall = false
}

final class SurfaceRegistry: Sendable {
    static let shared = SurfaceRegistry()

    private struct Contents: @unchecked Sendable {
        var surfaces: [SurfaceKey: HostedSurface] = [:]
        var keyForWallpaperUUID: [UUID: SurfaceKey] = [:]
        var cacheDirectoryURL: URL?
    }

    private let lock = OSAllocatedUnfairLock(initialState: Contents())

    private init() {}

    func surface(for key: SurfaceKey) -> HostedSurface? {
        lock.withLock { $0.surfaces[key] }
    }

    func install(_ surface: HostedSurface, for key: SurfaceKey) {
        lock.withLock { $0.surfaces[key] = surface }
    }

    var surfaceKeys: [SurfaceKey] {
        lock.withLock { Array($0.surfaces.keys) }
    }

    func claimRendererCreate(for key: SurfaceKey) -> Bool {
        let claimed = lock.withLock { contents -> Bool in
            guard var surface = contents.surfaces[key] else { return false }
            if surface.renderer != nil || surface.rendererPending {
                return false
            }
            surface.rendererPending = true
            contents.surfaces[key] = surface
            return true
        }
        traceLog("  [claimRendererCreate] \(key) → \(claimed ? "CLAIMED" : "denied (renderer exists or create pending)")")
        return claimed
    }

    func clearRendererPending(for key: SurfaceKey, contextID: UInt32) {
        lock.withLock { contents in
            if contents.surfaces[key]?.contextId == contextID {
                contents.surfaces[key]?.rendererPending = false
            }
        }
    }

    func installRenderer(_ renderer: VideoRenderer, videoID: String?, for key: SurfaceKey, contextID: UInt32) async -> Bool {
        let needsReload = lock.withLock { contents -> Bool? in
            guard var surface = contents.surfaces[key], surface.contextId == contextID,
                  surface.rendererPending, surface.renderer == nil else { return nil }
            surface.renderer = renderer
            surface.videoID = videoID
            surface.rendererPending = false
            let needsReload = surface.reloadOnInstall
            surface.reloadOnInstall = false
            contents.surfaces[key] = surface
            return needsReload
        }
        guard let needsReload else { return false }
        guard needsReload else { return true }
        return await withCheckedContinuation { ready in
            Lifecycle.queue.async { [self] in
                guard let surface = surface(for: key), surface.renderer === renderer else {
                    ready.resume(returning: false)
                    return
                }
                reload(renderer, for: key, choice: ShuffleController.shared.resolveChoice(surface.videoID))
                ready.resume(returning: true)
            }
        }
    }

    func updateGeometryIfChanged(destSize: CGSize, scaleFactor: CGFloat, for key: SurfaceKey) -> HostedSurface? {
        lock.withLock { contents -> HostedSurface? in
            guard var surface = contents.surfaces[key] else { return nil }
            if surface.destSize == destSize, surface.scaleFactor == scaleFactor {
                return nil
            }
            surface.destSize = destSize
            surface.scaleFactor = scaleFactor
            contents.surfaces[key] = surface
            return surface
        }
    }

    func updateVideoID(_ videoID: String?, for key: SurfaceKey) {
        lock.withLock { $0.surfaces[key]?.videoID = videoID }
    }

    func forEachRenderer(_ body: (VideoRenderer) -> Void) {
        let renderers = lock.withLock { $0.surfaces.values.compactMap(\.renderer) }
        renderers.forEach(body)
    }

    func reconcileLibrary() {
        let state = PlaybackStore.snapshot
        let hosted = lock.withLock { $0.surfaces.values.compactMap(\.videoID) }
        for id in Set(hosted + [state.lastVideoID].compactMap(\.self) + state.shufflePicks.values)
            where PathSafety.isValidEntryID(id) && VideoLibrary.shared.videoURL(for: id) == nil {
            removeSurfaces(showing: id)
            PlaybackStore.post(.videoRemoved(id))
        }

        let shuffle = ShuffleController.shared
        var shufflePicks = [String: String]()
        for choice in Set(hosted) where isShuffleChoice(choice) {
            let pick = shuffle.resolveChoice(choice)
            PlaybackStore.post(.shufflePicked(pick, choice: choice))
            if let pick {
                shufflePicks[choice] = pick
            } else {
                removeSurfaces(showing: choice)
                shuffle.syncActiveWithSurfaces()
            }
        }
        for key in surfaceKeys {
            let surface = lock.withLock { contents in
                if contents.surfaces[key]?.rendererPending == true {
                    contents.surfaces[key]?.reloadOnInstall = true
                }
                return contents.surfaces[key]
            }
            guard let surface else { continue }
            if let renderer = surface.renderer {
                reload(renderer, for: key, choice: surface.videoID.flatMap { shufflePicks[$0] } ?? surface.videoID)
            }
            refreshBMPSnapshot(for: key)
        }
    }

    private func reload(_ renderer: VideoRenderer, for key: SurfaceKey, choice: String?) {
        let choice = LiveScreens.video(for: choice, on: key.displayID)
        guard let url = findVideoURL(forChoice: choice) else { return }
        let selector = VideoSourceSelection(choice: choice, fallback: url)
        let state = PlaybackStore.snapshot
        let mode = state.surfaces[key]?.appearance ?? .automatic
        let source = selector.pair?.url(dark: mode.usesDark(systemDark: state.systemDark)) ?? url
        renderer.reload(to: source, selector: selector)
    }

    func hasSurface(showing videoID: String) -> Bool {
        lock.withLock { $0.surfaces.values.contains { $0.videoID == videoID } }
    }

    func renderers(showing videoID: String) -> [VideoRenderer] {
        lock.withLock { contents in
            contents.surfaces.values.filter { $0.videoID == videoID }.compactMap(\.renderer)
        }
    }

    private func removeSurfaces(showing videoID: String) {
        let removed = lock.withLock { contents -> [SurfaceKey: HostedSurface] in
            let matches = contents.surfaces.filter { $0.value.videoID == videoID }
            for key in matches.keys {
                contents.surfaces[key] = nil
            }
            return matches
        }
        for (key, surface) in removed {
            surface.renderer?.stop()
            invalidateRemoteContext(surface.caContext)
            PlaybackStore.post(.surfaceRemoved(key))
        }
    }

    @discardableResult
    func tearDown(_ key: SurfaceKey) -> Bool {
        guard let removed = lock.withLock({ $0.surfaces.removeValue(forKey: key) }) else { return false }
        removed.renderer?.stop()
        invalidateRemoteContext(removed.caContext)
        return true
    }

    var count: Int {
        lock.withLock { $0.surfaces.count }
    }

    func hasLiveRenderer(onDisplay displayID: UInt32, isPreview: Bool) -> Bool {
        lock.withLock { contents in
            contents.surfaces.values.contains { $0.displayID == displayID && $0.renderer != nil && $0.isPreview == isPreview }
        }
    }

    func register(wallpaperID uuid: UUID, as key: SurfaceKey) {
        lock.withLock { $0.keyForWallpaperUUID[uuid] = key }
    }

    func key(forWallpaperID uuid: UUID) -> SurfaceKey? {
        lock.withLock { $0.keyForWallpaperUUID[uuid] }
    }

    func forget(wallpaperID uuid: UUID) {
        lock.withLock { _ = $0.keyForWallpaperUUID.removeValue(forKey: uuid) }
    }

    var cacheDirectoryURL: URL? {
        get { lock.withLock { $0.cacheDirectoryURL } }
        set { lock.withLock { $0.cacheDirectoryURL = newValue } }
    }
}

func invalidateRemoteContext(_ caContext: AnyObject) {
    let sel = NSSelectorFromString("invalidate")
    guard let object = caContext as? NSObject, object.responds(to: sel) else { return }
    object.perform(sel)
}
