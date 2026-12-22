//! Which characters and names belong to a physical key.

use crate::passcode::fold;

/// Bits of `CGEventFlags`.
pub mod flags {
    /// Shift key.
    pub const SHIFT: u64 = 1 << 17;
    /// Control key.
    pub const CONTROL: u64 = 1 << 18;
    /// Option key.
    pub const OPTION: u64 = 1 << 19;
    /// Command key.
    pub const COMMAND: u64 = 1 << 20;
    /// Fn key.
    pub const FUNCTION: u64 = 1 << 23;
}

/// What the keys of the current keyboard layout write: alone, and with Shift.
///
/// Empty by default, which leaves the US positions.
#[derive(Clone, Debug, Default)]
pub struct Layout(Vec<[Option<char>; 2]>);

impl Layout {
    /// Takes the characters of each key code, starting at zero.
    pub fn new(keys: Vec<[Option<char>; 2]>) -> Self {
        let clean = |c: char| {
            let lower = c.to_lowercase().next().unwrap_or(c);
            (!lower.is_whitespace() && !lower.is_control()).then_some(lower)
        };
        Self(keys.into_iter().map(|key| key.map(|c| c.and_then(clean))).collect())
    }

    fn key(&self, code: i64) -> [Option<char>; 2] {
        usize::try_from(code).ok().and_then(|i| self.0.get(i).copied()).unwrap_or_default()
    }

    /// Every character the key may stand for in an unlock code: in this layout, with or without
    /// Shift, and in the US layout, which is the only one that version 1 knew.
    pub(crate) fn candidates(&self, code: i64) -> [Option<char>; 3] {
        let [plain, shifted] = self.key(code);
        [plain.map(fold), shifted.map(fold), us_character(code)]
    }
}

/// Character of a key in the US layout, numeric keypad included.
pub fn us_character(code: i64) -> Option<char> {
    const MAIN: &[u8; 47] = b"asdfhgzxcv\0bqweryt123465=97-80\0ou\0ip\0lj\0k\0\0\0\0nm";
    const KEYPAD: &[u8; 11] = b"01234567\x0089";
    let byte = match code {
        0..=46 => MAIN[code as usize],
        82..=92 => KEYPAD[code as usize - 82],
        _ => 0,
    };
    (byte != 0).then_some(byte as char)
}

/// Name of a key that writes nothing.
fn special_name(code: i64) -> Option<&'static str> {
    Some(match code {
        36 => "Return",
        48 => "Tab",
        49 => "Space",
        51 => "Delete",
        53 => "Escape",
        71 => "Clear",
        76 => "Enter",
        96 => "F5",
        97 => "F6",
        98 => "F7",
        99 => "F3",
        100 => "F8",
        101 => "F9",
        103 => "F11",
        109 => "F10",
        111 => "F12",
        114 => "Help",
        115 => "Home",
        116 => "Page Up",
        117 => "Forward Delete",
        118 => "F4",
        119 => "End",
        120 => "F2",
        121 => "Page Down",
        122 => "F1",
        123 => "Left Arrow",
        124 => "Right Arrow",
        125 => "Down Arrow",
        126 => "Up Arrow",
        _ => return None,
    })
}

/// How the activity names a key press, such as `⌘V`.
pub fn describe(code: i64, event_flags: u64, layout: &Layout) -> String {
    let held: String = [
        (flags::CONTROL, "⌃"),
        (flags::OPTION, "⌥"),
        (flags::SHIFT, "⇧"),
        (flags::COMMAND, "⌘"),
        (flags::FUNCTION, "fn"),
    ]
    .into_iter()
    .filter(|(bit, _)| event_flags & bit != 0)
    .map(|(_, symbol)| symbol)
    .collect();
    let key = special_name(code)
        .map(str::to_owned)
        .or_else(|| layout.key(code)[0].or_else(|| us_character(code)).map(String::from))
        .unwrap_or_else(|| format!("Key {code}"));
    held + &key.to_uppercase()
}
