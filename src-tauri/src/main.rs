//! Preferences of Dont Touch vlv: one window, in a process that ends when it closes.
//!
//! The background app starts it with the section to show, see `crates/agent/src/preferences.rs`.
//! Started by hand, as in development, it works alone.
//!
//! All state changes happen on the main thread: Tauri runs synchronous commands and window events
//! there.
#![warn(clippy::undocumented_unsafe_blocks)]

mod commands;
mod model;
mod pages;
mod recorder;
mod window;

use std::io::{self, Write};
use std::thread;

use dtvlv_core::{Notice, Pane, Request};
use tauri::{AppHandle, Manager, RunEvent};

use model::Model;

fn main() {
    let requested = std::env::args().nth(1).and_then(|word| Pane::from_raw(&word));
    let app = tauri::Builder::default()
        .menu(window::menu)
        .invoke_handler(tauri::generate_handler![
            commands::state,
            commands::set_toggle,
            commands::set_idle_minutes,
            commands::set_icon,
            commands::set_sound,
            commands::play_sound,
            commands::set_schedule,
            commands::set_language,
            commands::set_theme,
            commands::set_passcode,
            commands::record,
            commands::clear_shortcut,
            commands::restore_shortcut,
            commands::lock_now,
            commands::request_accessibility,
            commands::sessions,
            commands::session,
            commands::clear_activity,
            commands::open_page,
        ])
        .setup(move |app| {
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let model = Model::load();
            model.sync_login_item();
            app.manage(model);
            window::show(app.handle(), requested);
            if requested.is_some() {
                follow_background_app(app.handle().clone());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the bundled configuration is valid");

    app.run(|app, event| {
        // macOS may send "open again" to either process.
        if let RunEvent::Reopen { .. } = event {
            window::show(app, None);
        }
    });
}

/// Shows the sections that the background app asks for, and quits when it does.
fn follow_background_app(app: AppHandle) {
    thread::spawn(move || {
        for line in io::stdin().lines().map_while(Result::ok) {
            if let Some(request) = Request::from_raw(&line) {
                let handle = app.clone();
                if app.run_on_main_thread(move || receive(&handle, request)).is_err() {
                    break;
                }
            }
        }
        app.exit(0);
    });
}

fn receive(app: &AppHandle, request: Request) {
    match request {
        Request::Show => window::show(app, None),
        Request::ShowGeneral => window::show(app, Some(Pane::General)),
        Request::ShowSecurity => window::show(app, Some(Pane::Security)),
        Request::ShowAbout => window::show(app, Some(Pane::About)),
        Request::ShortcutReady | Request::ShortcutTaken => {
            app.state::<Model>().set_shortcut_taken(request == Request::ShortcutTaken);
            commands::emit_state(app);
        }
    }
}

/// Reports to the background app. Failing means that it ended, and this process follows it.
fn notify(notice: Notice) {
    let _ = writeln!(io::stdout(), "{}", notice.raw_value());
}

/// Tells the background app and the interface about the current settings.
fn refresh(app: &AppHandle) {
    let recording = app.state::<Model>().is_recording();
    notify(if recording { Notice::Recording } else { Notice::Changed });
    commands::emit_state(app);
}
