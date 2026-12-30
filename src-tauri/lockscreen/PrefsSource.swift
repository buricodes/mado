import Foundation

enum PrefsSource {
    private static var prefsURL: URL {
        madoFolder.appendingPathComponent("prefs.json")
    }

    static func start() {
        postCurrent()
        CFNotificationCenterAddObserver(
            CFNotificationCenterGetDarwinNotifyCenter(),
            nil,
            { _, _, _, _, _ in PrefsSource.postCurrent() },
            "app.mado.live.wallpaper.prefsChanged" as CFString,
            nil,
            .deliverImmediately,
        )
    }

    private static func postCurrent() {
        guard let data = try? Data(contentsOf: prefsURL) else { return }
        do {
            let prefs = try JSONDecoder().decode(PlaybackPrefs.self, from: data)
            PlaybackStore.post(.prefsLoaded(prefs))
        } catch {
            extensionLog("[Prefs] Failed to decode prefs: \(error)")
        }
    }
}
