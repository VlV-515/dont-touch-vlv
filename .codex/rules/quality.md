# Quality rules

1. Keep unlock matching deterministic. Any rejected key must not reach other applications while lock is active.
2. Do not display, log, or export a passcode.
3. Preserve full-screen, all-display coverage and center-screen unlock confirmation.
4. Use `SettingsStore.t(_:)` for user-visible strings. Add English and Spanish together.
5. Validate source changes with build, shell syntax, and `git diff --check`; report manual GUI limits honestly.
6. Keep generated build artifacts ignored. Commit icon sources, iconset, and `.icns` only when they change intentionally.
