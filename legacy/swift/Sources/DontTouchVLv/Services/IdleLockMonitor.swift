import AppKit

@MainActor
final class IdleLockMonitor {
    var onTimeout: (() -> Void)?

    private let settings: SettingsStore
    private var timer: Timer?
    private var isLocked = false

    init(settings: SettingsStore) {
        self.settings = settings
    }

    func update(isLocked: Bool) {
        self.isLocked = isLocked
        if settings.idleLockEnabled && !isLocked {
            startIfNeeded()
        } else {
            stop()
        }
    }

    func stop() {
        timer?.invalidate()
        timer = nil
    }

    private func startIfNeeded() {
        guard timer == nil else { return }
        timer = Timer.scheduledTimer(withTimeInterval: 10, repeats: true) { [weak self] _ in
            Task { @MainActor [weak self] in
                self?.checkIdleTime()
            }
        }
        checkIdleTime()
    }

    private func checkIdleTime() {
        guard settings.idleLockEnabled, !isLocked, settings.isWithinSchedule() else { return }
        let seconds = CGEventSource.secondsSinceLastEventType(
            .combinedSessionState,
            eventType: CGEventType(rawValue: UInt32.max)!
        )
        if seconds >= Double(settings.idleLockMinutes * 60) {
            onTimeout?()
        }
    }
}
