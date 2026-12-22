<div align="center">

<img src="Support/AppIcon.png" width="148" alt="Dont Touch vlv icon: a golden key with a closed eye, and three colored touches that stop above it">

# Dont Touch vlv

**Lock the keyboard and mouse. Type your code to get them back.**

For cleaning the keyboard, leaving a presentation alone, or stepping away for a minute.<br>
Free, open source, and local.

[**Download v2.0.0**](https://github.com/VlV-515/dont-touch-vlv/releases/tag/v2.0.0) · [Install](#install) · [What's new](.github/release-notes/v2.0.0.md) · [SourceForge](https://sourceforge.net/projects/dont-touch-vlv/)

<img alt="Version 2.0.0" src="https://img.shields.io/badge/version-2.0.0-E6B450?style=flat-square&labelColor=0B0E14">
<img alt="macOS 13 or newer" src="https://img.shields.io/badge/macOS-13%2B-73B8FF?style=flat-square&logo=apple&logoColor=white&labelColor=0B0E14">
<img alt="Built with Rust and Tauri 2" src="https://img.shields.io/badge/Rust-Tauri%202-F26D78?style=flat-square&logo=rust&logoColor=white&labelColor=0B0E14">
<img alt="MIT license" src="https://img.shields.io/badge/license-MIT-7FD962?style=flat-square&labelColor=0B0E14">

<img src="docs/assets/readme/demo.webp" width="760" alt="The sections of Preferences, in the dark and light themes">

</div>

## How it works

1. Press `⌥⌘L`, or choose **Lock Now** in the menu bar.
2. The screen stays as it is, but keys, clicks, scrolling, and media keys do nothing.
3. Type your code. There is no field to click. The code is `vlv` until you change it.

<p align="center">
  <img src="docs/assets/readme/unlocked-dark.png" width="260" alt="Unlocked notice in the dark theme">
  <img src="docs/assets/readme/unlocked-light.png" width="260" alt="Unlocked notice in the light theme">
</p>

## Features

- **Your code.** 3 to 32 letters and numbers. Capitals and accents do not matter.
- **Your shortcut.** Record another one, or clear it.
- **Locks by itself** after 1 to 60 minutes without use, if you want.
- **Keeps the Mac awake** while it runs, if you want.
- **Weekly schedule** for the automatic lock and keep-awake. The menu shows the time left.
- **Activity.** See what was pressed during each lock. It stays on your Mac, and the correct code is never saved.
- **Sounds, five menu bar icons, and start at login.**
- **Dark, light, or system theme**, with the Ayu palette.
- **English and Spanish.**
- **Private.** No account, cloud, or telemetry.

<p align="center">
  <img src="docs/assets/readme/activity-dark.png" width="49%" alt="Activity: the sessions, and what was pressed in one of them">
  <img src="docs/assets/readme/schedule-light.png" width="49%" alt="Schedule: days and hours, in the light theme">
</p>
<p align="center">
  <img src="docs/assets/readme/security-dark.png" width="49%" alt="Security: code, shortcut, automatic lock, and sounds">
  <img src="docs/assets/readme/general-light.png" width="49%" alt="General: permission, language, theme, and menu bar icon, in the light theme">
</p>

> **This is not a security lock.** It does not replace the macOS login screen or disk encryption, and someone can still turn the Mac off. If you forget the code, restart the Mac: the lock does not survive a restart.

## Install

1. Download `Dont-Touch-vlv-2.0.0-macos-arm64-unsigned.zip` from the [release](https://github.com/VlV-515/dont-touch-vlv/releases/tag/v2.0.0) or from [SourceForge](https://sourceforge.net/projects/dont-touch-vlv/).
2. Unzip it and move `Dont Touch vlv.app` to `/Applications`.
3. The app is not notarized by Apple. If macOS stops it, Control-click it and choose **Open**, or allow it in **System Settings > Privacy & Security**.
4. In **General**, choose **Open Accessibility Settings** and turn on Dont Touch vlv. macOS needs this to block input.

The download is for Macs with Apple silicon. On an Intel Mac, build from source.

**Updating from version 1?** Your settings and activity stay. Quit the old version first. If the app does not lock, remove it from the Accessibility list and add it again: macOS ties the permission to each build.

More help: [installation](docs/installation.md), [use](docs/usage.md), [troubleshooting](docs/troubleshooting.md).

## Performance

Input comes back in about 1 ms after the last key of the code, against 29 ms in version 1. In the background the app uses 13 MB, against 16 MB. The app is larger, and Preferences use more memory while open. [See all the measurements](docs/performance.md).

## Development

You need macOS 13, a current stable Rust, Node.js 22, and the Xcode Command Line Tools.

```bash
npm ci
npm run check && npm test
cargo test --workspace
./scripts/package-app.sh
```

| Folder | Contents |
| --- | --- |
| `crates/core` | Rules without `unsafe`: code, activity, schedule, shortcut, texts |
| `crates/agent` | The background app: lock, shortcut, idle time, menu bar |
| `crates/macos` | macOS services that both processes use |
| `src-tauri`, `src` | Preferences, in Tauri and Svelte |
| `legacy/swift` | The last Swift version, 1.1.1 |

See [architecture](docs/architecture.md), [migration from Swift](docs/migration/parity.md), and [releases](docs/release.md).

## License

[MIT](LICENSE) © 2026 VLV
