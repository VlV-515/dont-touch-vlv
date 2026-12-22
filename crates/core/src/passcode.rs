//! The sequence that unlocks, reduced to what any keyboard can type.

const DEFAULT: &str = "vlv";

/// An unlock code: lowercase, without accents.
#[derive(Clone, PartialEq, Eq)]
pub struct Passcode(String);

/// Never prints the code.
impl std::fmt::Debug for Passcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Passcode(hidden)")
    }
}

impl Default for Passcode {
    fn default() -> Self {
        Self(DEFAULT.to_owned())
    }
}

impl Passcode {
    /// Checks a new code: 3 to 32 letters or numbers.
    ///
    /// Version 1 accepted letters that its lock could not read, such as `ñ`, and nobody could
    /// unlock with them. Accents are removed here and from every pressed key.
    ///
    /// ```
    /// use dtvlv_core::Passcode;
    /// assert_eq!(Passcode::new("Niño1").unwrap().as_str(), "nino1");
    /// assert!(Passcode::new("ab").is_none());
    /// assert!(Passcode::new("a b c").is_none());
    /// ```
    pub fn new(value: &str) -> Option<Self> {
        let code: String = value.chars().flat_map(char::to_lowercase).map(fold).collect();
        let valid = code.chars().all(|c| c.is_ascii_alphanumeric());
        (valid && (3..=32).contains(&code.len())).then_some(Self(code))
    }

    /// Reads a stored code, cleaned like version 1 did.
    pub fn from_stored(value: &str) -> Self {
        let code: String = value
            .chars()
            .flat_map(char::to_lowercase)
            .filter(|c| c.is_alphanumeric())
            .map(fold)
            .collect();
        if code.is_empty() {
            Self::default()
        } else {
            Self(code)
        }
    }

    /// The code itself.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether a Latin keyboard can type it. Locking with any other code would be a trap.
    pub fn is_typable(&self) -> bool {
        self.0.chars().all(|c| c.is_ascii_alphanumeric())
    }
}

/// Removes the accent of a lowercase Latin letter.
pub(crate) fn fold(c: char) -> char {
    match c {
        'à'..='å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ď' | 'đ' => 'd',
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
        'ĺ' | 'ļ' | 'ľ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
        'ŕ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => 's',
        'ţ' | 'ť' | 'ț' => 't',
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'ý' | 'ÿ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        other => other,
    }
}
