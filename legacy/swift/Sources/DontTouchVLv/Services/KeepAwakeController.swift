import IOKit.pwr_mgt

@MainActor
final class KeepAwakeController {
    private var systemAssertionID: IOPMAssertionID = 0
    private var displayAssertionID: IOPMAssertionID = 0
    private(set) var isEnabled = false

    func setEnabled(_ enabled: Bool) {
        guard enabled != isEnabled else { return }
        if enabled {
            let reason = "Dont Touch vlv is running" as CFString
            let systemResult = IOPMAssertionCreateWithName(
                kIOPMAssertionTypePreventUserIdleSystemSleep as CFString,
                IOPMAssertionLevel(kIOPMAssertionLevelOn),
                reason,
                &systemAssertionID
            )
            let displayResult = IOPMAssertionCreateWithName(
                kIOPMAssertionTypePreventUserIdleDisplaySleep as CFString,
                IOPMAssertionLevel(kIOPMAssertionLevelOn),
                reason,
                &displayAssertionID
            )
            isEnabled = systemResult == kIOReturnSuccess && displayResult == kIOReturnSuccess
            if !isEnabled {
                releaseAssertions()
            }
        } else {
            releaseAssertions()
            isEnabled = false
        }
    }

    func releaseAssertions() {
        if systemAssertionID != 0 {
            IOPMAssertionRelease(systemAssertionID)
            systemAssertionID = 0
        }
        if displayAssertionID != 0 {
            IOPMAssertionRelease(displayAssertionID)
            displayAssertionID = 0
        }
    }

    deinit {
        if systemAssertionID != 0 {
            IOPMAssertionRelease(systemAssertionID)
        }
        if displayAssertionID != 0 {
            IOPMAssertionRelease(displayAssertionID)
        }
    }
}
