import AppKit

enum AppBranding {
    static let displayName = "Dont Touch vlv"
    static let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "1.1.1"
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

    static func menuBarIcon(pair: MenuBarIconPair, isLocked: Bool) -> NSImage? {
        NSImage(systemSymbolName: pair.symbolName(isLocked: isLocked), accessibilityDescription: nil)
    }
}
