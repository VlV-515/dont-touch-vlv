import Combine
import Foundation

enum AppLanguage: String, CaseIterable, Identifiable {
    case english = "en"
    case spanish = "es"

    var id: String { rawValue }

    var pickerTitle: String {
        switch self {
        case .english: "🇺🇸 English"
        case .spanish: "🇲🇽 Español"
        }
    }
}

enum MenuBarIconPair: String, CaseIterable, Identifiable {
    case eye
    case lock
    case keyboard
    case hand
    case power

    var id: String { rawValue }

    func symbolName(isLocked: Bool) -> String {
        switch self {
        case .eye: isLocked ? "eye" : "eye.slash"
        case .lock: isLocked ? "lock.fill" : "lock.open.fill"
        case .keyboard: isLocked ? "keyboard.fill" : "keyboard"
        case .hand: isLocked ? "hand.raised.fill" : "hand.raised"
        case .power: isLocked ? "power.circle.fill" : "power"
        }
    }
}

@MainActor
final class SettingsStore: ObservableObject {
    private enum Key {
        static let passcode = "passcode"
        static let language = "language"
        static let showPreferencesOnLaunch = "showPreferencesOnLaunch"
        static let menuBarIconPair = "menuBarIconPair"
        static let launchAtLogin = "launchAtLogin"
        static let keepMacAwake = "keepMacAwake"
        static let idleLockEnabled = "idleLockEnabled"
        static let idleLockMinutes = "idleLockMinutes"
        static let globalHotKey = "globalHotKey"
        static let lockSound = "lockSound"
        static let unlockSound = "unlockSound"
    }

    @Published var language: AppLanguage {
        didSet {
            UserDefaults.standard.set(language.rawValue, forKey: Key.language)
            onChange?()
        }
    }
    @Published var showPreferencesOnLaunch: Bool {
        didSet {
            UserDefaults.standard.set(showPreferencesOnLaunch, forKey: Key.showPreferencesOnLaunch)
            onChange?()
        }
    }
    @Published var menuBarIconPair: MenuBarIconPair {
        didSet {
            UserDefaults.standard.set(menuBarIconPair.rawValue, forKey: Key.menuBarIconPair)
            onChange?()
        }
    }
    @Published var launchAtLogin: Bool {
        didSet {
            UserDefaults.standard.set(launchAtLogin, forKey: Key.launchAtLogin)
            onChange?()
        }
    }
    @Published var keepMacAwake: Bool {
        didSet {
            UserDefaults.standard.set(keepMacAwake, forKey: Key.keepMacAwake)
            onChange?()
        }
    }
    @Published var idleLockEnabled: Bool {
        didSet {
            UserDefaults.standard.set(idleLockEnabled, forKey: Key.idleLockEnabled)
            onChange?()
        }
    }
    @Published var idleLockMinutes: Int {
        didSet {
            let bounded = Self.boundedIdleMinutes(idleLockMinutes)
            if idleLockMinutes != bounded {
                idleLockMinutes = bounded
                return
            }
            UserDefaults.standard.set(idleLockMinutes, forKey: Key.idleLockMinutes)
            onChange?()
        }
    }
    @Published var globalHotKey: HotKeyShortcut? {
        didSet {
            if let globalHotKey, let data = try? JSONEncoder().encode(globalHotKey) {
                UserDefaults.standard.set(data, forKey: Key.globalHotKey)
            } else {
                UserDefaults.standard.removeObject(forKey: Key.globalHotKey)
            }
            onChange?()
        }
    }
    @Published var lockSound: AppSound {
        didSet {
            UserDefaults.standard.set(lockSound.rawValue, forKey: Key.lockSound)
            onChange?()
        }
    }
    @Published var unlockSound: AppSound {
        didSet {
            UserDefaults.standard.set(unlockSound.rawValue, forKey: Key.unlockSound)
            onChange?()
        }
    }
    @Published private(set) var passcode: String
    var onChange: (() -> Void)?

    init(defaults: UserDefaults = .standard) {
        language = AppLanguage(rawValue: defaults.string(forKey: Key.language) ?? "en") ?? .english
        showPreferencesOnLaunch = defaults.object(forKey: Key.showPreferencesOnLaunch) as? Bool ?? true
        menuBarIconPair = MenuBarIconPair(rawValue: defaults.string(forKey: Key.menuBarIconPair) ?? "eye") ?? .eye
        launchAtLogin = defaults.object(forKey: Key.launchAtLogin) as? Bool ?? false
        keepMacAwake = defaults.object(forKey: Key.keepMacAwake) as? Bool ?? true
        idleLockEnabled = defaults.object(forKey: Key.idleLockEnabled) as? Bool ?? true
        idleLockMinutes = Self.boundedIdleMinutes(defaults.object(forKey: Key.idleLockMinutes) as? Int ?? 5)
        globalHotKey = defaults.data(forKey: Key.globalHotKey).flatMap { try? JSONDecoder().decode(HotKeyShortcut.self, from: $0) } ?? .defaultLock
        lockSound = AppSound(rawValue: defaults.string(forKey: Key.lockSound) ?? "none") ?? .none
        unlockSound = AppSound(rawValue: defaults.string(forKey: Key.unlockSound) ?? "none") ?? .none
        passcode = Self.sanitize(defaults.string(forKey: Key.passcode) ?? "vlv")
        if passcode.isEmpty {
            passcode = "vlv"
        }
    }

    @discardableResult
    func updatePasscode(_ value: String) -> Bool {
        guard Self.isValidPasscode(value) else { return false }
        let cleaned = Self.sanitize(value)
        passcode = cleaned
        UserDefaults.standard.set(cleaned, forKey: Key.passcode)
        return true
    }

    static func sanitize(_ value: String) -> String {
        String(value.lowercased().unicodeScalars.filter {
            CharacterSet.lowercaseLetters.union(.decimalDigits).contains($0)
        })
    }

    static func isValidPasscode(_ value: String) -> Bool {
        let cleaned = sanitize(value)
        return value.count == cleaned.count && cleaned.count >= 3 && cleaned.count <= 32
    }

    private static func boundedIdleMinutes(_ value: Int) -> Int {
        min(max(value, 1), 60)
    }
}
