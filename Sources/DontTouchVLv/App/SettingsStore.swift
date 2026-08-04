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

@MainActor
final class SettingsStore: ObservableObject {
    private enum Key {
        static let passcode = "passcode"
        static let language = "language"
        static let showPreferencesOnLaunch = "showPreferencesOnLaunch"
    }

    @Published var language: AppLanguage {
        didSet { UserDefaults.standard.set(language.rawValue, forKey: Key.language) }
    }
    @Published var showPreferencesOnLaunch: Bool {
        didSet { UserDefaults.standard.set(showPreferencesOnLaunch, forKey: Key.showPreferencesOnLaunch) }
    }
    @Published private(set) var passcode: String

    init(defaults: UserDefaults = .standard) {
        language = AppLanguage(rawValue: defaults.string(forKey: Key.language) ?? "en") ?? .english
        showPreferencesOnLaunch = defaults.object(forKey: Key.showPreferencesOnLaunch) as? Bool ?? true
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
