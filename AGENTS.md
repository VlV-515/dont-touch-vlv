- Always use the local `caveman` skill in `ultra` mode for this project.

# Dont Touch vlv project guide

- Product-facing code, documentation, commit messages, and release material are English.
- Preserve `Dont Touch vlv` for visible branding. Keep repository slug `dont-touch-vlv` and bundle ID `dev.vlv.donttouchvlv` unless scope explicitly expands.
- This is a macOS app in Rust, with preferences in Tauri 2 and Svelte 5. Read [docs/architecture.md](docs/architecture.md) before changing how the two processes talk.
- `legacy/swift` keeps version 1.1.1. Do not change it.
- Keep `crates/core` free of `unsafe` and of macOS calls. Other crates state why each `unsafe` block is sound.
- Keep the keys and formats of the stored preferences and of the activity file: people update from version 1.
- The Ayu palette lives in `src/app.css`, the same as Nexus. The native notice repeats it in `crates/agent/src/overlay.rs`.
- Validate with `npm run check`, `npm test`, `cargo test --workspace`, and `cargo clippy --workspace --all-targets -- -D warnings`.
- After changing a text in `crates/core/src/localization.rs`, run `cargo run -p dtvlv-core --example texts > src/lib/texts.json`.
- Package with `./scripts/package-app.sh`. It must create `dist/Dont Touch vlv.app` and retain ad-hoc signing unless release scope explicitly requests Developer ID signing/notarization.
- Input blocking needs Accessibility permission, and macOS ties it to each ad-hoc signed build. Never claim global input behavior is visually or manually verified from a successful build alone.
- Do not add a hidden bypass, remote unlock, telemetry, cloud sync, or passcode recovery without explicit product approval.
- Make focused local commits after each completed implementation stage. Do not push, publish, or upload SourceForge artifacts without explicit authorization.
