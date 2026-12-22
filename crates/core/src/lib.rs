//! Platform-independent logic of Dont Touch vlv.
//!
//! Everything here is pure and free of `unsafe`; the macOS integration lives in the other crates.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod activity;
mod keyboard;
mod link;
mod localization;
mod lock;
mod passcode;
mod schedule;
mod settings;
mod shortcut;

pub use activity::{
    decode_sessions, encode_sessions, group, now, Entry, Group, Kind, Session, REFERENCE_DATE,
};
pub use keyboard::{describe, flags, us_character, Layout};
pub use link::{Notice, Pane, Request};
pub use localization::{text, texts_json, Language, Text};
pub use lock::Lock;
pub use passcode::Passcode;
pub use schedule::Schedule;
pub use settings::{keys, IconPair, Settings, Sound, Theme, Toggle};
pub use shortcut::{modifiers, KeyPress, Shortcut};
