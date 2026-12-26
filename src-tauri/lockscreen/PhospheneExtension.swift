import AppKit
import ExtensionFoundation
import Foundation

@main
final class PhospheneExtension: NSObject, AppExtension {
    override required init() {
        super.init()

        let frameworkPath = "/System/Library/PrivateFrameworks/WallpaperExtensionKit.framework/WallpaperExtensionKit"
        if let handle = dlopen(frameworkPath, RTLD_LAZY) {
            _ = handle
            extensionLog("INIT (PID: \(ProcessInfo.processInfo.processIdentifier)) — WallpaperExtensionKit loaded")
            verifyRuntimeLayout()
            VideoLibrary.shared.scan()
            observeLibraryChanges()
            DispatchQueue.main.asyncAfter(deadline: .now() + 2.0) {
                Task { await SettingsPush.push() }
            }
            SystemEvents.start()
            DisplayReconfiguration.start()
            PrefsSource.start()
            PowerMonitor.shared.startMonitoring()
            Task(name: "Power events") {
                for await power in PowerMonitor.shared.stateChanges() {
                    PlaybackStore.post(.powerChanged(power))
                }
            }
            DispatchQueue.main.async {
                MainActor.assumeIsolated { PlaybackStore.shared.startPublishing() }
            }
        } else {
            let err = String(cString: dlerror())
            extensionLog("INIT (PID: \(ProcessInfo.processInfo.processIdentifier)) — dlopen failed: \(err)")
        }
    }

    private func verifyRuntimeLayout() {
        let critical = [
            "WallpaperRemoteContextXPC",
            "WallpaperSnapshotXPC",
            "WallpaperCreationRequestXPC",
            "WallpaperSettingsViewModelsXPC",
            "WallpaperIDXPC",
        ]
        let missing = critical.filter { objc_getClass($0) == nil }
        if missing.isEmpty {
            extensionLog("  [SelfCheck] Runtime layout OK — all \(critical.count) critical classes present")
        } else {
            extensionLog("  [SelfCheck] UNSUPPORTED RUNTIME — missing: \(missing.joined(separator: ", ")). Rendering/snapshots may be degraded.")
        }
    }

    private func observeLibraryChanges() {
        let center = CFNotificationCenterGetDarwinNotifyCenter()
        let observer = Unmanaged.passUnretained(self).toOpaque()
        CFNotificationCenterAddObserver(
            center,
            observer,
            { _, _, _, _, _ in
                guard VideoLibrary.shared.scan() else { return }
                extensionLog("[Extension] Library changed notification received, re-scanned")
                Lifecycle.queue.async { SurfaceRegistry.shared.reconcileLibrary() }
                SettingsPush.libraryDidChange()
            },
            "app.mado.live.wallpaper.libraryChanged" as CFString,
            nil,
            .deliverImmediately,
        )
    }

    var configuration: some AppExtensionConfiguration {
        WallpaperExtensionConfig()
    }
}
