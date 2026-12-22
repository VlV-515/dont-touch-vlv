//! User-facing text in English and Spanish.

/// Interface language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    /// English, the default.
    English,
    /// Spanish.
    Spanish,
}

impl Language {
    /// Every language, in menu order.
    pub const ALL: [Self; 2] = [Self::English, Self::Spanish];

    /// Stable code used in the stored preferences.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
        }
    }

    /// Parses a stored code.
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.raw_value() == raw)
    }
}

macro_rules! texts {
    ($($name:ident $key:literal { $en:literal $es:literal })*) => {
        /// Identifies a user-facing text.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[allow(missing_docs)] // The names mirror the English texts below.
        pub enum Text { $($name),* }

        impl Text {
            /// Every text.
            pub const ALL: &'static [Self] = &[$(Self::$name),*];

            /// Name used by the interface.
            pub fn key(self) -> &'static str {
                match self { $(Self::$name => $key),* }
            }
        }

        /// The text in a language. `%@` marks where a value goes.
        pub fn text(language: Language, text: Text) -> &'static str {
            match (language, text) {
                $((Language::English, Text::$name) => $en,
                (Language::Spanish, Text::$name) => $es,)*
            }
        }
    };
}

texts! {
    AppName "appName" {
        "Dont Touch vlv"
        "Dont Touch vlv"
    }
    General "general" {
        "General"
        "General"
    }
    Security "security" {
        "Security"
        "Seguridad"
    }
    Activity "activity" {
        "Activity"
        "Actividad"
    }
    About "about" {
        "About"
        "Acerca de"
    }
    Language "language" {
        "Language"
        "Idioma"
    }
    Passcode "passcode" {
        "Unlock passcode"
        "Código de desbloqueo"
    }
    PasscodeHelp "passcodeHelp" {
        "Type this sequence anywhere to unlock. Letters and numbers only, minimum 3 characters. Accents and capitals do not matter."
        "Escribe esta secuencia en cualquier lugar para desbloquear. Solo letras y números, mínimo 3 caracteres. Los acentos y las mayúsculas no importan."
    }
    SavePasscode "savePasscode" {
        "Save passcode"
        "Guardar código"
    }
    PasscodeInvalid "passcodeInvalid" {
        "Use 3–32 letters or numbers only."
        "Usa solo 3–32 letras o números."
    }
    PasscodeSaved "passcodeSaved" {
        "Passcode saved."
        "Código guardado."
    }
    PasscodeMismatch "passcodeMismatch" {
        "Passcodes do not match."
        "Los códigos no coinciden."
    }
    NewPasscode "newPasscode" {
        "New unlock passcode"
        "Nuevo código de desbloqueo"
    }
    ConfirmPasscode "confirmPasscode" {
        "Confirm unlock passcode"
        "Confirmar código de desbloqueo"
    }
    Application "application" {
        "Application"
        "Aplicación"
    }
    ShowPreferencesOnLaunch "showPreferencesOnLaunch" {
        "Show preferences on launch"
        "Mostrar preferencias al abrir"
    }
    StartAtLogin "startAtLogin" {
        "Start Dont Touch vlv at login"
        "Iniciar Dont Touch vlv al iniciar sesión"
    }
    LoginItemError "loginItemError" {
        "Could not update login item. Check System Settings and try again."
        "No se pudo actualizar inicio de sesión. Revisa Ajustes del Sistema e inténtalo otra vez."
    }
    MenuBarIcon "menuBarIcon" {
        "Menu bar icon"
        "Icono de barra de menú"
    }
    KeepMacAwake "keepMacAwake" {
        "Keep Mac awake while Dont Touch vlv is running"
        "Mantener Mac despierta mientras Dont Touch vlv está activa"
    }
    KeepMacAwakeDetail "keepMacAwakeDetail" {
        "Prevents system and display sleep, only inside the schedule when one is enabled. This can use more battery."
        "Evita reposo de sistema y pantalla, solo dentro del horario si hay uno activo. Puede usar más batería."
    }
    GlobalHotKey "globalHotKey" {
        "Global lock shortcut"
        "Atajo global para bloquear"
    }
    ClearShortcut "clearShortcut" {
        "Clear"
        "Limpiar"
    }
    RestoreDefaultShortcut "restoreDefaultShortcut" {
        "Restore default"
        "Restaurar predeterminado"
    }
    AutomaticIdleLock "automaticIdleLock" {
        "Automatically lock after inactivity"
        "Bloquear automáticamente tras inactividad"
    }
    LockAfterMinutes "lockAfterMinutes" {
        "Lock after"
        "Bloquear después de"
    }
    Minutes "minutes" {
        "minutes"
        "minutos"
    }
    Sounds "sounds" {
        "Sounds"
        "Sonidos"
    }
    LockSound "lockSound" {
        "Lock sound"
        "Sonido al bloquear"
    }
    UnlockSound "unlockSound" {
        "Unlock sound"
        "Sonido al desbloquear"
    }
    PlaySound "playSound" {
        "Play"
        "Reproducir"
    }
    SoundNone "soundNone" {
        "None"
        "Ninguno"
    }
    SoundSoftChime "soundSoftChime" {
        "Soft chime"
        "Campana suave"
    }
    SoundAlert "soundAlert" {
        "Alert"
        "Alerta"
    }
    IconPairEye "iconPairEye" {
        "Guard eye"
        "Ojo guardia"
    }
    IconPairLock "iconPairLock" {
        "Open / closed lock"
        "Candado abierto / cerrado"
    }
    IconPairKeyboard "iconPairKeyboard" {
        "Keyboard"
        "Teclado"
    }
    IconPairHand "iconPairHand" {
        "Raised hand"
        "Mano levantada"
    }
    IconPairPower "iconPairPower" {
        "Power"
        "Encendido"
    }
    Accessibility "accessibility" {
        "Accessibility"
        "Accesibilidad"
    }
    AccessibilityReady "accessibilityReady" {
        "Accessibility access is enabled."
        "El acceso de Accesibilidad está activo."
    }
    AccessibilityMissing "accessibilityMissing" {
        "Accessibility access is required to block input."
        "Se requiere acceso de Accesibilidad para bloquear la entrada."
    }
    RequestAccessibility "requestAccessibility" {
        "Open Accessibility Settings"
        "Abrir ajustes de Accesibilidad"
    }
    LockNow "lockNow" {
        "Lock Now"
        "Bloquear ahora"
    }
    ReadyToLock "readyToLock" {
        "Ready to lock"
        "Lista para bloquear"
    }
    Locked "locked" {
        "Locked"
        "Bloqueada"
    }
    Unlocked "unlocked" {
        "Unlocked"
        "Desbloqueada"
    }
    Preferences "preferences" {
        "Preferences..."
        "Preferencias..."
    }
    AboutDontTouch "aboutDontTouch" {
        "About Dont Touch vlv"
        "Acerca de Dont Touch vlv"
    }
    Quit "quit" {
        "Quit Dont Touch vlv"
        "Salir de Dont Touch vlv"
    }
    UnlockedTitle "unlockedTitle" {
        "Unlocked"
        "Desbloqueada"
    }
    UnlockedSubtitle "unlockedSubtitle" {
        "Input is available again."
        "La entrada está disponible otra vez."
    }
    Version "version" {
        "Version"
        "Versión"
    }
    CreatedBy "createdBy" {
        "Created by VLV"
        "Creado por VLV"
    }
    GithubProfile "githubProfile" {
        "GitHub Profile"
        "Perfil de GitHub"
    }
    ProjectOnGitHub "projectOnGitHub" {
        "GitHub"
        "GitHub"
    }
    SourceForge "sourceForge" {
        "SourceForge"
        "SourceForge"
    }
    MitLicense "mitLicense" {
        "MIT License"
        "Licencia MIT"
    }
    Copyright "copyright" {
        "Copyright © 2026 VLV. Released under the MIT License."
        "Copyright © 2026 VLV. Publicado bajo licencia MIT."
    }
    Privacy "privacy" {
        "Private by design"
        "Privada por diseño"
    }
    PrivacyDetail "privacyDetail" {
        "Your passcode stays on this Mac. Dont Touch vlv has no account, network service, or telemetry."
        "Tu código se queda en esta Mac. Dont Touch vlv no tiene cuenta, servicio de red ni telemetría."
    }
    UseCase "useCase" {
        "A focused input lock"
        "Bloqueo de entrada enfocado"
    }
    UseCaseDetail "useCaseDetail" {
        "Lock mouse and keyboard input while you step away, clean a keyboard, or protect a presentation."
        "Bloquea teclado y mouse mientras te alejas, limpias un teclado o proteges una presentación."
    }
    NoActivity "noActivity" {
        "No completed lock sessions yet."
        "Aún no hay sesiones de bloqueo terminadas."
    }
    ClearActivity "clearActivity" {
        "Clear activity"
        "Borrar actividad"
    }
    Session "session" {
        "Lock session"
        "Sesión de bloqueo"
    }
    Started "started" {
        "Started"
        "Inicio"
    }
    Ended "ended" {
        "Ended"
        "Fin"
    }
    KeyPressed "keyPressed" {
        "Key: %@"
        "Tecla: %@"
    }
    PrimaryClick "primaryClick" {
        "Primary click"
        "Clic principal"
    }
    SecondaryClick "secondaryClick" {
        "Secondary click"
        "Clic secundario"
    }
    OtherClick "otherClick" {
        "Other mouse click"
        "Otro clic del mouse"
    }
    ScrollUp "scrollUp" {
        "Scrolled up"
        "Desplazamiento hacia arriba"
    }
    ScrollDown "scrollDown" {
        "Scrolled down"
        "Desplazamiento hacia abajo"
    }
    UnlockAccepted "unlockAccepted" {
        "Unlock sequence accepted"
        "Secuencia de desbloqueo aceptada"
    }
    LockStopped "lockStopped" {
        "Lock stopped"
        "Bloqueo detenido"
    }
    ActivityPrivacyDetail "activityPrivacyDetail" {
        "Activity is saved only on this Mac. The correct unlock sequence is not recorded."
        "La actividad se guarda solo en esta Mac. La secuencia correcta no se registra."
    }
    Schedule "schedule" {
        "Schedule"
        "Horario"
    }
    ScheduleEnabled "scheduleEnabled" {
        "Only lock and keep awake during this schedule"
        "Bloquear y mantener despierta solo en este horario"
    }
    ScheduleDetail "scheduleDetail" {
        "Applies to automatic lock after inactivity and to keeping the Mac awake. Lock Now and the global shortcut always work, and an active lock is never ended by the schedule."
        "Aplica al bloqueo automático por inactividad y a mantener la Mac despierta. Bloquear ahora y el atajo global siempre funcionan, y el horario nunca termina un bloqueo activo."
    }
    ScheduleDays "scheduleDays" {
        "Days"
        "Días"
    }
    ScheduleHours "scheduleHours" {
        "Hours"
        "Horas"
    }
    ScheduleFrom "scheduleFrom" {
        "From"
        "Desde"
    }
    ScheduleTo "scheduleTo" {
        "To"
        "Hasta"
    }
    ScheduleOvernight "scheduleOvernight" {
        "The end time is earlier than the start, so the schedule continues into the next morning."
        "La hora final es anterior a la inicial, así que el horario continúa hasta la mañana siguiente."
    }
    ScheduleNoDays "scheduleNoDays" {
        "Select at least one day, or automatic lock will never run."
        "Selecciona al menos un día, o el bloqueo automático nunca se ejecutará."
    }
    ScheduleActiveNow "scheduleActiveNow" {
        "Inside schedule: automatic lock and keep-awake are active."
        "Dentro del horario: bloqueo automático y mantener despierta activos."
    }
    ScheduleInactiveNow "scheduleInactiveNow" {
        "Outside schedule: automatic lock and keep-awake are paused."
        "Fuera del horario: bloqueo automático y mantener despierta en pausa."
    }
    ScheduleMenuOff "scheduleMenuOff" {
        "Schedule not active"
        "Horario no activo"
    }
    ScheduleMenuStartsIn "scheduleMenuStartsIn" {
        "Schedule starts in %@"
        "El horario inicia en %@"
    }
    ScheduleMenuEndsIn "scheduleMenuEndsIn" {
        "Schedule active, ends in %@"
        "Horario activo, termina en %@"
    }
    Theme "theme" {
        "Theme"
        "Tema"
    }
    ThemeDark "themeDark" {
        "Dark"
        "Oscuro"
    }
    ThemeLight "themeLight" {
        "Light"
        "Claro"
    }
    ThemeSystem "themeSystem" {
        "System"
        "Sistema"
    }
    Appearance "appearance" {
        "Appearance"
        "Apariencia"
    }
    Record "record" {
        "Record"
        "Grabar"
    }
    Recording "recording" {
        "Press the shortcut"
        "Presiona el atajo"
    }
    Cancel "cancel" {
        "Cancel"
        "Cancelar"
    }
    NotSet "notSet" {
        "Not set"
        "Sin asignar"
    }
    RecordingHint "recordingHint" {
        "Use Control, Option or Command with another key. Esc cancels."
        "Usa Control, Option o Command con otra tecla. Esc cancela."
    }
    ShortcutTaken "shortcutTaken" {
        "macOS did not accept this shortcut. Another app may be using it."
        "macOS no aceptó este atajo. Quizá lo usa otra app."
    }
    LoginApproval "loginApproval" {
        "Allow it in System Settings, under Login Items."
        "Permítelo en Ajustes del Sistema, en Ítems de inicio."
    }
    AccessibilityHint "accessibilityHint" {
        "macOS asks for it so the app can block the keyboard and the mouse."
        "macOS lo pide para que la app pueda bloquear el teclado y el mouse."
    }
    CannotLock "cannotLock" {
        "Input was not locked"
        "No se bloqueó la entrada"
    }
    SecureInput "secureInput" {
        "A password field is active, so your code could not unlock. Leave it and try again."
        "Hay un campo de contraseña activo y tu código no podría desbloquear. Sal de él e intenta de nuevo."
    }
    PasscodeUnusable "passcodeUnusable" {
        "Your keyboard cannot type the current code. Save a new one first."
        "Tu teclado no puede escribir el código actual. Guarda uno nuevo primero."
    }
    ScheduleMenuAlways "scheduleMenuAlways" {
        "Schedule always active"
        "Horario siempre activo"
    }
    ScheduleMenuNever "scheduleMenuNever" {
        "Schedule has no days"
        "Horario sin días"
    }
    ScheduleAllDay "scheduleAllDay" {
        "The start and end are the same, so the schedule covers the whole day."
        "El inicio y el fin son iguales, así que el horario cubre todo el día."
    }
    SelectSession "selectSession" {
        "Select a session to see its details."
        "Selecciona una sesión para ver sus detalles."
    }
    ClearActivityConfirm "clearActivityConfirm" {
        "Clear all activity? This cannot be undone."
        "¿Borrar toda la actividad? No se puede deshacer."
    }
    ActivityDamaged "activityDamaged" {
        "The activity file could not be read. A copy was kept next to it."
        "No se pudo leer el archivo de actividad. Se guardó una copia junto a él."
    }
}

/// All texts as JSON, `{ language: { key: text } }`, for `src/lib/texts.json`.
pub fn texts_json() -> String {
    let texts = |l| Text::ALL.iter().map(|k| (k.key().to_owned(), text(l, *k).into())).collect();
    let all: serde_json::Map<String, serde_json::Value> = Language::ALL
        .iter()
        .map(|l| (l.raw_value().to_owned(), serde_json::Value::Object(texts(*l))))
        .collect();
    serde_json::to_string_pretty(&all).expect("plain strings always serialize") + "\n"
}
