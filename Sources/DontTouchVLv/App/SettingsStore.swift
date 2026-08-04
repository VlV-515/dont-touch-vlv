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
    @Published private(set) var passcode: String
    var onChange: (() -> Void)?

    init(defaults: UserDefaults = .standard) {
        language = AppLanguage(rawValue: defaults.string(forKey: Key.language) ?? "en") ?? .english
        showPreferencesOnLaunch = defaults.object(forKey: Key.showPreferencesOnLaunch) as? Bool ?? true
        menuBarIconPair = MenuBarIconPair(rawValue: defaults.string(forKey: Key.menuBarIconPair) ?? "eye") ?? .eye
        passcode = Self.sanitize(defaults.string(forKey: Key.passcode) ?? "vlv")
        if passcode.isEmpty {
            passcode = "vlv"
        }
    }

    @discardableResult
    func updatePasscode(_ value: String) -> Bool {
        let cleaned = Self.sanitize(value)
        guard cleaned.count >= 3 else { return false }
        passcode = cleaned
        UserDefaults.standard.set(cleaned, forKey: Key.passcode)
        return true
    }

    static func sanitize(_ value: String) -> String {
        String(value.lowercased().unicodeScalars.filter {
            CharacterSet.lowercaseLetters.union(.decimalDigits).contains($0)
        })
    }
}
