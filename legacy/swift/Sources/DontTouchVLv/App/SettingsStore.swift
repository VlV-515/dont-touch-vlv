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
        static let scheduleEnabled = "scheduleEnabled"
        static let scheduleDays = "scheduleDays"
        static let scheduleStartMinutes = "scheduleStartMinutes"
        static let scheduleEndMinutes = "scheduleEndMinutes"
    }

    /// Calendar weekday numbers (1 = Sunday ... 7 = Saturday), Monday through Friday.
    static let defaultScheduleDays: Set<Int> = [2, 3, 4, 5, 6]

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
    @Published var scheduleEnabled: Bool {
        didSet {
            UserDefaults.standard.set(scheduleEnabled, forKey: Key.scheduleEnabled)
            onChange?()
        }
    }
    @Published var scheduleDays: Set<Int> {
        didSet {
            UserDefaults.standard.set(scheduleDays.sorted(), forKey: Key.scheduleDays)
            onChange?()
        }
    }
    @Published var scheduleStartMinutes: Int {
        didSet {
            let bounded = Self.boundedDayMinutes(scheduleStartMinutes)
            if scheduleStartMinutes != bounded {
                scheduleStartMinutes = bounded
                return
            }
            UserDefaults.standard.set(scheduleStartMinutes, forKey: Key.scheduleStartMinutes)
            onChange?()
        }
    }
    @Published var scheduleEndMinutes: Int {
        didSet {
            let bounded = Self.boundedDayMinutes(scheduleEndMinutes)
            if scheduleEndMinutes != bounded {
                scheduleEndMinutes = bounded
                return
            }
            UserDefaults.standard.set(scheduleEndMinutes, forKey: Key.scheduleEndMinutes)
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
        scheduleEnabled = defaults.object(forKey: Key.scheduleEnabled) as? Bool ?? false
        scheduleDays = (defaults.array(forKey: Key.scheduleDays) as? [Int]).map { Set($0.filter { (1...7).contains($0) }) } ?? Self.defaultScheduleDays
        scheduleStartMinutes = Self.boundedDayMinutes(defaults.object(forKey: Key.scheduleStartMinutes) as? Int ?? 8 * 60)
        scheduleEndMinutes = Self.boundedDayMinutes(defaults.object(forKey: Key.scheduleEndMinutes) as? Int ?? 20 * 60)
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

    /// True when automatic locking is allowed at `date`. Always true while the schedule is off.
    /// A window whose end is earlier than its start (e.g. 22:00-06:00) belongs to the day it starts on.
    func isWithinSchedule(at date: Date = Date(), calendar: Calendar = .current) -> Bool {
        guard scheduleEnabled else { return true }
        let parts = calendar.dateComponents([.weekday, .hour, .minute], from: date)
        guard let weekday = parts.weekday, let hour = parts.hour, let minute = parts.minute else { return true }
        let now = hour * 60 + minute
        let start = scheduleStartMinutes
        let end = scheduleEndMinutes
        let yesterday = weekday == 1 ? 7 : weekday - 1

        if start == end { return scheduleDays.contains(weekday) }
        if start < end {
            return scheduleDays.contains(weekday) && now >= start && now < end
        }
        return (scheduleDays.contains(weekday) && now >= start)
            || (scheduleDays.contains(yesterday) && now < end)
    }

    /// Next moment the schedule flips between inside and outside, scanning up to 8 days ahead at minute resolution.
    func nextScheduleTransition(after date: Date = Date(), calendar: Calendar = .current) -> Date? {
        guard scheduleEnabled else { return nil }
        let current = isWithinSchedule(at: date, calendar: calendar)
        guard let minuteStart = calendar.dateInterval(of: .minute, for: date)?.start else { return nil }
        for offset in 1...(8 * 24 * 60) {
            guard let candidate = calendar.date(byAdding: .minute, value: offset, to: minuteStart) else { return nil }
            if isWithinSchedule(at: candidate, calendar: calendar) != current {
                return candidate
            }
        }
        return nil
    }

    private static func boundedDayMinutes(_ value: Int) -> Int {
        min(max(value, 0), 24 * 60 - 1)
    }

    private static func boundedIdleMinutes(_ value: Int) -> Int {
        min(max(value, 1), 60)
    }
}
