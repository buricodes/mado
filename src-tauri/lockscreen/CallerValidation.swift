import Foundation
import Security

enum CallerValidation {
    static func isAcceptable(_ connection: NSXPCConnection) -> Bool {
        guard connection.responds(to: NSSelectorFromString("auditToken")) else {
            extensionLog("  [Caller] auditToken SPI unavailable — accepting (fail-open)")
            return true
        }

        var token = connection.auditToken
        let tokenData = withUnsafeBytes(of: &token) { Data($0) }
        let attrs = [kSecGuestAttributeAudit: tokenData] as CFDictionary

        var code: SecCode?
        let status = SecCodeCopyGuestWithAttributes(nil, attrs, [], &code)
        guard status == errSecSuccess, let code else {
            extensionLog("  [Caller] Could not derive peer SecCode (status \(status)) — accepting (fail-open)")
            return true
        }

        guard let appleReq = requirement("anchor apple") else {
            extensionLog("  [Caller] Could not build anchor-apple requirement — accepting (fail-open)")
            return true
        }

        let appleStatus = SecCodeCheckValidity(code, SecCSFlags(rawValue: 0), appleReq)
        guard appleStatus == errSecSuccess else {
            extensionLog("  [Caller] REJECTED non-Apple caller (status \(appleStatus))")
            return false
        }

        if let agentReq = requirement("identifier \"com.apple.wallpaper.agent\""),
           SecCodeCheckValidity(code, SecCSFlags(rawValue: 0), agentReq) != errSecSuccess {
            extensionLog("  [Caller] Apple caller is not WallpaperAgent — accepting with note")
        }
        return true
    }

    private static func requirement(_ text: String) -> SecRequirement? {
        var req: SecRequirement?
        guard SecRequirementCreateWithString(text as CFString, SecCSFlags(rawValue: 0), &req) == errSecSuccess else {
            return nil
        }
        return req
    }
}
