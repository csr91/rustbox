# RustBox — Claude Code Guidelines

## Git & GitHub
- Never commit, push, or create PRs unless explicitly asked
- When asked for a commit message, provide only the text — the user runs the command
- Branch strategy: TBD as the project grows

## Language
- All code in English: variable names, function names, module names, comments
- UI strings may be in Spanish
- Documentation in Spanish (docs/, README, ROADMAP)

## Design decisions
- Always ask before making structural decisions (architecture, new modules, dependencies, folder structure)
- Implementation details within an agreed structure can be decided freely

## Work style
- Never run long editing sessions without explicit permission
- Work is always planned as a bullet list, executed point by point
- One point at a time: agree, implement, review, then move to the next

## Documentation
- Document features after implementation, not during
- At the start of each work session, check if any existing docs are outdated

## Project structure
- `src/` — Rust core
- `docs/` — technical and functional documentation
- `CLAUDE.md` — this file
- `README.md` — user-facing description
- `ROADMAP.md` — planned features
- `CHANGELOG.md` — version history

## Stack
- Rust + Tauri (desktop)
- Tokio for async (later phases)
- HTML/CSS for Tauri frontend

## Core principle
The Rust core knows nothing about task domains. Its only job: receive a snippet, compile it inside a controlled boilerplate, execute it, return the output.
