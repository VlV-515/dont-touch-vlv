import AppKit

enum AppBranding {
    static let displayName = "Dont Touch vlv"
    static let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "0.1.0"
    static let build = Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? "1"
    static let developerURL = URL(string: "https://github.com/VlV-515")!
    static let projectURL = URL(string: "https://github.com/VlV-515/dont-touch-vlv")!
    static let sourceForgeURL = URL(string: "https://sourceforge.net/projects/dont-touch-vlv/")!
    static let licenseURL = URL(string: "https://github.com/VlV-515/dont-touch-vlv/blob/main/LICENSE")!

    static func applicationIcon() -> NSImage {
        if let bundleIconURL = Bundle.main.url(forResource: "AppIcon", withExtension: "icns"),
           let image = NSImage(contentsOf: bundleIconURL) {
            return image
        }

        let developmentIconURL = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
            .appendingPathComponent("Assets/AppIcon.icns")
        return NSImage(contentsOf: developmentIconURL) ?? NSApp.applicationIconImage
    }

    static func menuBarIcon() -> NSImage {
        let size = NSSize(width: 18, height: 18)
        let image = NSImage(size: size)
        image.lockFocus()
        NSColor.black.setFill()
        NSBezierPath(roundedRect: NSRect(x: 2, y: 2, width: 14, height: 14), xRadius: 4, yRadius: 4).fill()
        NSColor.white.setFill()
        NSBezierPath(roundedRect: NSRect(x: 6.9, y: 4.8, width: 4.2, height: 5.2), xRadius: 1.2, yRadius: 1.2).fill()
        NSBezierPath(ovalIn: NSRect(x: 7.2, y: 9.2, width: 3.6, height: 4.2)).fill()
        image.unlockFocus()
        image.isTemplate = true
        return image
    }
}
