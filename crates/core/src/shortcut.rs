//! The global shortcut: display and storage format.

use serde::{Deserialize, Serialize};

/// Carbon modifier bits, as stored in the preferences.
pub mod modifiers {
    /// Command key.
    pub const COMMAND: u32 = 1 << 8;
    /// Shift key.
    pub const SHIFT: u32 = 1 << 9;
    /// Option key.
    pub const OPTION: u32 = 1 << 11;
    /// Control key.
    pub const CONTROL: u32 = 1 << 12;

    /// Converts `NSEventModifierFlags` bits.
    pub fn from_event_flags(flags: usize) -> u32 {
        [(17, SHIFT), (18, CONTROL), (19, OPTION), (20, COMMAND)]
            .into_iter()
            .filter(|(bit, _)| flags & (1 << bit) != 0)
            .fold(0, |all, (_, modifier)| all | modifier)
    }
}

const ESCAPE: u32 = 53;

/// A virtual key code plus Carbon modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shortcut {
    /// macOS virtual key code.
    pub key_code: u32,
    /// Combination of [`modifiers`] bits.
    pub modifiers: u32,
}

/// What a key press means while a shortcut is being recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyPress {
    /// Escape alone.
    Cancel,
    /// Not a usable shortcut; keep listening.
    Ignore,
    /// The new shortcut.
    Accept(Shortcut),
}

impl Shortcut {
    /// `⌥⌘L`.
    pub const DEFAULT: Self =
        Self { key_code: 37, modifiers: modifiers::OPTION | modifiers::COMMAND };

    /// Interprets a key press. Shift alone is not enough: `⇧A` would lock while writing.
    pub fn from_key_press(key_code: u32, modifiers: u32) -> KeyPress {
        match modifiers & (modifiers::CONTROL | modifiers::OPTION | modifiers::COMMAND) {
            0 if key_code == ESCAPE => KeyPress::Cancel,
            0 => KeyPress::Ignore,
            _ => KeyPress::Accept(Self { key_code, modifiers }),
        }
    }

    /// One symbol per key, in the usual macOS order.
    pub fn display_parts(&self) -> Vec<String> {
        [
            (modifiers::CONTROL, "⌃"),
            (modifiers::OPTION, "⌥"),
            (modifiers::SHIFT, "⇧"),
            (modifiers::COMMAND, "⌘"),
        ]
        .into_iter()
        .filter(|(bit, _)| self.modifiers & bit != 0)
        .map(|(_, symbol)| symbol.to_owned())
        .chain([key_name(self.key_code)])
        .collect()
    }

    /// Symbols without separators, such as `⌥⌘L`.
    pub fn display_text(&self) -> String {
        self.display_parts().concat()
    }

    /// The stored form. No shortcut is stored as empty data, because version 1 took a missing
    /// value for the default one.
    ///
    /// ```
    /// use dtvlv_core::Shortcut;
    /// assert_eq!(Shortcut::decode(Some(&Shortcut::encode(None))), None);
    /// assert_eq!(Shortcut::decode(None), Some(Shortcut::DEFAULT));
    /// ```
    pub fn encode(shortcut: Option<Self>) -> Vec<u8> {
        shortcut.map_or_else(Vec::new, |s| {
            serde_json::to_vec(&s).expect("two numbers always serialize")
        })
    }

    /// Reads the stored form; missing or damaged data gives the default.
    pub fn decode(data: Option<&[u8]>) -> Option<Self> {
        match data {
            Some([]) => None,
            Some(data) => Some(serde_json::from_slice(data).unwrap_or(Self::DEFAULT)),
            None => Some(Self::DEFAULT),
        }
    }
}

fn key_name(code: u32) -> String {
    let name = match code {
        36 => "↩",
        43 => ",",
        47 => ".",
        48 => "⇥",
        49 => "Space",
        51 => "⌫",
        53 => "⎋",
        96 => "F5",
        97 => "F6",
        98 => "F7",
        99 => "F3",
        100 => "F8",
        101 => "F9",
        103 => "F11",
        109 => "F10",
        111 => "F12",
        118 => "F4",
        120 => "F2",
        122 => "F1",
        123 => "←",
        124 => "→",
        125 => "↓",
        126 => "↑",
        _ => {
            return crate::us_character(code.into())
                .filter(|_| code <= 50)
                .map_or_else(|| format!("Key {code}"), |c| c.to_uppercase().to_string())
        }
    };
    name.to_owned()
}
