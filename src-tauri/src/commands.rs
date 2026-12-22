//! What the interface can ask for. Every change goes through here and comes back as `state`.

use std::collections::BTreeMap;

use block2::RcBlock;
use chrono::Local;
use dtvlv_core::{
    group, Group, IconPair, KeyPress, Language, Notice, Passcode, Settings, Shortcut, Sound, Theme,
    Toggle,
};
use dtvlv_macos::login_item::{self, LoginItem};
use dtvlv_macos::{accessibility, activity, sound};
use objc2_foundation::NSOperationQueue;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::model::Model;
use crate::pages::Page;
use crate::{recorder, window};

/// Everything the interface shows, except the unlock code. Mirrored in `src/lib/types.ts`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    language: &'static str,
    theme: &'static str,
    icon: &'static str,
    toggles: BTreeMap<&'static str, bool>,
    idle_minutes: u8,
    /// Symbols of the shortcut; empty when there is none.
    shortcut: Vec<String>,
    recording: bool,
    shortcut_taken: bool,
    lock_sound: &'static str,
    unlock_sound: &'static str,
    schedule: ScheduleState,
    trusted: bool,
    login_item: LoginItem,
    login_error: bool,
    version: String,
}

/// The schedule, in both directions. `active` only goes out.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScheduleState {
    enabled: bool,
    /// 1 is Sunday and 7 is Saturday.
    days: Vec<i64>,
    /// Minutes since midnight.
    start: i64,
    end: i64,
    #[serde(skip_deserializing)]
    active: bool,
}

/// A session in the list.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    id: String,
    /// Seconds since 2001, like every date of the activity.
    started_at: f64,
    ended_at: Option<f64>,
}

/// The list of sessions.
#[derive(Clone, Debug, Serialize)]
pub struct Activity {
    sessions: Vec<Summary>,
    /// An unreadable file was set aside, or still is in its place.
    damaged: bool,
}

fn snapshot(app: &AppHandle) -> State {
    let model = app.state::<Model>();
    let settings = model.settings();
    let schedule = &settings.schedule;
    State {
        language: settings.language.raw_value(),
        theme: settings.theme.raw_value(),
        icon: settings.icon.raw_value(),
        toggles: Toggle::ALL.iter().map(|t| (t.raw_value(), settings.is_on(*t))).collect(),
        idle_minutes: settings.idle_minutes(),
        shortcut: settings.shortcut.map(|s| s.display_parts()).unwrap_or_default(),
        recording: model.is_recording(),
        shortcut_taken: model.is_shortcut_taken(),
        lock_sound: settings.lock_sound.raw_value(),
        unlock_sound: settings.unlock_sound.raw_value(),
        schedule: ScheduleState {
            enabled: schedule.enabled,
            days: schedule.days().into_iter().map(i64::from).collect(),
            start: schedule.start().into(),
            end: schedule.end().into(),
            active: schedule.allows(&Local::now()),
        },
        trusted: accessibility::is_trusted(),
        login_item: login_item::status(),
        login_error: model.has_login_error(),
        version: app.package_info().version.to_string(),
    }
}

/// Sends the state to the preferences window, if it is open.
pub fn emit_state(app: &AppHandle) {
    if !app.webview_windows().is_empty() {
        if let Err(error) = app.emit("state", snapshot(app)) {
            eprintln!("state: {error}");
        }
    }
}

fn update(app: &AppHandle, change: impl FnOnce(&mut Settings)) {
    app.state::<Model>().update(change);
    crate::refresh(app);
}

fn known<T>(value: Option<T>, name: &str) -> Result<T, String> {
    value.ok_or_else(|| format!("unknown value: {name}"))
}

#[tauri::command]
pub fn state(app: AppHandle) -> State {
    snapshot(&app)
}

#[tauri::command]
pub fn set_toggle(app: AppHandle, key: &str, on: bool) -> Result<(), String> {
    let toggle = known(Toggle::from_raw(key), key)?;
    let model = app.state::<Model>();
    model.update(|s| s.set_toggle(toggle, on));
    if toggle == Toggle::LaunchAtLogin {
        model.sync_login_item();
        if model.has_login_error() {
            model.update(|s| s.set_toggle(toggle, !on));
        }
    }
    crate::refresh(&app);
    Ok(())
}

#[tauri::command]
pub fn set_idle_minutes(app: AppHandle, minutes: i64) {
    update(&app, |s| s.set_idle_minutes(minutes));
}

#[tauri::command]
pub fn set_icon(app: AppHandle, icon: &str) -> Result<(), String> {
    let icon = known(IconPair::from_raw(icon), icon)?;
    update(&app, |s| s.icon = icon);
    Ok(())
}

/// Changes the sound of an event, and plays it.
#[tauri::command]
pub fn set_sound(app: AppHandle, unlock: bool, sound: &str) -> Result<(), String> {
    let new = known(Sound::from_raw(sound), sound)?;
    update(&app, |s| *(if unlock { &mut s.unlock_sound } else { &mut s.lock_sound }) = new);
    sound::play(new);
    Ok(())
}

#[tauri::command]
pub fn play_sound(sound: &str) -> Result<(), String> {
    sound::play(known(Sound::from_raw(sound), sound)?);
    Ok(())
}

#[tauri::command]
pub fn set_schedule(app: AppHandle, schedule: ScheduleState) {
    update(&app, |s| {
        s.schedule.enabled = schedule.enabled;
        s.schedule.set_days(&schedule.days);
        s.schedule.set_start(schedule.start);
        s.schedule.set_end(schedule.end);
    });
}

#[tauri::command]
pub fn set_language(app: AppHandle, language: &str) -> Result<(), String> {
    let language = known(Language::from_raw(language), language)?;
    update(&app, |s| s.language = language);
    window::update(&app);
    Ok(())
}

#[tauri::command]
pub fn set_theme(app: AppHandle, theme: &str) -> Result<(), String> {
    let theme = known(Theme::from_raw(theme), theme)?;
    update(&app, |s| s.theme = theme);
    window::update(&app);
    Ok(())
}

/// Saves a new unlock code; false when it is not valid.
#[tauri::command]
pub fn set_passcode(app: AppHandle, code: &str) -> bool {
    let Some(code) = Passcode::new(code) else { return false };
    update(&app, |s| s.passcode = code);
    true
}

/// Starts or cancels the recording of the shortcut.
#[tauri::command]
pub fn record(app: AppHandle, on: bool) {
    recorder::stop();
    app.state::<Model>().set_recording(on);
    if on {
        let app = app.clone();
        recorder::start(move |press| finish_recording(&app, press));
    }
    crate::refresh(&app);
}

/// Runs inside the event callback, so it only schedules the work: that work removes the monitor
/// that is calling us.
fn finish_recording(app: &AppHandle, press: KeyPress) {
    if press == KeyPress::Ignore {
        return;
    }
    let app = app.clone();
    let finish = RcBlock::new(move || {
        let model = app.state::<Model>();
        if !model.is_recording() {
            return;
        }
        recorder::stop();
        model.set_recording(false);
        if let KeyPress::Accept(shortcut) = press {
            model.update(|s| s.shortcut = Some(shortcut));
        }
        crate::refresh(&app);
    });
    // SAFETY: the main queue runs the block on the main thread, where it was created.
    unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&finish) };
}

#[tauri::command]
pub fn clear_shortcut(app: AppHandle) {
    update(&app, |s| s.shortcut = None);
}

#[tauri::command]
pub fn restore_shortcut(app: AppHandle) {
    update(&app, |s| s.shortcut = Some(Shortcut::DEFAULT));
}

/// The background app locks, and closes this window if it could.
#[tauri::command]
pub fn lock_now() {
    crate::notify(Notice::Lock);
}

#[tauri::command]
pub fn request_accessibility() {
    accessibility::request();
}

/// Reads the activity file.
#[tauri::command]
pub fn sessions(app: AppHandle) -> Activity {
    let summary = |s: &dtvlv_core::Session| Summary {
        id: s.id.clone(),
        started_at: s.started_at,
        ended_at: s.ended_at,
    };
    let list = app.state::<Model>().read_sessions(|all| all.iter().map(summary).collect());
    let damaged = list.is_err() || activity::has_damaged_copy(&activity::standard());
    Activity { sessions: list.unwrap_or_default(), damaged }
}

/// The events of a session.
#[tauri::command]
pub fn session(app: AppHandle, id: &str) -> Vec<Group> {
    app.state::<Model>().sessions(|all| {
        all.iter().find(|s| s.id == id).map(|s| group(&s.entries)).unwrap_or_default()
    })
}

#[tauri::command]
pub fn clear_activity() -> Result<(), String> {
    activity::clear(&activity::standard()).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn open_page(page: Page) {
    page.open();
}
