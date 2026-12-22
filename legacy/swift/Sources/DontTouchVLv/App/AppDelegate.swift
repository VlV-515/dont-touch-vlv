import AppKit

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let settings = SettingsStore()
    private let soundController = SoundController()
    private let activityStore = ActivityStore()
    private lazy var lockController = LockController(settings: settings, soundController: soundController, activityStore: activityStore)
    private lazy var loginItemController = LoginItemController(settings: settings)
    private let globalHotKeyController = GlobalHotKeyController()
    private lazy var idleLockMonitor = IdleLockMonitor(settings: settings)
    private let keepAwakeController = KeepAwakeController()
    private var statusItem: NSStatusItem?
    private var preferencesWindowController: PreferencesWindowController?
    private var scheduleMenuItem: NSMenuItem?
    private var scheduleTimer: Timer?

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.accessory)
        settings.onChange = { [weak self] in self?.settingsDidChange() }
        lockController.onStateChange = { [weak self] in
            self?.lockStateDidChange()
        }
        globalHotKeyController.onActivate = { [weak self] in self?.lockFromAutomation() }
        idleLockMonitor.onTimeout = { [weak self] in self?.lockFromAutomation() }
        loginItemController.synchronizeWithSettings()
        refreshServices()
        configureStatusItem()
        startScheduleTimer()

        if settings.showPreferencesOnLaunch {
            showPreferences()
        }
    }

    func applicationWillTerminate(_ notification: Notification) {
        globalHotKeyController.unregister()
        idleLockMonitor.stop()
        scheduleTimer?.invalidate()
        keepAwakeController.releaseAssertions()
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

        let item = NSMenuItem(title: settings.scheduleMenuTitle(), action: nil, keyEquivalent: "")
        item.isEnabled = false
        menu.addItem(item)
        scheduleMenuItem = item
        menu.delegate = self

        let hotKey = settings.globalHotKey?.displayString ?? ""
        let lockTitle = hotKey.count <= 8 && !hotKey.isEmpty ? "\(settings.t(.lockNow)) (\(hotKey))" : settings.t(.lockNow)
        let lockItem = NSMenuItem(
            title: lockTitle,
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
        startLocking()
    }

    private func lockFromAutomation() {
        guard !lockController.isLocked else { return }
        startLocking()
    }

    private func startLocking() {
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
            preferencesWindowController = PreferencesWindowController(
                settings: settings,
                lockController: lockController,
                loginItemController: loginItemController,
                soundController: soundController,
                activityStore: activityStore
            )
        }
        preferencesWindowController?.show(tab: tab)
    }

    private func settingsDidChange() {
        refreshServices()
        configureStatusItem()
    }

    private func lockStateDidChange() {
        refreshServices()
        configureStatusItem()
    }

    private func refreshServices() {
        globalHotKeyController.register(lockController.isLocked ? nil : settings.globalHotKey)
        idleLockMonitor.update(isLocked: lockController.isLocked)
        keepAwakeController.setEnabled(settings.keepMacAwake && settings.isWithinSchedule())
    }

    /// Keep-awake follows the schedule, so re-evaluate it as time passes.
    private func startScheduleTimer() {
        scheduleTimer = Timer.scheduledTimer(withTimeInterval: 15, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self else { return }
                self.keepAwakeController.setEnabled(self.settings.keepMacAwake && self.settings.isWithinSchedule())
            }
        }
    }
}

extension AppDelegate: NSMenuDelegate {
    func menuNeedsUpdate(_ menu: NSMenu) {
        scheduleMenuItem?.title = settings.scheduleMenuTitle()
    }
}
