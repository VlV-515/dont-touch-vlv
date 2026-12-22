# Dont Touch vlv

macOS input-lock app in Rust, with preferences in Tauri 2 and Svelte 5. User starts a lock intentionally, keyboard and mouse events are intercepted through an Accessibility-enabled event tap, and a configured sequence unlocks it.

## Product invariants

- Visible product name: `Dont Touch vlv`
- Version: `2.0.0`
- Default passcode: `vlv`
- UI languages: English and Spanish, represented by 🇺🇸 / 🇲🇽
- Local-first: no account, network calls, telemetry, remote unlock, or cloud sync
- Input lock is not a replacement for macOS login security

## Primary paths

- `crates/core/src/lock.rs`: code matching and activity rules
- `crates/agent/src/lock.rs`: event tap
- `crates/agent/src/main.rs`: when to lock and what to say when it cannot
- `src/components/`, `src-tauri/src/commands.rs`: Preferences
- `crates/macos/src/`: settings, activity file, permission, login item, and sounds
- `scripts/package-app.sh`: app bundle and ad-hoc signing

See `docs/architecture.md` for the two processes.

## Validation

Run the commands listed in `AGENTS.md`, and `git diff --check`. Releases follow `docs/release.md`.

Manual acceptance needs packaged-app Accessibility permission, one lock/unlock cycle, a changed passcode, every attached display, and both languages.
