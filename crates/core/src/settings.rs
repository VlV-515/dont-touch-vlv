//! User preferences.

use crate::localization::Language;
use crate::passcode::Passcode;
use crate::schedule::Schedule;
use crate::shortcut::Shortcut;

/// Names of the stored values that are not covered by [`Toggle`].
#[allow(missing_docs)]
pub mod keys {
    pub const PASSCODE: &str = "passcode";
    pub const LANGUAGE: &str = "language";
    pub const THEME: &str = "theme";
    pub const MENU_BAR_ICON: &str = "menuBarIconPair";
    pub const IDLE_MINUTES: &str = "idleLockMinutes";
    pub const SHORTCUT: &str = "globalHotKey";
    pub const LOCK_SOUND: &str = "lockSound";
    pub const UNLOCK_SOUND: &str = "unlockSound";
    pub const SCHEDULE_ENABLED: &str = "scheduleEnabled";
    pub const SCHEDULE_DAYS: &str = "scheduleDays";
    pub const SCHEDULE_START: &str = "scheduleStartMinutes";
    pub const SCHEDULE_END: &str = "scheduleEndMinutes";
}

/// Defines an enum whose values have a stable name.
macro_rules! named {
    ($(#[$doc:meta])* $type:ident { $($name:ident $raw:literal),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[allow(missing_docs)]
        pub enum $type { $($name),* }

        impl $type {
            /// Every value.
            pub const ALL: &'static [Self] = &[$(Self::$name),*];

            /// Stable name, used to store or send the value.
            pub fn raw_value(self) -> &'static str {
                match self { $(Self::$name => $raw),* }
            }

            /// Parses a stable name.
            pub fn from_raw(raw: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|value| value.raw_value() == raw)
            }
        }
    };
}
pub(crate) use named;

named! {
    /// Interface theme; `System` follows macOS.
    Theme { Dark "dark", Light "light", System "system" }
}

named! {
    /// Sound of an event.
    Sound { None "none", SoftChime "softChime", Alert "alert" }
}

named! {
    /// Menu bar icon: one picture while unlocked and another while locked.
    IconPair { Eye "eye", Lock "lock", Keyboard "keyboard", Hand "hand", Power "power" }
}

named! {
    /// An on/off preference; its name is its storage key.
    Toggle {
        ShowPreferencesOnLaunch "showPreferencesOnLaunch",
        LaunchAtLogin "launchAtLogin",
        KeepMacAwake "keepMacAwake",
        IdleLock "idleLockEnabled",
    }
}

impl Sound {
    /// Name of its WAV file, without extension.
    pub fn file(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::SoftChime => Some("soft-chime"),
            Self::Alert => Some("alert"),
        }
    }
}

impl IconPair {
    /// Name of the SF Symbol.
    pub fn symbol(self, locked: bool) -> &'static str {
        match (self, locked) {
            (Self::Eye, true) => "eye",
            (Self::Eye, false) => "eye.slash",
            (Self::Lock, true) => "lock.fill",
            (Self::Lock, false) => "lock.open.fill",
            (Self::Keyboard, true) => "keyboard.fill",
            (Self::Keyboard, false) => "keyboard",
            (Self::Hand, true) => "hand.raised.fill",
            (Self::Hand, false) => "hand.raised",
            (Self::Power, true) => "power.circle.fill",
            (Self::Power, false) => "power",
        }
    }
}

/// All preferences, with the app defaults as [`Default`].
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Interface language.
    pub language: Language,
    /// Interface theme.
    pub theme: Theme,
    /// Menu bar icon.
    pub icon: IconPair,
    /// The code that unlocks.
    pub passcode: Passcode,
    /// Global shortcut that locks.
    pub shortcut: Option<Shortcut>,
    /// Sound when locking.
    pub lock_sound: Sound,
    /// Sound when unlocking.
    pub unlock_sound: Sound,
    /// When automatic actions may work.
    pub schedule: Schedule,
    idle_minutes: u8,
    toggles: [bool; 4],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::English,
            theme: Theme::System,
            icon: IconPair::Eye,
            passcode: Passcode::default(),
            shortcut: Some(Shortcut::DEFAULT),
            lock_sound: Sound::None,
            unlock_sound: Sound::None,
            schedule: Schedule::default(),
            idle_minutes: 5,
            toggles: [true, false, true, true],
        }
    }
}

impl Settings {
    /// Reads a toggle.
    pub fn is_on(&self, toggle: Toggle) -> bool {
        self.toggles[toggle as usize]
    }

    /// Changes a toggle.
    pub fn set_toggle(&mut self, toggle: Toggle, on: bool) {
        self.toggles[toggle as usize] = on;
    }

    /// Minutes without input before the automatic lock.
    pub fn idle_minutes(&self) -> u8 {
        self.idle_minutes
    }

    /// Changes the minutes, limited to 1 to 60.
    pub fn set_idle_minutes(&mut self, minutes: i64) {
        self.idle_minutes = minutes.clamp(1, 60) as u8;
    }
}
