# From Swift to Rust

Version 2.0.0 replaces SwiftUI and AppKit with Rust, and Preferences with Tauri 2 and Svelte 5. The plan followed the `migrate-to-rust` skill in `.claude/skills`. Two of its steps do not apply: SIMD and profile-guided optimization, because the app has no heavy loop. `unsafe` stays out of `crates/core`; the other crates need it to call macOS.

## Where things went

| Swift | Rust |
| --- | --- |
| `LockController` | `lock.rs`, `passcode.rs`, and `keyboard.rs` in `core`; `lock.rs` in `agent` |
| `ActivityStore` | `activity.rs` in `core` and `macos` |
| `SettingsStore` | `settings.rs` and `schedule.rs` in `core`; `store.rs` in `macos` |
| `GlobalHotKeyController` | `shortcut.rs` in `core`, `hotkey.rs` in `agent`, `recorder.rs` in `src-tauri` |
| `Localization` | `localization.rs` in `core` |
| `IdleLockMonitor`, `KeepAwakeController` | `idle.rs` and `power.rs` in `agent` |
| `SoundController`, `LoginItemController` | `sound.rs` and `login_item.rs` in `macos` |
| `LockScreenPresenter`, `AppDelegate` | `overlay.rs`, `status_item.rs`, and `main.rs` in `agent` |
| `PreferencesView` | `src` and `src-tauri` |

## Same results

`harness` compiles the Swift logic with a small program that prints its answers. `cargo run -p dtvlv-core --example parity 400` prints the answers of the Rust logic for the same random cases. Compared in four time zones, with daylight saving changes:

| | Cases | Differences |
| --- | ---: | ---: |
| Schedule: active or not, and next change | 1,600 | 0 |
| Lock: unlock and activity for random keys | 1,600 | 0 |
| Names of keys in the activity | 4,128 | 0 |
| Names of shortcuts | 2,064 | 304, on purpose |
| Codes accepted | 11 | 4, on purpose |

Shortcuts show the symbol of arrows and other special keys, where Swift showed a number. Codes with accents are saved without them, and letters that a keyboard cannot type here are rejected. The keypad is not in the comparison, because version 1 did not read it.

To repeat it, copy the files of `legacy/swift/Sources`, except `DontTouchVLvMain.swift`, to a folder, apply `harness/sources.patch`, add `harness/main.swift`, and compile everything with `swiftc`.
