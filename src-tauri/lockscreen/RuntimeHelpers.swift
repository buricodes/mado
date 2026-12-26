import Foundation
import IOSurface
import ObjectiveC

struct SendableBox<T>: @unchecked Sendable { let value: T }

func createRemoteContextXPC(contextId: UInt32) -> AnyObject? {
    guard let realClass = objc_getClass("WallpaperRemoteContextXPC") as? AnyClass,
          let raw = class_createInstance(realClass, 0) else {
        extensionLog("  ERROR: Could not create WallpaperRemoteContextXPC")
        return nil
    }

    let obj = raw as AnyObject
    let ptr = Unmanaged.passUnretained(obj).toOpaque()
    let ivarOffset: Int = if let ivar = class_getInstanceVariable(realClass, "box") {
        ivar_getOffset(ivar)
    } else {
        8
    }
    guard ivarOffset >= 0,
          ivarOffset + MemoryLayout<UInt32>.size <= class_getInstanceSize(realClass) else {
        extensionLog("  ERROR: WallpaperRemoteContextXPC layout unexpected (offset \(ivarOffset), size \(class_getInstanceSize(realClass)))")
        return nil
    }
    ptr.advanced(by: ivarOffset).storeBytes(of: contextId, as: UInt32.self)
    traceLog("  Created WallpaperRemoteContextXPC (contextId: \(contextId), offset: \(ivarOffset))")
    return obj
}

func createSnapshotXPC(surface: IOSurface) -> AnyObject? {
    guard let snapshotXPCClass = objc_getClass("WallpaperSnapshotXPC") as? AnyClass,
          let instance = class_createInstance(snapshotXPCClass, 0) else {
        extensionLog("  [Snapshot] Failed to create WallpaperSnapshotXPC")
        return nil
    }

    let snapshotOffset = 8
    guard snapshotOffset + MemoryLayout<UnsafeRawPointer>.size <= class_getInstanceSize(snapshotXPCClass) else {
        extensionLog("  [Snapshot] WallpaperSnapshotXPC layout unexpected (size \(class_getInstanceSize(snapshotXPCClass)))")
        return nil
    }

    let surfaceRef = Unmanaged.passRetained(surface).toOpaque()
    let instancePtr = Unmanaged.passUnretained(instance as AnyObject).toOpaque()
    instancePtr.advanced(by: snapshotOffset).storeBytes(of: surfaceRef, as: UnsafeRawPointer.self)
    return instance as AnyObject
}
