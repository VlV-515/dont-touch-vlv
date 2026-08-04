import AppKit
import SwiftUI

@MainActor
final class PreferencesWindowController: NSWindowController {
    private let settings: SettingsStore
    private let lockController: LockController
    private let loginItemController: LoginItemController
    private let presentation = PreferencesPresentation()

    init(settings: SettingsStore, lockController: LockController, loginItemController: LoginItemController) {
        self.settings = settings
        self.lockController = lockController
        self.loginItemController = loginItemController
        let rootView = PreferencesView(settings: settings, lockController: lockController, loginItemController: loginItemController, presentation: presentation)
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 650, height: 650),
            styleMask: [.titled, .closable, .miniaturizable],
            backing: .buffered,
            defer: false
        )
        window.contentView = NSHostingView(rootView: rootView)
        window.title = settings.t(.preferences)
        window.center()
        super.init(window: window)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    func show(tab: PreferencesTab? = nil) {
        if let tab { presentation.selectedTab = tab }
        window?.title = settings.t(.preferences)
        window?.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }
}

enum PreferencesTab: String, CaseIterable, Identifiable {
    case general, security, about
    var id: String { rawValue }
}

@MainActor
final class PreferencesPresentation: ObservableObject {
    @Published var selectedTab: PreferencesTab = .general
}

private struct PreferencesView: View {
    @ObservedObject var settings: SettingsStore
    @ObservedObject var lockController: LockController
    @ObservedObject var loginItemController: LoginItemController
    @ObservedObject var presentation: PreferencesPresentation

    var body: some View {
        VStack(spacing: 0) {
            Picker("", selection: $presentation.selectedTab) {
                Label(settings.t(.general), systemImage: "gearshape").tag(PreferencesTab.general)
                Label(settings.t(.security), systemImage: "lock.shield").tag(PreferencesTab.security)
                Label(settings.t(.about), systemImage: "info.circle").tag(PreferencesTab.about)
            }
            .pickerStyle(.segmented)
            .padding(18)

            Divider()

            Group {
                switch presentation.selectedTab {
                case .general: GeneralPane(settings: settings, loginItemController: loginItemController)
                case .security: SecurityPane(settings: settings, lockController: lockController)
                case .about: AboutPane(settings: settings)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
        .frame(width: 650, height: 650)
    }
}

private struct GeneralPane: View {
    @ObservedObject var settings: SettingsStore
    @ObservedObject var loginItemController: LoginItemController

    var body: some View {
        Form {
            Section(settings.t(.language)) {
                Picker(settings.t(.language), selection: $settings.language) {
                    ForEach(AppLanguage.allCases) { language in
                        Text(language.pickerTitle).tag(language)
                    }
                }
                .labelsHidden()
            }

            Section(settings.t(.application)) {
                Toggle(settings.t(.showPreferencesOnLaunch), isOn: $settings.showPreferencesOnLaunch)
                Toggle(settings.t(.startAtLogin), isOn: Binding(
                    get: { loginItemController.isEnabled },
                    set: { loginItemController.setEnabled($0) }
                ))
                if loginItemController.hasError {
                    Text(settings.t(.loginItemError))
                        .font(.footnote)
                        .foregroundStyle(.red)
                }
                Toggle(settings.t(.keepMacAwake), isOn: $settings.keepMacAwake)
                Text(settings.t(.keepMacAwakeDetail))
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            Section(settings.t(.menuBarIcon)) {
                Picker(settings.t(.menuBarIcon), selection: $settings.menuBarIconPair) {
                    ForEach(MenuBarIconPair.allCases) { pair in
                        Label(settings.title(for: pair), systemImage: pair.symbolName(isLocked: pair == .eye))
                            .tag(pair)
                    }
                }
                .labelsHidden()
            }

            Section(settings.t(.accessibility)) {
                HStack {
                    Image(systemName: AccessibilityPermission.isTrusted ? "checkmark.circle.fill" : "exclamationmark.triangle.fill")
                        .foregroundStyle(AccessibilityPermission.isTrusted ? .green : .orange)
                    Text(settings.t(AccessibilityPermission.isTrusted ? .accessibilityReady : .accessibilityMissing))
                    Spacer()
                    Button(settings.t(.requestAccessibility)) {
                        AccessibilityPermission.request()
                    }
                }
            }

            Section(settings.t(.privacy)) {
                Text(settings.t(.privacyDetail))
                    .foregroundStyle(.secondary)
            }
        }
        .formStyle(.grouped)
        .padding(16)
    }
}

private struct SecurityPane: View {
    @ObservedObject var settings: SettingsStore
    @ObservedObject var lockController: LockController
    @State private var newPasscode = ""
    @State private var confirmedPasscode = ""
    @State private var validationMessage: String?

    var body: some View {
        Form {
            Section(settings.t(.passcode)) {
                SecureField(settings.t(.newPasscode), text: $newPasscode)
                    .textFieldStyle(.roundedBorder)
                SecureField(settings.t(.confirmPasscode), text: $confirmedPasscode)
                    .textFieldStyle(.roundedBorder)
                Text(settings.t(.passcodeHelp))
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                HStack {
                    Button(settings.t(.savePasscode)) {
                        if newPasscode != confirmedPasscode {
                            validationMessage = settings.t(.passcodeMismatch)
                        } else if settings.updatePasscode(newPasscode) {
                            newPasscode = ""
                            confirmedPasscode = ""
                            validationMessage = settings.t(.passcodeSaved)
                        } else {
                            validationMessage = settings.t(.passcodeInvalid)
                        }
                    }
                    if let validationMessage {
                        Text(validationMessage)
                            .font(.footnote)
                            .foregroundStyle(validationMessage == settings.t(.passcodeSaved) ? .green : .red)
                    }
                }
            }

            Section(settings.t(.globalHotKey)) {
                HStack(spacing: 10) {
                    ShortcutRecorder(
                        shortcut: settings.globalHotKey,
                        placeholder: settings.t(.recordShortcut),
                        onChange: { settings.globalHotKey = $0 }
                    )
                    .frame(width: 180, height: 30)
                    Button(settings.t(.clearShortcut)) {
                        settings.globalHotKey = nil
                    }
                    Button(settings.t(.restoreDefaultShortcut)) {
                        settings.globalHotKey = .defaultLock
                    }
                }
                Text(settings.t(.recordShortcut))
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            Section(settings.t(.automaticIdleLock)) {
                Toggle(settings.t(.automaticIdleLock), isOn: $settings.idleLockEnabled)
                HStack {
                    Text(settings.t(.lockAfterMinutes))
                    Picker(settings.t(.minutes), selection: $settings.idleLockMinutes) {
                        ForEach(1...60, id: \.self) { minute in
                            Text("\(minute)").tag(minute)
                        }
                    }
                    .frame(width: 80)
                    Text(settings.t(.minutes))
                }
                .disabled(!settings.idleLockEnabled)
            }

            Section(settings.t(.sounds)) {
                Picker(settings.t(.lockSound), selection: $settings.lockSound) {
                    ForEach(AppSound.allCases) { sound in
                        Text(settings.title(for: sound)).tag(sound)
                    }
                }
                Picker(settings.t(.unlockSound), selection: $settings.unlockSound) {
                    ForEach(AppSound.allCases) { sound in
                        Text(settings.title(for: sound)).tag(sound)
                    }
                }
            }

            Section {
                Button(settings.t(.lockNow)) {
                    _ = lockController.startLocking()
                }
                .buttonStyle(.borderedProminent)
                .controlSize(.large)
                .disabled(lockController.isLocked)
            }

            Section(settings.t(.useCase)) {
                Text(settings.t(.useCaseDetail))
                    .foregroundStyle(.secondary)
            }
        }
        .formStyle(.grouped)
        .padding(16)
    }
}

private extension SettingsStore {
    func title(for sound: AppSound) -> String {
        switch sound {
        case .none: t(.soundNone)
        case .softChime: t(.soundSoftChime)
        case .alert: t(.soundAlert)
        }
    }
}

private struct AboutPane: View {
    @ObservedObject var settings: SettingsStore

    var body: some View {
        VStack(spacing: 0) {
            Spacer(minLength: 26)
            Image(nsImage: AppBranding.applicationIcon())
                .resizable()
                .interpolation(.high)
                .frame(width: 92, height: 92)

            Text(AppBranding.displayName)
                .font(.system(size: 25, weight: .semibold))
                .padding(.top, 12)
            Text("\(settings.t(.version)) \(AppBranding.version)")
                .foregroundStyle(.secondary)
                .padding(.top, 3)

            Divider().frame(maxWidth: 390).padding(.vertical, 22)
            Text(settings.t(.createdBy)).foregroundStyle(.secondary)
            HStack(spacing: 10) {
                AboutLink(title: settings.t(.githubProfile), systemImage: "person.crop.circle", url: AppBranding.developerURL)
                AboutLink(title: settings.t(.projectOnGitHub), systemImage: "chevron.left.forwardslash.chevron.right", url: AppBranding.projectURL)
                AboutLink(title: settings.t(.sourceForge), systemImage: "shippingbox", url: AppBranding.sourceForgeURL)
                AboutLink(title: settings.t(.mitLicense), systemImage: "doc.text", url: AppBranding.licenseURL)
            }
            .padding(.top, 12)
            Spacer()
            Text(settings.t(.copyright))
                .font(.footnote)
                .foregroundStyle(.secondary)
                .padding(.bottom, 22)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .padding(.horizontal, 18)
    }
}

private struct AboutLink: View {
    let title: String
    let systemImage: String
    let url: URL

    var body: some View {
        Link(destination: url) {
            Label(title, systemImage: systemImage)
        }
        .buttonStyle(.bordered)
    }
}
