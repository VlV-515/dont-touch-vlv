//! Runs Preferences in the `preferences` binary, next to this one.
//!
//! It exits with its window, and macOS then takes back all the memory of the web view. Both sides
//! write words of `dtvlv_core`, one per line. When either process dies, its pipes close: this app
//! then restores the shortcut, and Preferences quits.

use std::cell::RefCell;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::thread;

use dtvlv_core::{Notice, Pane, Request};
use objc2::MainThreadMarker;

use crate::{hotkey, By};

thread_local! {
    static CHILD: RefCell<Option<Child>> = const { RefCell::new(None) };
}

/// Opens Preferences, or brings them to the front. Without a section they keep the current one.
pub fn show(pane: Option<Pane>) {
    let request = match pane {
        None => Request::Show,
        Some(Pane::General) => Request::ShowGeneral,
        Some(Pane::Security) => Request::ShowSecurity,
        Some(Pane::About) => Request::ShowAbout,
    };
    // Writing fails when the process already ended; a new one takes its place.
    if !tell(request) {
        match open(pane.unwrap_or(Pane::General)) {
            Ok(()) => tell_shortcut(),
            Err(error) => eprintln!("preferences: {error}"),
        }
    }
}

/// Sends a word to Preferences; false when they are not open.
pub fn tell(request: Request) -> bool {
    CHILD.with_borrow_mut(|child| {
        let input = child.as_mut().and_then(|child| child.stdin.as_mut());
        input.is_some_and(|input| writeln!(input, "{}", request.raw_value()).is_ok())
    })
}

/// Says whether macOS accepted the shortcut.
pub fn tell_shortcut() {
    tell(if hotkey::is_rejected() { Request::ShortcutTaken } else { Request::ShortcutReady });
}

/// Closes Preferences: they quit when their input ends.
pub fn close() {
    CHILD.with_borrow_mut(|child| child.as_mut().and_then(|child| child.stdin.take()));
}

fn open(pane: Pane) -> std::io::Result<()> {
    let mut child = Command::new(std::env::current_exe()?.with_file_name("preferences"))
        .arg(pane.raw_value())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let id = child.id();
    let output = child.stdout.take().expect("the output is piped");
    CHILD.set(Some(child));
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if let Some(notice) = Notice::from_raw(&line) {
                crate::on_main(move |mtm| receive(notice, mtm));
            }
        }
        crate::on_main(move |mtm| closed(id, mtm));
    });
    Ok(())
}

fn receive(notice: Notice, mtm: MainThreadMarker) {
    match notice {
        Notice::Changed => crate::reload(mtm, false),
        Notice::Recording => crate::reload(mtm, true),
        Notice::Lock => crate::lock(By::User),
    }
}

/// The process ended, perhaps in the middle of a recording.
fn closed(id: u32, mtm: MainThreadMarker) {
    let ended = CHILD.with_borrow_mut(|child| child.take_if(|child| child.id() == id));
    if let Some(mut child) = ended {
        // It is about to exit. Waiting lets the system forget it.
        thread::spawn(move || child.wait());
        crate::reload(mtm, false);
    }
}
