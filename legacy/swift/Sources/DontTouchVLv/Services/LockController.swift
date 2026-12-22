import AppKit
import Combine

enum LockStartResult {
    case locked
    case accessibilityRequired
}

@MainActor
final class LockController: ObservableObject {
    @Published private(set) var isLocked = false
    var onStateChange: (() -> Void)?

    private let settings: SettingsStore
    private let activityStore: ActivityStore
    private let notificationPresenter: UnlockNotificationPresenter
    private let soundController: SoundController
    private var eventTap: CFMachPort?
    private var eventTapSource: CFRunLoopSource?
    private var typedPasscode = ""

    init(settings: SettingsStore, soundController: SoundController, activityStore: ActivityStore) {
        self.settings = settings
        self.soundController = soundController
        self.activityStore = activityStore
        notificationPresenter = UnlockNotificationPresenter(settings: settings)
    }

    func startLocking() -> LockStartResult {
        guard !isLocked else { return .locked }
        guard AccessibilityPermission.isTrusted, installEventTap() else {
            return .accessibilityRequired
        }

        typedPasscode = ""
        isLocked = true
        activityStore.beginSession()
        onStateChange?()
        soundController.play(settings.lockSound)
        return .locked
    }

    func stopLocking() {
        guard isLocked || eventTap != nil else { return }
        activityStore.finishSession(with: .lockStopped)
        stopLocking(finalizeActivity: false)
    }

    private func stopLocking(finalizeActivity: Bool) {
        if finalizeActivity {
            activityStore.finishSession(with: .lockStopped)
        }
        removeEventTap()
        isLocked = false
        typedPasscode = ""
        onStateChange?()
    }

    private func unlock() {
        activityStore.removeRecentKeyEntries(count: settings.passcode.count)
        activityStore.finishSession(with: .unlockAccepted)
        stopLocking(finalizeActivity: false)
        soundController.play(settings.unlockSound)
        notificationPresenter.show()
    }

    private func installEventTap() -> Bool {
        let eventTypes: [CGEventType] = [
            .keyDown, .keyUp, .flagsChanged,
            .leftMouseDown, .leftMouseUp, .rightMouseDown, .rightMouseUp,
            .otherMouseDown, .otherMouseUp, .mouseMoved,
            .leftMouseDragged, .rightMouseDragged, .otherMouseDragged,
            .scrollWheel, .tabletPointer, .tabletProximity
        ]
        let mask = eventTypes.reduce(CGEventMask(0)) { partialResult, type in
            partialResult | (CGEventMask(1) << CGEventMask(type.rawValue))
        }
        let callback: CGEventTapCallBack = { _, type, event, userInfo in
            guard let userInfo else { return Unmanaged.passUnretained(event) }
            let controller = Unmanaged<LockController>.fromOpaque(userInfo).takeUnretainedValue()
            return controller.handleEvent(type: type, event: event)
        }

        guard let tap = CGEvent.tapCreate(
            tap: .cgSessionEventTap,
            place: .headInsertEventTap,
            options: .defaultTap,
            eventsOfInterest: mask,
            callback: callback,
            userInfo: Unmanaged.passUnretained(self).toOpaque()
        ) else {
            return false
        }

        let source = CFMachPortCreateRunLoopSource(kCFAllocatorDefault, tap, 0)
        eventTap = tap
        eventTapSource = source
        CFRunLoopAddSource(CFRunLoopGetMain(), source, .commonModes)
        CGEvent.tapEnable(tap: tap, enable: true)
        return true
    }

    private func removeEventTap() {
        guard let tap = eventTap else { return }
        CGEvent.tapEnable(tap: tap, enable: false)
        if let eventTapSource {
            CFRunLoopRemoveSource(CFRunLoopGetMain(), eventTapSource, .commonModes)
        }
        eventTap = nil
        eventTapSource = nil
    }

    nonisolated private func handleEvent(type: CGEventType, event: CGEvent) -> Unmanaged<CGEvent>? {
        if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
            Task { @MainActor [weak self] in
                self?.reenableEventTap()
            }
            return Unmanaged.passUnretained(event)
        }

        if type == .keyDown {
            let key = KeyCodeTranslator.description(for: event)
            let character = KeyCodeTranslator.character(for: event)
            DispatchQueue.main.async { [weak self] in
                self?.recordKey(key, character: character)
            }
        } else if let kind = ActivityEventKind(eventType: type, event: event) {
            DispatchQueue.main.async { [weak self] in
                self?.activityStore.record(kind: kind)
            }
        }
        return nil
    }

    private func recordKey(_ key: String, character: Character?) {
        guard isLocked else { return }
        activityStore.record(kind: .key, detail: key)
        if let character {
            accept(character: character)
        }
    }

    private func reenableEventTap() {
        if let eventTap {
            CGEvent.tapEnable(tap: eventTap, enable: true)
        }
    }

    private func accept(character: Character) {
        guard isLocked else { return }
        let passcode = settings.passcode
        typedPasscode.append(character)
        while !passcode.hasPrefix(typedPasscode), !typedPasscode.isEmpty {
            typedPasscode.removeFirst()
        }
        if typedPasscode == passcode {
            unlock()
        }
    }
}

private enum KeyCodeTranslator {
    private static let characters: [Int64: Character] = [
        0: "a", 1: "s", 2: "d", 3: "f", 4: "h", 5: "g", 6: "z", 7: "x", 8: "c", 9: "v",
        11: "b", 12: "q", 13: "w", 14: "e", 15: "r", 16: "y", 17: "t", 18: "1", 19: "2",
        20: "3", 21: "4", 22: "6", 23: "5", 24: "=", 25: "9", 26: "7", 27: "-", 28: "8",
        29: "0", 31: "o", 32: "u", 34: "i", 35: "p", 37: "l", 38: "j", 40: "k", 45: "n", 46: "m"
    ]
    private static let keyNames: [Int64: String] = [
        36: "Return", 48: "Tab", 49: "Space", 51: "Delete", 53: "Escape",
        71: "Clear", 76: "Enter", 114: "Help", 115: "Home", 116: "Page Up",
        117: "Forward Delete", 119: "End", 121: "Page Down", 122: "F1", 120: "F2",
        99: "F3", 118: "F4", 96: "F5", 97: "F6", 98: "F7", 100: "F8", 101: "F9",
        109: "F10", 103: "F11", 111: "F12", 123: "Left Arrow", 124: "Right Arrow",
        125: "Down Arrow", 126: "Up Arrow"
    ]

    static func character(for event: CGEvent) -> Character? {
        characters[event.getIntegerValueField(.keyboardEventKeycode)]
    }

    static func description(for event: CGEvent) -> String {
        let keyCode = event.getIntegerValueField(.keyboardEventKeycode)
        let key = characters[keyCode].map(String.init) ?? keyNames[keyCode] ?? "Key \(keyCode)"
        let flags = event.flags
        let modifiers = [
            flags.contains(.maskControl) ? "⌃" : nil,
            flags.contains(.maskAlternate) ? "⌥" : nil,
            flags.contains(.maskShift) ? "⇧" : nil,
            flags.contains(.maskCommand) ? "⌘" : nil,
            flags.contains(.maskSecondaryFn) ? "fn" : nil
        ].compactMap { $0 }.joined()
        return modifiers + key.uppercased()
    }
}

private extension ActivityEventKind {
    init?(eventType: CGEventType, event: CGEvent) {
        switch eventType {
        case .leftMouseDown: self = .primaryClick
        case .rightMouseDown: self = .secondaryClick
        case .otherMouseDown: self = .otherClick
        case .scrollWheel:
            self = event.getIntegerValueField(.scrollWheelEventDeltaAxis1) >= 0 ? .scrollUp : .scrollDown
        default: return nil
        }
    }
}
