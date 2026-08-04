import Foundation

enum LocalizedKey {
    case appName, general, security, about, language, passcode, passcodeHelp, savePasscode
    case passcodeInvalid, passcodeSaved, application, showPreferencesOnLaunch, menuBarIcon
    case iconPairEye, iconPairLock, iconPairKeyboard, iconPairHand, iconPairPower
    case accessibility, accessibilityReady, accessibilityMissing, requestAccessibility
    case lockNow, readyToLock, locked, unlocked, preferences, aboutDontTouch, quit
    case lockedTitle, lockedSubtitle, unlockedTitle, unlockedSubtitle, version, createdBy
    case githubProfile, projectOnGitHub, sourceForge, mitLicense, copyright
    case privacy, privacyDetail, useCase, useCaseDetail
}

extension SettingsStore {
    func t(_ key: LocalizedKey) -> String {
        switch language {
        case .english: english(key)
        case .spanish: spanish(key)
        }
    }

    func title(for iconPair: MenuBarIconPair) -> String {
        switch iconPair {
        case .eye: t(.iconPairEye)
        case .lock: t(.iconPairLock)
        case .keyboard: t(.iconPairKeyboard)
        case .hand: t(.iconPairHand)
        case .power: t(.iconPairPower)
        }
    }

    private func english(_ key: LocalizedKey) -> String {
        switch key {
        case .appName: "Dont Touch vlv"
        case .general: "General"
        case .security: "Security"
        case .about: "About"
        case .language: "Language"
        case .passcode: "Unlock passcode"
        case .passcodeHelp: "Type this sequence anywhere to unlock. Letters and numbers only, minimum 3 characters."
        case .savePasscode: "Save passcode"
        case .passcodeInvalid: "Use at least 3 letters or numbers."
        case .passcodeSaved: "Passcode saved."
        case .application: "Application"
        case .showPreferencesOnLaunch: "Show preferences on launch"
        case .menuBarIcon: "Menu bar icon"
        case .iconPairEye: "Guard eye"
        case .iconPairLock: "Open / closed lock"
        case .iconPairKeyboard: "Keyboard"
        case .iconPairHand: "Raised hand"
        case .iconPairPower: "Power"
        case .accessibility: "Accessibility"
        case .accessibilityReady: "Accessibility access is enabled."
        case .accessibilityMissing: "Accessibility access is required to block input."
        case .requestAccessibility: "Open Accessibility Settings"
        case .lockNow: "Lock Now"
        case .readyToLock: "Ready to lock"
        case .locked: "Locked"
        case .unlocked: "Unlocked"
        case .preferences: "Preferences..."
        case .aboutDontTouch: "About Dont Touch vlv"
        case .quit: "Quit Dont Touch vlv"
        case .lockedTitle: "Input locked"
        case .lockedSubtitle: "Type your unlock passcode."
        case .unlockedTitle: "Unlocked"
        case .unlockedSubtitle: "Input is available again."
        case .version: "Version"
        case .createdBy: "Created by VLV"
        case .githubProfile: "GitHub Profile"
        case .projectOnGitHub: "GitHub"
        case .sourceForge: "SourceForge"
        case .mitLicense: "MIT License"
        case .copyright: "Copyright © 2026 VLV. Released under the MIT License."
        case .privacy: "Private by design"
        case .privacyDetail: "Your passcode stays on this Mac. Dont Touch vlv has no account, network service, or telemetry."
        case .useCase: "A focused input lock"
        case .useCaseDetail: "Lock mouse and keyboard input while you step away, clean a keyboard, or protect a presentation."
        }
    }

    private func spanish(_ key: LocalizedKey) -> String {
        switch key {
        case .appName: "Dont Touch vlv"
        case .general: "General"
        case .security: "Seguridad"
        case .about: "Acerca de"
        case .language: "Idioma"
        case .passcode: "Código de desbloqueo"
        case .passcodeHelp: "Escribe esta secuencia en cualquier lugar para desbloquear. Solo letras y números, mínimo 3 caracteres."
        case .savePasscode: "Guardar código"
        case .passcodeInvalid: "Usa al menos 3 letras o números."
        case .passcodeSaved: "Código guardado."
        case .application: "Aplicación"
        case .showPreferencesOnLaunch: "Mostrar preferencias al abrir"
        case .menuBarIcon: "Icono de barra de menú"
        case .iconPairEye: "Ojo guardia"
        case .iconPairLock: "Candado abierto / cerrado"
        case .iconPairKeyboard: "Teclado"
        case .iconPairHand: "Mano levantada"
        case .iconPairPower: "Encendido"
        case .accessibility: "Accesibilidad"
        case .accessibilityReady: "El acceso de Accesibilidad está activo."
        case .accessibilityMissing: "Se requiere acceso de Accesibilidad para bloquear la entrada."
        case .requestAccessibility: "Abrir ajustes de Accesibilidad"
        case .lockNow: "Bloquear ahora"
        case .readyToLock: "Lista para bloquear"
        case .locked: "Bloqueada"
        case .unlocked: "Desbloqueada"
        case .preferences: "Preferencias..."
        case .aboutDontTouch: "Acerca de Dont Touch vlv"
        case .quit: "Salir de Dont Touch vlv"
        case .lockedTitle: "Entrada bloqueada"
        case .lockedSubtitle: "Escribe tu código de desbloqueo."
        case .unlockedTitle: "Desbloqueada"
        case .unlockedSubtitle: "La entrada está disponible otra vez."
        case .version: "Versión"
        case .createdBy: "Creado por VLV"
        case .githubProfile: "Perfil de GitHub"
        case .projectOnGitHub: "GitHub"
        case .sourceForge: "SourceForge"
        case .mitLicense: "Licencia MIT"
        case .copyright: "Copyright © 2026 VLV. Publicado bajo licencia MIT."
        case .privacy: "Privada por diseño"
        case .privacyDetail: "Tu código se queda en esta Mac. Dont Touch vlv no tiene cuenta, servicio de red ni telemetría."
        case .useCase: "Bloqueo de entrada enfocado"
        case .useCaseDetail: "Bloquea teclado y mouse mientras te alejas, limpias un teclado o proteges una presentación."
        }
    }
}
