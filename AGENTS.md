- Always use the local `caveman` skill in `ultra` mode for this project.

# Dont Touch vlv project guide

- Product-facing code, documentation, commit messages, and release material are English.
- Preserve `Dont Touch vlv` for visible branding. Keep repository slug `dont-touch-vlv`, bundle ID `dev.vlv.donttouchvlv`, and Swift target `DontTouchVLv` unless scope explicitly expands.
- This is a native macOS SwiftPM app. Validate with `swift build`; never use `ng serve`.
- Package with `./scripts/package-app.sh`. It must create `dist/Dont Touch vlv.app` and retain ad-hoc signing unless release scope explicitly requests Developer ID signing/notarization.
- Input blocking needs Accessibility permission. Never claim global input behavior is visually or manually verified from a successful build alone.
- Do not add a hidden bypass, remote unlock, telemetry, cloud sync, or passcode recovery without explicit product approval.
- Make focused local commits after each completed implementation stage. Do not push, publish, or upload SourceForge artifacts without explicit authorization.
