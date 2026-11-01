# Dont Touch vlv

<p align="center">
  <img src="Assets/AppIcon-source.png" width="160" alt="Dont Touch vlv app icon">
</p>

<p align="center"><strong>Lock Mac input. Unlock with your own sequence.</strong></p>

<p align="center">
  <a href="https://github.com/VlV-515/dont-touch-vlv/releases/tag/v1.1.1">Download v1.1.1</a>
  · macOS 13+
  · MIT
</p>

Dont Touch vlv is a small, native, open-source macOS app for moments when your keyboard and mouse must stay still. Lock input before cleaning a keyboard, stepping away for a minute, or protecting a presentation; type your chosen sequence to unlock.

No account. No cloud. No telemetry. No complicated workflow.

## Why Dont Touch vlv

- Native SwiftUI + AppKit app, built for macOS 13+
- Blocks keyboard and mouse input through macOS Accessibility access
- Default unlock sequence: `vlv`
- Confirm and save a new unlock sequence in Security; letters and numbers, 3–32 characters
- Invisible lock: your screen stays normal while mouse and keyboard input are blocked
- Center-screen notification only after a correct unlock
- English and Spanish interface, with 🇺🇸 / 🇲🇽 language picker
- Configurable global lock shortcut, default `⌥⌘L`
- Automatic idle lock, enabled by default after 5 minutes
- Optional weekly schedule (days and hours) for automatic lock and keep-awake, with a countdown in the menu bar menu
- Optional launch at login, keep-awake power assertion, and local lock/unlock sounds
- Local activity history for each completed lock session, including blocked keys, shortcuts, clicks, and scroll attempts; the correct unlock sequence is never recorded
- Menu bar controls, About screen, GitHub and SourceForge links
- MIT licensed and easy to build locally

## See it in action

<p align="center">
  <img src="docs/images/menu-bar-controls.png" width="230" alt="Menu bar controls with Lock Now, Preferences, About, and Quit">
  <img src="docs/images/unlock-confirmation.png" width="520" alt="Centered unlocked confirmation over the desktop">
</p>

The menu bar keeps the essential actions close: lock immediately, open preferences, see app details, or quit. A successful unlock confirms that input is available again without exposing the entered sequence.

<p align="center">
  <img src="docs/images/preferences-general.png" width="48%" alt="General preferences for language, launch behavior, menu icon, and Accessibility">
  <img src="docs/images/preferences-security-passcode.png" width="48%" alt="Security preferences for setting an unlock passcode and global shortcut">
</p>

General settings keep the app local and practical. Security settings let you choose a typed unlock sequence and configure the global shortcut.

<p align="center">
  <img src="docs/images/preferences-security-controls.png" width="48%" alt="Security controls for automatic locking, sounds, and Lock Now">
  <img src="docs/images/preferences-activity.png" width="48%" alt="Local activity history for a completed lock session">
</p>

Set automatic inactivity locking and local sounds, then review completed lock sessions. Activity stays on this Mac; the correct unlock sequence is never recorded.

<p align="center">
  <img src="docs/images/preferences-about.png" width="520" alt="About Dont Touch vlv with project links">
</p>

## Important

This is an input lock, not a macOS login-screen or encryption tool. Keep your passcode memorable and test it before relying on the app. Blocking input requires granting Accessibility access to Dont Touch vlv in **System Settings → Privacy & Security → Accessibility**.

## Run it

```bash
swift build && ./scripts/package-app.sh && open "/Users/vlv/Sites/SideProjects/dont-touch-vlv/dist/Dont Touch vlv.app"
```

The packaged app is ad-hoc signed, not Developer ID signed or notarized. The first launch opens preferences; grant Accessibility access, confirm a new passcode only if changing `vlv`, then press **Lock Now**.

## Build from source

```bash
swift build
./scripts/package-app.sh
```

`scripts/package-app.sh` generates icon and local WAV sound assets, creates `dist/Dont Touch vlv.app`, and ad-hoc signs it.

## Links

- [GitHub repository](https://github.com/VlV-515/dont-touch-vlv)
- [SourceForge project](https://sourceforge.net/projects/dont-touch-vlv/)
- [VLV on GitHub](https://github.com/VlV-515)
- [MIT license](LICENSE)

## Documentation

- [Install and run](docs/installation.md)
- [Use safely](docs/usage.md)
- [Troubleshooting](docs/troubleshooting.md)
- [Feature roadmap](docs/roadmap.md)
- [Agent guidance](docs/agent-guidance.md)

## License

MIT © 2026 VLV
