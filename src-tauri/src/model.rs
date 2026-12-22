//! The state behind the interface.

use std::sync::{Mutex, MutexGuard, PoisonError};

use dtvlv_core::{Session, Settings, Toggle};
use dtvlv_macos::{activity, login_item, store::Store};

/// Settings plus what is only known while the window is open.
pub struct Model(Mutex<Inner>);

struct Inner {
    settings: Settings,
    recording: bool,
    shortcut_taken: bool,
    login_error: bool,
    sessions: Vec<Session>,
}

impl Model {
    /// Reads the stored preferences.
    pub fn load() -> Self {
        Self(Mutex::new(Inner {
            settings: Store::standard().load(),
            recording: false,
            shortcut_taken: false,
            login_error: false,
            sessions: Vec::new(),
        }))
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A copy of the settings.
    pub fn settings(&self) -> Settings {
        self.inner().settings.clone()
    }

    /// Changes the settings and saves what changed.
    pub fn update(&self, change: impl FnOnce(&mut Settings)) {
        let mut inner = self.inner();
        let before = inner.settings.clone();
        change(&mut inner.settings);
        Store::standard().save_changes(&before, &inner.settings);
    }

    /// Whether a shortcut is being recorded.
    pub fn is_recording(&self) -> bool {
        self.inner().recording
    }

    /// Starts or ends a recording.
    pub fn set_recording(&self, on: bool) {
        self.inner().recording = on;
    }

    /// Whether macOS rejected the shortcut.
    pub fn is_shortcut_taken(&self) -> bool {
        self.inner().shortcut_taken
    }

    /// Keeps the answer of the background app.
    pub fn set_shortcut_taken(&self, taken: bool) {
        self.inner().shortcut_taken = taken;
    }

    /// Whether the last change of the login item failed.
    pub fn has_login_error(&self) -> bool {
        self.inner().login_error
    }

    /// Makes macOS match the "launch at login" preference.
    pub fn sync_login_item(&self) {
        let mut inner = self.inner();
        let result = login_item::set(inner.settings.is_on(Toggle::LaunchAtLogin));
        inner.login_error = result.inspect_err(|error| eprintln!("login item: {error}")).is_err();
    }

    /// Reads the activity again and runs `read` on it.
    pub fn read_sessions<T>(&self, read: impl FnOnce(&[Session]) -> T) -> std::io::Result<T> {
        let mut inner = self.inner();
        inner.sessions = activity::load(&activity::standard())?;
        Ok(read(&inner.sessions))
    }

    /// Runs `read` on the activity that was read last.
    pub fn sessions<T>(&self, read: impl FnOnce(&[Session]) -> T) -> T {
        read(&self.inner().sessions)
    }
}
