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
    private let notificationPresenter: UnlockNotificationPresenter
    private let soundController: SoundController
    private var eventTap: CFMachPort?
    private var eventTapSource: CFRunLoopSource?
    private var typedPasscode = ""

    init(settings: SettingsStore, soundController: SoundController) {
        self.settings = settings
        self.soundController = soundController
        notificationPresenter = UnlockNotificationPresenter(settings: settings)
    }

    func startLocking() -> LockStartResult {
        guard !isLocked else { return .locked }
        guard AccessibilityPermission.isTrusted, installEventTap() else {
            return .accessibilityRequired
        }

        typedPasscode = ""
        isLocked = true
        onStateChange?()
        soundController.play(settings.lockSound)
        return .locked
    }

    func stopLocking() {
        guard isLocked || eventTap != nil else { return }
        removeEventTap()
        isLocked = false
        typedPasscode = ""
        onStateChange?()
    }

    private func unlock() {
        stopLocking()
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

        if type == .keyDown, let character = KeyCodeTranslator.character(for: event) {
            DispatchQueue.main.async { [weak self] in
                self?.accept(character: character)
            }
        }
        return nil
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

    static func character(for event: CGEvent) -> Character? {
        characters[event.getIntegerValueField(.keyboardEventKeycode)]
    }
}
