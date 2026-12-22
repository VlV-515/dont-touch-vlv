# Quality rules

1. Keep unlock matching deterministic. Any rejected key must not reach other applications while lock is active.
2. Do not display, log, or export a passcode.
3. Block input on every display and preserve the center-screen unlock confirmation.
4. Keep user-visible strings in `crates/core/src/localization.rs`. Add English and Spanish together.
5. Validate source changes with build, shell syntax, and `git diff --check`; report manual GUI limits honestly.
6. Keep generated build artifacts ignored. Commit `Support/AppIcon.*` only when they change intentionally.
