import AppKit

let madoLiveID = "4D41444F-4C49-5645-8000-000000000001"

let madoFolder: URL = {
    let home = getpwuid(getuid()).flatMap { String(validatingCString: $0.pointee.pw_dir) } ?? NSHomeDirectory()
    return URL(fileURLWithPath: home).appendingPathComponent("Library/Application Support/app.mado.live/lockscreen")
}()

enum LiveScreens {
    private static var list: [String: String] {
        let file = madoFolder.appendingPathComponent("screens.json")
        return (try? JSONDecoder().decode([String: String].self, from: Data(contentsOf: file))) ?? [:]
    }

    static func video(for choice: String?, on displayID: UInt32?) -> String? {
        guard choice == madoLiveID, let displayID, let video = list[name(of: displayID)], VideoLibrary.shared.entry(for: video) != nil else { return choice }
        return video
    }

    static func name(of displayID: UInt32) -> String {
        let base = maker(displayID)
        let twins = NSScreen.screens.compactMap(\.cgDirectDisplayID).filter { maker($0) == base }
        let place = twins.firstIndex(of: displayID) ?? 0
        return place == 0 ? base : "\(base)-\(place + 1)"
    }

    private static func maker(_ id: UInt32) -> String { "\(CGDisplayVendorNumber(id))-\(CGDisplayModelNumber(id))-\(CGDisplaySerialNumber(id))" }
}
