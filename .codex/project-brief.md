# Dont Touch vlv

Native macOS input-lock app. User starts a lock intentionally, keyboard and mouse events are intercepted through an Accessibility-enabled event tap, and a configured sequence unlocks it.

## Product invariants

- Visible product name: `Dont Touch vlv`
- Version: `1.1.1`
- Default passcode: `vlv`
- UI languages: English and Spanish, represented by 🇺🇸 / 🇲🇽
- Local-first: no account, network calls, telemetry, remote unlock, or cloud sync
- Input lock is not a replacement for macOS login security

## Primary paths

- `Sources/DontTouchVLv/Services/LockController.swift`: event tap and passcode matching
- `Sources/DontTouchVLv/UI/LockScreenPresenter.swift`: post-unlock notification only
- `Sources/DontTouchVLv/UI/PreferencesView.swift`: settings and About UI
- `Sources/DontTouchVLv/Services/`: local lock, login-item, hotkey, idle, power, and sound services
- `scripts/package-app.sh`: app bundle and ad-hoc signing

## Validation

```bash
swift build
bash -n scripts/package-app.sh
git diff --check
```

Release artifacts use `./scripts/package-release.sh 1.1.1`; prepare the local SourceForge upload folder with `./scripts/prepare-sourceforge-release.sh 1.1.1`.

Manual acceptance needs packaged-app Accessibility permission, one lock/unlock cycle, a changed passcode, every attached display, and both languages.
