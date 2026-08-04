# Dont Touch vlv

<p align="center">
  <img src="Assets/AppIcon-source.png" width="160" alt="Dont Touch vlv app icon">
</p>

<p align="center"><strong>Lock Mac input. Unlock with your own sequence.</strong></p>

Dont Touch vlv is a small, native, open-source macOS app for moments when your keyboard and mouse must stay still. Lock input before cleaning a keyboard, stepping away for a minute, or protecting a presentation; type your chosen sequence to unlock.

No account. No cloud. No telemetry. No complicated workflow.

## Why Dont Touch vlv

- Native SwiftUI + AppKit app, built for macOS 13+
- Blocks keyboard and mouse input through macOS Accessibility access
- Default unlock sequence: `vlv`
- Change the sequence in Security settings; letters and numbers, 3–32 characters
- Full-screen lock view on every display
- Center-screen unlock notification inspired by Screen size vlv
- English and Spanish interface, with 🇺🇸 / 🇲🇽 language picker
- Menu bar controls, About screen, GitHub and SourceForge links
- MIT licensed and easy to build locally

## Important

This is an input lock, not a macOS login-screen or encryption tool. Keep your passcode memorable and test it before relying on the app. Blocking input requires granting Accessibility access to Dont Touch vlv in **System Settings → Privacy & Security → Accessibility**.

## Run it

```bash
swift build && ./scripts/package-app.sh && open "/Users/vlv/Sites/SideProjects/dont-touch-vlv/dist/Dont Touch vlv.app"
```

The packaged app is ad-hoc signed for local use. The first launch opens preferences; grant Accessibility access, optionally change `vlv`, then press **Lock Now**.

## Build from source

```bash
swift build
./scripts/package-app.sh
```

`scripts/package-app.sh` generates the macOS icon, creates `dist/Dont Touch vlv.app`, and ad-hoc signs it.

## Links

- [GitHub repository](https://github.com/VlV-515/dont-touch-vlv)
- [Planned SourceForge mirror](https://sourceforge.net/projects/dont-touch-vlv/)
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
