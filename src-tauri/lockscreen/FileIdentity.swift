import Foundation

nonisolated struct FileIdentity: Codable, Equatable, Sendable {
    let basename: String
    let size: UInt64
    let inode: UInt64
    let modified: Date

    static func sameFile(_ first: URL, _ second: URL) -> Bool {
        var lhs = stat(), rhs = stat()
        guard unsafe stat(first.path, &lhs) == 0, unsafe stat(second.path, &rhs) == 0 else { return false }
        return lhs.st_dev == rhs.st_dev && lhs.st_ino == rhs.st_ino
    }

    init?(of url: URL) {
        guard let attributes = try? FileManager.default.attributesOfItem(atPath: url.path) else { return nil }
        self.init(basename: url.lastPathComponent, attributes: attributes)
    }

    init?(basename: String, attributes: [FileAttributeKey: Any]) {
        guard let inode = (attributes[.systemFileNumber] as? NSNumber)?.uint64Value,
              let size = (attributes[.size] as? NSNumber)?.uint64Value,
              let modified = attributes[.modificationDate] as? Date
        else { return nil }
        self.basename = basename
        self.size = size
        self.inode = inode
        self.modified = modified
    }
}
