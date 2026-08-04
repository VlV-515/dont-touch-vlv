import Combine
import ServiceManagement

@MainActor
final class LoginItemController: ObservableObject {
    @Published private(set) var isEnabled: Bool
    @Published private(set) var hasError = false

    private let settings: SettingsStore

    init(settings: SettingsStore) {
        self.settings = settings
        isEnabled = SMAppService.mainApp.status == .enabled
    }

    func synchronizeWithSettings() {
        setEnabled(settings.launchAtLogin)
    }

    func setEnabled(_ enabled: Bool) {
        hasError = false
        do {
            if enabled {
                try SMAppService.mainApp.register()
            } else {
                try SMAppService.mainApp.unregister()
            }
            isEnabled = enabled
            settings.launchAtLogin = enabled
        } catch {
            isEnabled = SMAppService.mainApp.status == .enabled
            hasError = true
        }
    }
}
