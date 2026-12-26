import Foundation

enum SettingsPush {
    private struct WeakHandler {
        weak var handler: WallpaperXPCHandler?
    }

    private static let lock = NSLock()
    private nonisolated(unsafe) static var handlers: [WeakHandler] = []

    static func register(_ handler: WallpaperXPCHandler) {
        lock.lock()
        defer { lock.unlock() }
        handlers.removeAll { $0.handler == nil }
        handlers.append(WeakHandler(handler: handler))
    }

    static func unregister(_ handler: WallpaperXPCHandler) {
        lock.lock()
        defer { lock.unlock() }
        handlers.removeAll { $0.handler == nil || $0.handler === handler }
    }

    private nonisolated(unsafe) static var pending: DispatchWorkItem?

    static func libraryDidChange() {
        pending?.cancel()
        let work = DispatchWorkItem {
            pending = nil
            Task { await push() }
        }
        pending = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5, execute: work)
    }

    private static func liveProxies() -> [any WallpaperExtensionProxyXPCProtocol] {
        lock.lock()
        defer { lock.unlock() }
        return handlers.compactMap { $0.handler?.agentProxy }
    }

    static func push() async {
        guard let models = await buildSettingsViewModelsXPC() else {
            extensionLog("[SettingsPush] Build failed — nothing pushed")
            return
        }
        let proxies = liveProxies()
        guard !proxies.isEmpty else {
            extensionLog("[SettingsPush] No live host connection — cache refreshes on the next query")
            return
        }
        extensionLog("[SettingsPush] Pushing view models to \(proxies.count) connection(s)")
        for proxy in proxies {
            proxy.updateSettingsViewModels(models) { error in
                if let error {
                    extensionLog("[SettingsPush] updateSettingsViewModels error: \(error)")
                }
            }
        }
    }
}
