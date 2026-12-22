import AppKit
import SwiftUI

@MainActor
final class PreferencesWindowController: NSWindowController {
    private let settings: SettingsStore
    private let lockController: LockController
    private let loginItemController: LoginItemController
    private let soundController: SoundController
    private let activityStore: ActivityStore
    private let presentation = PreferencesPresentation()

    init(
        settings: SettingsStore,
        lockController: LockController,
        loginItemController: LoginItemController,
        soundController: SoundController,
        activityStore: ActivityStore
    ) {
        self.settings = settings
        self.lockController = lockController
        self.loginItemController = loginItemController
        self.soundController = soundController
        self.activityStore = activityStore
        let rootView = PreferencesView(
            settings: settings,
            lockController: lockController,
            loginItemController: loginItemController,
            soundController: soundController,
            activityStore: activityStore,
            presentation: presentation
        )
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
    case general, security, schedule, activity, about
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
    let soundController: SoundController
    @ObservedObject var activityStore: ActivityStore
    @ObservedObject var presentation: PreferencesPresentation

    var body: some View {
        VStack(spacing: 0) {
            Picker("", selection: $presentation.selectedTab) {
                Label(settings.t(.general), systemImage: "gearshape").tag(PreferencesTab.general)
                Label(settings.t(.security), systemImage: "lock.shield").tag(PreferencesTab.security)
                Label(settings.t(.schedule), systemImage: "calendar.badge.clock").tag(PreferencesTab.schedule)
                Label(settings.t(.activity), systemImage: "list.bullet.rectangle").tag(PreferencesTab.activity)
                Label(settings.t(.about), systemImage: "info.circle").tag(PreferencesTab.about)
            }
            .pickerStyle(.segmented)
            .padding(18)

            Divider()

            Group {
                switch presentation.selectedTab {
                case .general: GeneralPane(settings: settings, loginItemController: loginItemController)
                case .security: SecurityPane(settings: settings, lockController: lockController, soundController: soundController)
                case .schedule: SchedulePane(settings: settings)
                case .activity: ActivityPane(settings: settings, activityStore: activityStore)
                case .about: AboutPane(settings: settings)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
        .frame(width: 650, height: 650)
    }
}

private struct SchedulePane: View {
    @ObservedObject var settings: SettingsStore

    /// Monday-first weekday numbers using Calendar's 1 = Sunday convention.
    private let orderedWeekdays = [2, 3, 4, 5, 6, 7, 1]

    var body: some View {
        Form {
            Section {
                Toggle(settings.t(.scheduleEnabled), isOn: $settings.scheduleEnabled)
                Text(settings.t(.scheduleDetail))
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            Section(settings.t(.scheduleDays)) {
                HStack(spacing: 8) {
                    ForEach(orderedWeekdays, id: \.self) { weekday in
                        Toggle(weekdayName(weekday), isOn: dayBinding(weekday))
                            .toggleStyle(.button)
                            .frame(maxWidth: .infinity)
                    }
                }
                if settings.scheduleDays.isEmpty {
                    Text(settings.t(.scheduleNoDays))
                        .font(.footnote)
                        .foregroundStyle(.orange)
                }
            }
            .disabled(!settings.scheduleEnabled)

            Section(settings.t(.scheduleHours)) {
                DatePicker(
                    settings.t(.scheduleFrom),
                    selection: timeBinding(\.scheduleStartMinutes),
                    displayedComponents: .hourAndMinute
                )
                DatePicker(
                    settings.t(.scheduleTo),
                    selection: timeBinding(\.scheduleEndMinutes),
                    displayedComponents: .hourAndMinute
                )
                if settings.scheduleEndMinutes < settings.scheduleStartMinutes {
                    Text(settings.t(.scheduleOvernight))
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
            }
            .disabled(!settings.scheduleEnabled)

            if settings.scheduleEnabled {
                Section {
                    let active = settings.isWithinSchedule()
                    Label(
                        settings.t(active ? .scheduleActiveNow : .scheduleInactiveNow),
                        systemImage: active ? "checkmark.circle.fill" : "pause.circle.fill"
                    )
                    .foregroundStyle(active ? .green : .orange)
                }
            }
        }
        .formStyle(.grouped)
        .padding(16)
        .environment(\.locale, Locale(identifier: settings.language.rawValue))
    }

    private func weekdayName(_ weekday: Int) -> String {
        var calendar = Calendar(identifier: .gregorian)
        calendar.locale = Locale(identifier: settings.language.rawValue)
        return calendar.shortWeekdaySymbols[weekday - 1].capitalized
    }

    private func dayBinding(_ weekday: Int) -> Binding<Bool> {
        Binding(
            get: { settings.scheduleDays.contains(weekday) },
            set: { isOn in
                if isOn {
                    settings.scheduleDays.insert(weekday)
                } else {
                    settings.scheduleDays.remove(weekday)
                }
            }
        )
    }

    private func timeBinding(_ keyPath: ReferenceWritableKeyPath<SettingsStore, Int>) -> Binding<Date> {
        Binding(
            get: {
                Calendar.current.date(
                    bySettingHour: settings[keyPath: keyPath] / 60,
                    minute: settings[keyPath: keyPath] % 60,
                    second: 0,
                    of: Date()
                ) ?? Date()
            },
            set: { date in
                let parts = Calendar.current.dateComponents([.hour, .minute], from: date)
                settings[keyPath: keyPath] = (parts.hour ?? 0) * 60 + (parts.minute ?? 0)
            }
        )
    }
}

private struct ActivityPane: View {
    @ObservedObject var settings: SettingsStore
    @ObservedObject var activityStore: ActivityStore
    @State private var selectedSessionID: UUID?

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text(settings.t(.activityPrivacyDetail))
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                    .frame(maxWidth: 340, alignment: .leading)
                Spacer()
                Button(settings.t(.clearActivity), role: .destructive) {
                    activityStore.clear()
                }
                .disabled(activityStore.sessions.isEmpty)
            }
            .padding(.horizontal, 18)
            .padding(.vertical, 12)

            if activityStore.sessions.isEmpty {
                VStack(spacing: 10) {
                    Image(systemName: "clock.badge.xmark")
                        .font(.system(size: 28))
                        .foregroundStyle(.secondary)
                    Text(settings.t(.noActivity))
                        .foregroundStyle(.secondary)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                HSplitView {
                    List(activityStore.sessions, selection: $selectedSessionID) { session in
                        ActivitySessionRow(settings: settings, session: session)
                            .tag(session.id)
                    }
                    .listStyle(.sidebar)
                    .frame(minWidth: 180, idealWidth: 190, maxWidth: 220)
                    .onAppear { selectFirstSessionIfNeeded() }
                    .onChange(of: activityStore.sessions.count) { _ in
                        selectedSessionID = activityStore.sessions.first?.id
                    }

                    if let session = selectedSession {
                        ActivitySessionDetail(settings: settings, session: session)
                    } else {
                        Text(settings.t(.noActivity))
                            .foregroundStyle(.secondary)
                    }
                }
            }
        }
    }

    private var selectedSession: ActivitySession? {
        activityStore.sessions.first { $0.id == selectedSessionID }
    }

    private func selectFirstSessionIfNeeded() {
        guard selectedSessionID == nil else { return }
        selectedSessionID = activityStore.sessions.first?.id
    }
}

private struct ActivitySessionRow: View {
    @ObservedObject var settings: SettingsStore
    let session: ActivitySession

    var body: some View {
        VStack(alignment: .leading, spacing: 5) {
            Text(session.startedAt, format: .dateTime.year().month(.abbreviated).day())
                .font(.headline)
            Text("\(settings.t(.started)): \(session.startedAt.formatted(date: .omitted, time: .standard))")
            Text("\(settings.t(.ended)): \(session.endedAt?.formatted(date: .omitted, time: .standard) ?? "—")")
        }
        .font(.subheadline)
        .padding(.vertical, 4)
    }
}

private struct ActivitySessionDetail: View {
    @ObservedObject var settings: SettingsStore
    let session: ActivitySession

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            VStack(alignment: .leading, spacing: 4) {
                Text(settings.t(.session))
                    .font(.headline)
                Text("\(settings.t(.started)): \(session.startedAt.formatted(date: .abbreviated, time: .standard))")
                Text("\(settings.t(.ended)): \(session.endedAt?.formatted(date: .abbreviated, time: .standard) ?? "—")")
            }
            .font(.body)
            .padding(18)

            Divider()

            List(session.groupedEntries) { group in
                HStack(alignment: .firstTextBaseline, spacing: 12) {
                    Text(group.date, format: .dateTime.hour().minute().second())
                        .font(.subheadline.monospacedDigit())
                        .foregroundStyle(.secondary)
                        .frame(width: 74, alignment: .leading)
                    Text(settings.activityText(for: group))
                        .font(.body)
                    if group.count > 1 {
                        Text("(x\(group.count))")
                            .font(.subheadline.monospacedDigit())
                            .foregroundStyle(.secondary)
                    }
                }
            }
            .listStyle(.inset)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }
}

private extension SettingsStore {
    func activityText(for entry: ActivityEntry) -> String {
        activityText(kind: entry.kind, detail: entry.detail)
    }

    func activityText(for group: ActivityEntryGroup) -> String {
        activityText(kind: group.kind, detail: group.detail)
    }

    private func activityText(kind: ActivityEventKind, detail: String?) -> String {
        switch kind {
        case .key: String(format: t(.keyPressed), detail ?? "")
        case .primaryClick: t(.primaryClick)
        case .secondaryClick: t(.secondaryClick)
        case .otherClick: t(.otherClick)
        case .scrollUp: t(.scrollUp)
        case .scrollDown: t(.scrollDown)
        case .unlockAccepted: t(.unlockAccepted)
        case .lockStopped: t(.lockStopped)
        }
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
    let soundController: SoundController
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
                    Spacer(minLength: 16)
                    Stepper(value: $settings.idleLockMinutes, in: 1...60) {
                        Text("\(settings.idleLockMinutes) \(settings.t(.minutes))")
                            .monospacedDigit()
                            .frame(minWidth: 84, alignment: .trailing)
                    }
                    .fixedSize()
                }
                .disabled(!settings.idleLockEnabled)
            }

            Section(settings.t(.sounds)) {
                SoundSettingRow(
                    title: settings.t(.lockSound),
                    selection: $settings.lockSound,
                    settings: settings,
                    soundController: soundController
                )
                SoundSettingRow(
                    title: settings.t(.unlockSound),
                    selection: $settings.unlockSound,
                    settings: settings,
                    soundController: soundController
                )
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

private struct SoundSettingRow: View {
    let title: String
    @Binding var selection: AppSound
    @ObservedObject var settings: SettingsStore
    let soundController: SoundController

    var body: some View {
        HStack(spacing: 10) {
            Text(title)
            Spacer(minLength: 12)
            Picker(title, selection: $selection) {
                ForEach(AppSound.allCases) { sound in
                    Text(settings.title(for: sound)).tag(sound)
                }
            }
            .labelsHidden()
            .frame(width: 140)

            Button(settings.t(.playSound)) {
                soundController.play(selection)
            }
            .disabled(selection == .none)
        }
        .onChange(of: selection) { sound in
            soundController.play(sound)
        }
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
