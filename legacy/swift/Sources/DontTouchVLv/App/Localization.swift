import Foundation

enum LocalizedKey {
    case appName, general, security, activity, about, language, passcode, passcodeHelp, savePasscode
    case passcodeInvalid, passcodeSaved, passcodeMismatch, newPasscode, confirmPasscode
    case application, showPreferencesOnLaunch, startAtLogin, loginItemError, menuBarIcon
    case keepMacAwake, keepMacAwakeDetail
    case globalHotKey, recordShortcut, clearShortcut, restoreDefaultShortcut
    case automaticIdleLock, lockAfterMinutes, minutes
    case sounds, lockSound, unlockSound, playSound, soundNone, soundSoftChime, soundAlert
    case iconPairEye, iconPairLock, iconPairKeyboard, iconPairHand, iconPairPower
    case accessibility, accessibilityReady, accessibilityMissing, requestAccessibility
    case lockNow, readyToLock, locked, unlocked, preferences, aboutDontTouch, quit
    case lockedTitle, lockedSubtitle, unlockedTitle, unlockedSubtitle, version, createdBy
    case githubProfile, projectOnGitHub, sourceForge, mitLicense, copyright
    case privacy, privacyDetail, useCase, useCaseDetail
    case noActivity, clearActivity, session, started, ended, keyPressed, primaryClick, secondaryClick
    case otherClick, scrollUp, scrollDown, unlockAccepted, lockStopped, activityPrivacyDetail
    case schedule, scheduleEnabled, scheduleDetail, scheduleDays, scheduleHours, scheduleFrom, scheduleTo
    case scheduleOvernight, scheduleNoDays, scheduleActiveNow, scheduleInactiveNow
    case scheduleMenuOff, scheduleMenuStartsIn, scheduleMenuEndsIn
}

extension SettingsStore {
    func t(_ key: LocalizedKey) -> String {
        switch language {
        case .english: english(key)
        case .spanish: spanish(key)
        }
    }

    /// Menu bar status line for the schedule; a countdown only while the schedule is enabled.
    func scheduleMenuTitle(now: Date = Date()) -> String {
        guard scheduleEnabled, let transition = nextScheduleTransition(after: now) else {
            return t(.scheduleMenuOff)
        }
        let formatter = DateComponentsFormatter()
        var calendar = Calendar.current
        calendar.locale = Locale(identifier: language.rawValue)
        formatter.calendar = calendar
        formatter.allowedUnits = [.day, .hour, .minute]
        formatter.unitsStyle = .short
        formatter.maximumUnitCount = 2
        let seconds = max(60, ceil(transition.timeIntervalSince(now) / 60) * 60)
        let duration = formatter.string(from: seconds) ?? ""
        return String(format: t(isWithinSchedule(at: now) ? .scheduleMenuEndsIn : .scheduleMenuStartsIn), duration)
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
        case .activity: "Activity"
        case .about: "About"
        case .language: "Language"
        case .passcode: "Unlock passcode"
        case .passcodeHelp: "Type this sequence anywhere to unlock. Letters and numbers only, minimum 3 characters."
        case .savePasscode: "Save passcode"
        case .passcodeInvalid: "Use 3–32 letters or numbers only."
        case .passcodeSaved: "Passcode saved."
        case .passcodeMismatch: "Passcodes do not match."
        case .newPasscode: "New unlock passcode"
        case .confirmPasscode: "Confirm unlock passcode"
        case .application: "Application"
        case .showPreferencesOnLaunch: "Show preferences on launch"
        case .startAtLogin: "Start Dont Touch vlv at login"
        case .loginItemError: "Could not update login item. Check System Settings and try again."
        case .menuBarIcon: "Menu bar icon"
        case .keepMacAwake: "Keep Mac awake while Dont Touch vlv is running"
        case .keepMacAwakeDetail: "Prevents system and display sleep, only inside the schedule when one is enabled. This can use more battery."
        case .globalHotKey: "Global lock shortcut"
        case .recordShortcut: "Click, then press a shortcut with a modifier key."
        case .clearShortcut: "Clear"
        case .restoreDefaultShortcut: "Restore default"
        case .automaticIdleLock: "Automatically lock after inactivity"
        case .lockAfterMinutes: "Lock after"
        case .minutes: "minutes"
        case .sounds: "Sounds"
        case .lockSound: "Lock sound"
        case .unlockSound: "Unlock sound"
        case .playSound: "Play"
        case .soundNone: "None"
        case .soundSoftChime: "Soft chime"
        case .soundAlert: "Alert"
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
        case .noActivity: "No completed lock sessions yet."
        case .clearActivity: "Clear activity"
        case .session: "Lock session"
        case .started: "Started"
        case .ended: "Ended"
        case .keyPressed: "Key: %@"
        case .primaryClick: "Primary click"
        case .secondaryClick: "Secondary click"
        case .otherClick: "Other mouse click"
        case .scrollUp: "Scrolled up"
        case .scrollDown: "Scrolled down"
        case .unlockAccepted: "Unlock sequence accepted"
        case .lockStopped: "Lock stopped"
        case .activityPrivacyDetail: "Activity is saved only on this Mac. The correct unlock sequence is not recorded."
        case .schedule: "Schedule"
        case .scheduleEnabled: "Only lock and keep awake during this schedule"
        case .scheduleDetail: "Applies to automatic lock after inactivity and to keeping the Mac awake. Lock Now and the global shortcut always work, and an active lock is never ended by the schedule."
        case .scheduleDays: "Days"
        case .scheduleHours: "Hours"
        case .scheduleFrom: "From"
        case .scheduleTo: "To"
        case .scheduleOvernight: "The end time is earlier than the start, so the schedule continues into the next morning."
        case .scheduleNoDays: "Select at least one day, or automatic lock will never run."
        case .scheduleActiveNow: "Inside schedule: automatic lock and keep-awake are active."
        case .scheduleInactiveNow: "Outside schedule: automatic lock and keep-awake are paused."
        case .scheduleMenuOff: "Schedule not active"
        case .scheduleMenuStartsIn: "Schedule starts in %@"
        case .scheduleMenuEndsIn: "Schedule active, ends in %@"
        }
    }

    private func spanish(_ key: LocalizedKey) -> String {
        switch key {
        case .appName: "Dont Touch vlv"
        case .general: "General"
        case .security: "Seguridad"
        case .activity: "Actividad"
        case .about: "Acerca de"
        case .language: "Idioma"
        case .passcode: "Código de desbloqueo"
        case .passcodeHelp: "Escribe esta secuencia en cualquier lugar para desbloquear. Solo letras y números, mínimo 3 caracteres."
        case .savePasscode: "Guardar código"
        case .passcodeInvalid: "Usa solo 3–32 letras o números."
        case .passcodeSaved: "Código guardado."
        case .passcodeMismatch: "Los códigos no coinciden."
        case .newPasscode: "Nuevo código de desbloqueo"
        case .confirmPasscode: "Confirmar código de desbloqueo"
        case .application: "Aplicación"
        case .showPreferencesOnLaunch: "Mostrar preferencias al abrir"
        case .startAtLogin: "Iniciar Dont Touch vlv al iniciar sesión"
        case .loginItemError: "No se pudo actualizar inicio de sesión. Revisa Ajustes del Sistema e inténtalo otra vez."
        case .menuBarIcon: "Icono de barra de menú"
        case .keepMacAwake: "Mantener Mac despierta mientras Dont Touch vlv está activa"
        case .keepMacAwakeDetail: "Evita reposo de sistema y pantalla, solo dentro del horario si hay uno activo. Puede usar más batería."
        case .globalHotKey: "Atajo global para bloquear"
        case .recordShortcut: "Haz clic y presiona un atajo con tecla modificadora."
        case .clearShortcut: "Limpiar"
        case .restoreDefaultShortcut: "Restaurar predeterminado"
        case .automaticIdleLock: "Bloquear automáticamente tras inactividad"
        case .lockAfterMinutes: "Bloquear después de"
        case .minutes: "minutos"
        case .sounds: "Sonidos"
        case .lockSound: "Sonido al bloquear"
        case .unlockSound: "Sonido al desbloquear"
        case .playSound: "Reproducir"
        case .soundNone: "Ninguno"
        case .soundSoftChime: "Campana suave"
        case .soundAlert: "Alerta"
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
        case .noActivity: "Aún no hay sesiones de bloqueo terminadas."
        case .clearActivity: "Borrar actividad"
        case .session: "Sesión de bloqueo"
        case .started: "Inicio"
        case .ended: "Fin"
        case .keyPressed: "Tecla: %@"
        case .primaryClick: "Clic principal"
        case .secondaryClick: "Clic secundario"
        case .otherClick: "Otro clic del mouse"
        case .scrollUp: "Desplazamiento hacia arriba"
        case .scrollDown: "Desplazamiento hacia abajo"
        case .unlockAccepted: "Secuencia de desbloqueo aceptada"
        case .lockStopped: "Bloqueo detenido"
        case .activityPrivacyDetail: "La actividad se guarda solo en esta Mac. La secuencia correcta no se registra."
        case .schedule: "Horario"
        case .scheduleEnabled: "Bloquear y mantener despierta solo en este horario"
        case .scheduleDetail: "Aplica al bloqueo automático por inactividad y a mantener la Mac despierta. Bloquear ahora y el atajo global siempre funcionan, y el horario nunca termina un bloqueo activo."
        case .scheduleDays: "Días"
        case .scheduleHours: "Horas"
        case .scheduleFrom: "Desde"
        case .scheduleTo: "Hasta"
        case .scheduleOvernight: "La hora final es anterior a la inicial, así que el horario continúa hasta la mañana siguiente."
        case .scheduleNoDays: "Selecciona al menos un día, o el bloqueo automático nunca se ejecutará."
        case .scheduleActiveNow: "Dentro del horario: bloqueo automático y mantener despierta activos."
        case .scheduleInactiveNow: "Fuera del horario: bloqueo automático y mantener despierta en pausa."
        case .scheduleMenuOff: "Horario no activo"
        case .scheduleMenuStartsIn: "El horario inicia en %@"
        case .scheduleMenuEndsIn: "Horario activo, termina en %@"
        }
    }
}
