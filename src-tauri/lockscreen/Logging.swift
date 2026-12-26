import Foundation
import os

private let maxLogSize: UInt64 = 1_024 * 1_024

private let maxRotatedCopies = 2

private let logURL: URL = {
    let dir = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Documents")
    try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir.appendingPathComponent("extension.log")
}()

private let logLock = OSAllocatedUnfairLock(initialState: nil as FileHandle?)

private nonisolated(unsafe) let logDateFormatter: ISO8601DateFormatter = {
    let f = ISO8601DateFormatter()
    f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
    return f
}()

private func openLogHandle() -> FileHandle? {
    guard let h = try? FileHandle(forWritingTo: logURL) else {
        FileManager.default.createFile(atPath: logURL.path, contents: nil)
        return try? FileHandle(forWritingTo: logURL)
    }
    _ = try? h.seekToEnd()
    return h
}

private func rotateLog() {
    let fm = FileManager.default
    let dir = logURL.deletingLastPathComponent()
    let baseName = logURL.deletingPathExtension().lastPathComponent
    let ext = logURL.pathExtension

    let oldestURL = dir.appendingPathComponent("\(baseName).\(maxRotatedCopies).\(ext)")
    try? fm.removeItem(at: oldestURL)

    if maxRotatedCopies > 1 {
        for i in stride(from: maxRotatedCopies - 1, through: 1, by: -1) {
            let oldURL = dir.appendingPathComponent("\(baseName).\(i).\(ext)")
            let newURL = dir.appendingPathComponent("\(baseName).\(i + 1).\(ext)")
            if fm.fileExists(atPath: oldURL.path) {
                try? fm.moveItem(at: oldURL, to: newURL)
            }
        }
    }

    let rotatedURL = dir.appendingPathComponent("\(baseName).1.\(ext)")
    if fm.fileExists(atPath: logURL.path) {
        try? fm.moveItem(at: logURL, to: rotatedURL)
    }

    let staleStart = maxRotatedCopies + 1
    for i in staleStart ... staleStart + 2 {
        let staleURL = dir.appendingPathComponent("\(baseName).\(i).\(ext)")
        if fm.fileExists(atPath: staleURL.path) {
            try? fm.removeItem(at: staleURL)
        }
    }
}

func dumpMirror(_ obj: Any, label: String = "root", depth: Int = 3, indent: Int = 0) {
    let prefix = String(repeating: "  ", count: indent)
    let mirror = Mirror(reflecting: obj)
    extensionLog("\(prefix)[\(label)] type=\(type(of: obj)) children=\(mirror.children.count)")
    guard depth > 0 else { return }
    for child in mirror.children {
        let childLabel = child.label ?? "?"
        let childValue = child.value
        let desc = String(describing: childValue).prefix(200)
        extensionLog("\(prefix)  .\(childLabel) = \(desc)")
        let childMirror = Mirror(reflecting: childValue)
        if childMirror.children.count > 0, !(childValue is String), !(childValue is Data), !(childValue is URL) {
            dumpMirror(childValue, label: childLabel, depth: depth - 1, indent: indent + 2)
        }
    }
}

let verboseLoggingEnabled: Bool = {
    let url = FileManager.default.homeDirectoryForCurrentUser
        .appendingPathComponent("Documents/VERBOSE_LOG")
    return FileManager.default.fileExists(atPath: url.path)
}()

func traceLog(_ message: @autoclosure () -> String) {
    guard verboseLoggingEnabled else { return }
    extensionLog(message())
}

func extensionLog(_ message: String) {
    logLock.withLock { handle in
        let line = "[\(logDateFormatter.string(from: Date()))] \(message)\n"
        let data = Data(line.utf8)
        if handle == nil {
            handle = openLogHandle()
        }
        if let current = handle, ((try? current.seekToEnd()) ?? 0) >= maxLogSize {
            try? current.close()
            rotateLog()
            handle = openLogHandle()
        }
        guard let current = handle else {
            try? data.write(to: logURL, options: .atomic)
            return
        }
        try? current.write(contentsOf: data)
    }
}
