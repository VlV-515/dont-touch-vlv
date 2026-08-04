import AppKit

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let settings = SettingsStore()
    private lazy var lockController = LockController(settings: settings)
    private var statusItem: NSStatusItem?
    private var preferencesWindowController: PreferencesWindowController?

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.accessory)
        settings.onChange = { [weak self] in
            self?.configureStatusItem()
        }
        lockController.onStateChange = { [weak self] in
            self?.configureStatusItem()
        }
        configureStatusItem()

        if settings.showPreferencesOnLaunch {
            showPreferences()
        }
    }

    func applicationWillTerminate(_ notification: Notification) {
        lockController.stopLocking()
    }

    private func configureStatusItem() {
        if statusItem == nil {
            statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        }

        let isLocked = lockController.isLocked
        statusItem?.button?.image = AppBranding.menuBarIcon(pair: settings.menuBarIconPair, isLocked: isLocked)
        statusItem?.button?.image?.accessibilityDescription = settings.t(isLocked ? .locked : .unlocked)
        statusItem?.button?.toolTip = AppBranding.displayName
        statusItem?.menu = makeMenu()
    }

    private func makeMenu() -> NSMenu {
        let menu = NSMenu()
        let isLocked = lockController.isLocked

        let stateItem = NSMenuItem(
            title: settings.t(isLocked ? .locked : .readyToLock),
            action: nil,
            keyEquivalent: ""
        )
        stateItem.isEnabled = false
        menu.addItem(stateItem)

        let lockItem = NSMenuItem(
            title: settings.t(.lockNow),
            action: #selector(lockNow),
            keyEquivalent: ""
        )
        lockItem.target = self
        lockItem.isEnabled = !isLocked
        menu.addItem(lockItem)

        menu.addItem(.separator())

        let preferencesItem = NSMenuItem(
            title: settings.t(.preferences),
            action: #selector(showPreferencesFromMenu),
            keyEquivalent: ","
        )
        preferencesItem.target = self
        preferencesItem.isEnabled = !isLocked
        menu.addItem(preferencesItem)

        let aboutItem = NSMenuItem(
            title: settings.t(.aboutDontTouch),
            action: #selector(showAboutFromMenu),
            keyEquivalent: ""
        )
        aboutItem.target = self
        aboutItem.isEnabled = !isLocked
        menu.addItem(aboutItem)

        menu.addItem(.separator())

        let quitItem = NSMenuItem(title: settings.t(.quit), action: #selector(quit), keyEquivalent: "q")
        quitItem.target = self
        quitItem.isEnabled = !isLocked
        menu.addItem(quitItem)
        return menu
    }

    @objc private func lockNow() {
        switch lockController.startLocking() {
        case .locked:
            preferencesWindowController?.close()
        case .accessibilityRequired:
            showPreferences()
        }
    }

    @objc private func showPreferencesFromMenu() {
        showPreferences()
    }

    @objc private func showAboutFromMenu() {
        showPreferences(tab: .about)
    }

    @objc private func quit() {
        NSApp.terminate(nil)
    }

    private func showPreferences(tab: PreferencesTab? = nil) {
        if preferencesWindowController == nil {
            preferencesWindowController = PreferencesWindowController(settings: settings, lockController: lockController)
        }
        preferencesWindowController?.show(tab: tab)
    }
}
