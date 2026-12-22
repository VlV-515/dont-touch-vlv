# Architecture

Dont Touch vlv is a menu bar app with two executables in one bundle.

- The **background app** (`Dont-Touch-vlv`, in `crates/agent`) is what macOS opens. It is native, without Tauri or a web view.
- **`preferences`** (`src-tauri` and `src`) is the window. It opens when needed and ends when it closes, so macOS takes back its memory.

They write words to each other, one per line, defined in `crates/core/src/link.rs`:

| Direction | Words | Effect |
| --- | --- | --- |
| To Preferences | `show`, `show-general`, `show-security`, `show-about` | Shows the window, in a section if there is one |
| To Preferences | `shortcut-ready`, `shortcut-taken` | Whether macOS accepted the shortcut |
| To the background app | `changed` | Reads the settings again and applies them |
| To the background app | `recording` | Suspends the shortcut while a new one is recorded |
| To the background app | `lock` | Locks |

Settings travel through `NSUserDefaults`, and only Preferences write them. When a process ends, its pipes close: Preferences quit, or the background app registers the shortcut again.

## The lock

`crates/agent/src/lock.rs` creates an event tap on its own thread and swallows every event. Nothing else runs there, because macOS turns off a tap that answers slowly. The rules are in `crates/core/src/lock.rs`: which keys type the code, what the activity keeps, and removing what was typed of the code from it.

- The thread checks every second that macOS did not turn off the tap. If it cannot be turned on again, as when the permission is removed, the lock ends.
- The code is matched by key position and the keyboard layout that was active when the lock started.
- The app does not start a lock while macOS hides the keys, as in a password field: the code could not be read. A field that appears later is not detected.
- Quitting the app ends the lock.

## Compatibility

Version 2 keeps the bundle ID, the keys and formats of the settings, and the activity file at `~/Library/Application Support/Dont Touch vlv/activity.json`. A file that cannot be read is renamed to `activity.damaged.json`.

The unlock code is stored as plain text in the settings, as in version 1.

## Interface

`src/lib/app.svelte.ts` holds the state that Rust sends, `src/lib/logic.ts` the rules without a screen, and `src/lib/demo.ts` fictional data to review the interface in a browser with `npm run dev`. Texts live in `crates/core/src/localization.rs`.
