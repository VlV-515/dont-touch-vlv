import AppKit
import SwiftUI

@MainActor
final class PreferencesWindowController: NSWindowController {
    private let settings: SettingsStore
    private let lockController: LockController
    private let presentation = PreferencesPresentation()

    init(settings: SettingsStore, lockController: LockController) {
        self.settings = settings
        self.lockController = lockController
        let rootView = PreferencesView(settings: settings, lockController: lockController, presentation: presentation)
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 610, height: 570),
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
                case .general: GeneralPane(settings: settings)
                case .security: SecurityPane(settings: settings, lockController: lockController)
                case .about: AboutPane(settings: settings)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
        .frame(width: 610, height: 570)
    }
}

private struct GeneralPane: View {
    @ObservedObject var settings: SettingsStore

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
            }

            Section(settings.t(.menuBarIcon)) {
                Picker(settings.t(.menuBarIcon), selection: $settings.menuBarIconPair) {
                    ForEach(MenuBarIconPair.allCases) { pair in
                        Label(settings.title(for: pair), systemImage: pair.symbolName(isLocked: pair == .lock))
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
    @State private var editedPasscode = ""
    @State private var validationMessage: String?

    var body: some View {
        Form {
            Section(settings.t(.passcode)) {
                SecureField(settings.t(.passcode), text: $editedPasscode)
                    .textFieldStyle(.roundedBorder)
                    .onAppear { editedPasscode = settings.passcode }
                Text(settings.t(.passcodeHelp))
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                HStack {
                    Button(settings.t(.savePasscode)) {
                        if settings.updatePasscode(editedPasscode) {
                            editedPasscode = settings.passcode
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
