import AppKit
import Carbon
import SwiftUI

struct HotKeyShortcut: Codable, Equatable {
    let keyCode: UInt32
    let modifiers: UInt32

    static let defaultLock = HotKeyShortcut(keyCode: 37, modifiers: UInt32(optionKey | cmdKey))

    var displayString: String {
        var value = ""
        if modifiers & UInt32(controlKey) != 0 { value += "⌃" }
        if modifiers & UInt32(optionKey) != 0 { value += "⌥" }
        if modifiers & UInt32(shiftKey) != 0 { value += "⇧" }
        if modifiers & UInt32(cmdKey) != 0 { value += "⌘" }
        return value + Self.keyName(for: keyCode)
    }

    static func from(event: NSEvent) -> HotKeyShortcut? {
        let flags = event.modifierFlags.intersection(.deviceIndependentFlagsMask)
        var modifiers: UInt32 = 0
        if flags.contains(.control) { modifiers |= UInt32(controlKey) }
        if flags.contains(.option) { modifiers |= UInt32(optionKey) }
        if flags.contains(.shift) { modifiers |= UInt32(shiftKey) }
        if flags.contains(.command) { modifiers |= UInt32(cmdKey) }
        guard modifiers != 0 else { return nil }
        return HotKeyShortcut(keyCode: UInt32(event.keyCode), modifiers: modifiers)
    }

    private static func keyName(for keyCode: UInt32) -> String {
        let names: [UInt32: String] = [
            0: "A", 1: "S", 2: "D", 3: "F", 4: "H", 5: "G", 6: "Z", 7: "X", 8: "C", 9: "V",
            11: "B", 12: "Q", 13: "W", 14: "E", 15: "R", 16: "Y", 17: "T", 18: "1", 19: "2",
            20: "3", 21: "4", 22: "6", 23: "5", 24: "=", 25: "9", 26: "7", 27: "-", 28: "8",
            29: "0", 31: "O", 32: "U", 34: "I", 35: "P", 36: "↩", 37: "L", 38: "J", 40: "K",
            45: "N", 46: "M", 47: ".", 43: ",", 49: "Space"
        ]
        return names[keyCode] ?? "Key \(keyCode)"
    }
}

@MainActor
final class GlobalHotKeyController {
    var onActivate: (() -> Void)?

    private var hotKey: EventHotKeyRef?
    private var eventHandler: EventHandlerRef?

    init() {
        var eventType = EventTypeSpec(eventClass: OSType(kEventClassKeyboard), eventKind: UInt32(kEventHotKeyPressed))
        InstallEventHandler(
            GetEventDispatcherTarget(),
            { _, event, userData in
                guard let event, let userData else { return noErr }
                let controller = Unmanaged<GlobalHotKeyController>.fromOpaque(userData).takeUnretainedValue()
                return controller.handle(event: event)
            },
            1,
            &eventType,
            Unmanaged.passUnretained(self).toOpaque(),
            &eventHandler
        )
    }

    func register(_ shortcut: HotKeyShortcut?) {
        unregister()
        guard let shortcut else { return }
        let identifier = EventHotKeyID(signature: OSType(0x4454564C), id: 1)
        var newHotKey: EventHotKeyRef?
        let result = RegisterEventHotKey(
            shortcut.keyCode,
            shortcut.modifiers,
            identifier,
            GetEventDispatcherTarget(),
            0,
            &newHotKey
        )
        if result == noErr {
            hotKey = newHotKey
        }
    }

    func unregister() {
        if let hotKey {
            UnregisterEventHotKey(hotKey)
            self.hotKey = nil
        }
    }

    private func handle(event: EventRef) -> OSStatus {
        onActivate?()
        return noErr
    }

    deinit {
        if let hotKey {
            UnregisterEventHotKey(hotKey)
        }
        if let eventHandler {
            RemoveEventHandler(eventHandler)
        }
    }
}

struct ShortcutRecorder: NSViewRepresentable {
    let shortcut: HotKeyShortcut?
    let placeholder: String
    let onChange: (HotKeyShortcut) -> Void

    func makeNSView(context: Context) -> ShortcutRecorderView {
        let view = ShortcutRecorderView()
        view.placeholder = placeholder
        view.shortcut = shortcut
        view.onChange = onChange
        return view
    }

    func updateNSView(_ view: ShortcutRecorderView, context: Context) {
        view.placeholder = placeholder
        view.shortcut = shortcut
        view.onChange = onChange
    }
}

final class ShortcutRecorderView: NSView {
    var shortcut: HotKeyShortcut? { didSet { needsDisplay = true } }
    var placeholder = ""
    var onChange: ((HotKeyShortcut) -> Void)?

    override var acceptsFirstResponder: Bool { true }

    override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(self)
        needsDisplay = true
    }

    override func keyDown(with event: NSEvent) {
        if let shortcut = HotKeyShortcut.from(event: event) {
            self.shortcut = shortcut
            onChange?(shortcut)
        }
    }

    override func draw(_ dirtyRect: NSRect) {
        let radius = NSBezierPath(roundedRect: bounds, xRadius: 6, yRadius: 6)
        (window?.firstResponder === self ? NSColor.controlAccentColor : NSColor.controlBackgroundColor).setFill()
        radius.fill()
        NSColor.separatorColor.setStroke()
        radius.lineWidth = 1
        radius.stroke()

        let text = shortcut?.displayString ?? placeholder
        let attributes: [NSAttributedString.Key: Any] = [
            .font: NSFont.systemFont(ofSize: 13, weight: .medium),
            .foregroundColor: NSColor.labelColor
        ]
        let size = text.size(withAttributes: attributes)
        text.draw(at: NSPoint(x: 10, y: (bounds.height - size.height) / 2), withAttributes: attributes)
    }
}
