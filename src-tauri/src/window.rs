//! The window itself.

use dtvlv_core::{text, Pane, Settings, Text, Theme};
use tauri::menu::{Menu, MenuBuilder, SubmenuBuilder};
use tauri::utils::config::Color;
use tauri::{
    AppHandle, Emitter, Manager, TitleBarStyle, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

use crate::model::Model;
use crate::recorder;

const LABEL: &str = "preferences";

/// Opens the window, or brings it to the front.
pub fn show(app: &AppHandle, pane: Option<Pane>) {
    if let Err(error) = try_show(app, pane) {
        eprintln!("preferences: {error}");
    }
}

fn try_show(app: &AppHandle, pane: Option<Pane>) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        if let Some(pane) = pane {
            window.emit("pane", pane.raw_value())?;
        }
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let settings = app.state::<Model>().settings();
    let page = format!("index.html#{}", pane.unwrap_or(Pane::General).raw_value());
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(page.into()))
        .title(title(&settings))
        .inner_size(840.0, 700.0)
        .resizable(false)
        .maximizable(false)
        .center()
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .theme(window_theme(settings.theme))
        // Shown until the page paints: the background of the theme in `src/app.css`.
        .background_color(match settings.theme {
            Theme::Light => Color(0xfc, 0xfc, 0xfc, 0xff),
            Theme::Dark | Theme::System => Color(0x0b, 0x0e, 0x14, 0xff),
        })
        .build()?;
    let handle = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Focused(false) | WindowEvent::Destroyed) {
            cancel_recording(&handle);
        }
    });
    window.set_focus()
}

fn title(settings: &Settings) -> &'static str {
    text(settings.language, Text::Preferences).trim_end_matches('.')
}

fn window_theme(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::Dark => Some(tauri::Theme::Dark),
        Theme::Light => Some(tauri::Theme::Light),
        Theme::System => None,
    }
}

/// Ends a recording whose window lost focus.
fn cancel_recording(app: &AppHandle) {
    let model = app.state::<Model>();
    if model.is_recording() {
        recorder::stop();
        model.set_recording(false);
        crate::refresh(app);
    }
}

/// Applies the title and theme of the settings to the window, if it is open.
pub fn update(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let settings = app.state::<Model>().settings();
        let result = window
            .set_title(title(&settings))
            .and_then(|()| window.set_theme(window_theme(settings.theme)));
        if let Err(error) = result {
            eprintln!("preferences: {error}");
        }
    }
}

/// Never visible in a menu bar app, but it gives the window ⌘W and the text fields copy and paste.
pub fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let window = SubmenuBuilder::new(app, "Window").close_window().minimize().build()?;
    let edit = SubmenuBuilder::new(app, "Edit")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .build()?;
    MenuBuilder::new(app).items(&[&window, &edit]).build()
}
