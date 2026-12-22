//! What the background app and the Preferences process tell each other, one word per line.

use crate::settings::named;

named! {
    /// A section of Preferences that the background app can open.
    Pane { General "general", Security "security", About "about" }
}

named! {
    /// What the background app tells Preferences while they are open.
    ///
    /// `Show` keeps the current section; the next three choose one. The last two answer whether macOS accepted the shortcut.
    Request {
        Show "show",
        ShowGeneral "show-general",
        ShowSecurity "show-security",
        ShowAbout "show-about",
        ShortcutReady "shortcut-ready",
        ShortcutTaken "shortcut-taken",
    }
}

named! {
    /// What Preferences reports to the background app.
    ///
    /// `Changed`: the stored settings changed, or a recording ended. `Recording`: the current
    /// shortcut must let key presses through. `Lock`: the user pressed Lock Now.
    Notice { Changed "changed", Recording "recording", Lock "lock" }
}
