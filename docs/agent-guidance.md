# Agent guidance

This project includes repository guidance for AI coding agents:

- [`AGENTS.md`](../AGENTS.md): required product and workflow constraints
- [Project brief](../.codex/project-brief.md): architecture and invariants
- [Quality rules](../.codex/rules/quality.md): behavioral and validation rules
- [Development skill](../.codex/skills/dont-touch-vlv-development/SKILL.md): repeatable maintenance workflow

Agents must preserve the local-only security boundary, avoid unapproved bypasses, validate with the commands in `AGENTS.md`, package through `./scripts/package-app.sh`, and state when global input, shortcuts, idle lock, power assertions, and sounds have not been manually tested in the packaged application.
