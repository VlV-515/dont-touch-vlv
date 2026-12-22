---
name: dont-touch-vlv-development
description: Maintain Dont Touch vlv, a macOS input-lock application in Rust, Tauri, and Svelte.
---

# Dont Touch vlv development

Use for changes in this repository.

## Workflow

1. Read `AGENTS.md` and `.codex/project-brief.md`.
2. Keep implementation local-first and English-facing; add Spanish translations for new UI copy.
3. Run the validation commands of `AGENTS.md`, and `git diff --check`.
4. Package only when needed with `./scripts/package-app.sh`.
5. Treat a global event-tap change as requiring manual packaged-app verification with Accessibility permission.
6. Make a focused local commit after a completed stage when requested.

## Security boundary

Do not claim application input locking prevents force quit, protects files, replaces the macOS login screen, or survives termination. Do not create recovery channels, remote control, cloud sync, or monitoring without explicit approval.
