# Instructions for coding agents (Codex, AGY/Gemini, Claude, others)

This branch (`rust-rewrite`) is rewriting DeckHand, a Windows 11 desk-control app (audio, monitors, scenes, tray, deck of tiles), from C#/.NET (`src/`) to Rust + Tauri 2 (`rust/`). Read `docs/rust/00-plan.md` first, then the task you were given.

## Hard rules

1. **Work on a branch.** Commit to your `rr/<task>` branch cut from `rust-rewrite`. Merge, push, tag or publish releases when the user asks. Never rewrite history that has been pushed.
2. **No real device writes.** Do not change volume, default devices, brightness, HDR, Bluetooth or run shortcuts on this machine. Tests use the simulated adapter. A Windows-API test may only read.
3. **Don't edit the C# app** in `src/` and `tests/` unless your task says so. Treat it as the reference implementation.
4. **Keep data compatible.** JSON files in `%LocalAppData%\DeckHand` (deck.json, window*.json, workflows, audio-sync.json) must load unchanged. Field names are PascalCase, as written by System.Text.Json.
5. **Protocol parity.** The host must follow `contracts/local-ipc-v1.md` exactly.
6. **No new global installs.** Use cargo and npm inside the project. Don't install system software.
7. **No attribution lines.** Commit messages, PR descriptions, release notes, docs and any other text must not contain `Co-Authored-By:` trailers, "Generated with ..." lines or similar AI-tool attribution.
8. **Finish with evidence.** Before your final message, run the checks named in your task and paste the results. If something fails or is skipped, say so plainly.

## Skills

Skills live in `.agents/skills/` (mirrored in `.claude/skills/`). Use them:
- `frontend-design` for any UI or visual work.
- `tauri-architecture`, `tauri-rust`, `tauri-frontend`, `tauri-security`, `tauri-setup`, `tauri-testing` for Tauri work.

## Toolchain

- Rust stable MSVC (1.101), at `%USERPROFILE%\.cargo\bin`.
- Node 24 + npm. pnpm and bun are not installed; use npm.
- VS 2022 Build Tools, Windows SDK 10.0.26100 and WebView2 are present.
- Crates: prefer `windows` (windows-rs) for Win32/COM/WinRT, `serde`/`serde_json`, `tokio` only where async is needed, and `thiserror` for errors.

## Style

- Small modules with clear names. Comments explain why, not what.
- No `unwrap()` on paths reachable from IPC or the UI.
- User-facing strings are Chinese (match the C# app). Code, comments and docs are English.
