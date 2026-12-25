# DeckHand Rust rewrite — orchestration plan

Branch: `rust-rewrite` (from `main` @ e852b0f, the C# baseline). Conductor: Claude. Workers: Codex, AGY (Gemini).

## Goals

1. Same features as the C# app (control surface, deck editor, studio, tray flyout, scenes/actions, comms-device sync, cycle-output tile).
2. Lighter: background host ≤ 15 MB working set and ~0% idle CPU (event-driven, no polling loops); UI windows are destroyed when hidden, not kept alive.
3. A new, modern UI in Tauri 2 + Svelte 5 + TypeScript, designed with the `frontend-design` skill.
4. Existing user data keeps working: `%LocalAppData%\DeckHand\deck.json`, workflow and window JSON, `audio-sync.json`.

## Architecture

```
rust/
  Cargo.toml                 workspace
  crates/deckhand-core       models, validation (DeckStore rules), command service, scenes. Pure Rust, no Windows APIs.
  crates/deckhand-win        windows-rs adapters: audio + comms sync, displays (DDC/CI, SDR white level), bluetooth, metrics, shortcuts
  crates/deckhand-host       binary: single instance, named-pipe server, tray, event-driven state
  app/                       Tauri 2 app (UI process only). src-tauri talks to the host over the pipe.
```

- **Drop-in host.** `deckhand-host` speaks `contracts/local-ipc-v1.md` byte-for-byte (4-byte LE length + UTF-8 JSON, PascalCase fields, same pipe name, same mutex). The C# UI can run against the Rust host, and the C# FoundationChecks protocol cases become the parity test.
- **Push, not poll.** v1.1 adds a long-lived `state.subscribe` connection that streams `StateEnvelope` on change (audio endpoint notifications, display change messages). Request/response v1 stays.
- **Safety.** Tests and checks never write to real devices: core tests use a simulated adapter, and Windows-adapter tests are read-only unless a human runs them explicitly.

## Milestones and owners

| # | Milestone | Owner | Verified by |
|---|---|---|---|
| R0 | Workspace scaffold, AGENTS.md, skills | Claude | `cargo check` |
| R1 | `deckhand-core`: models (serde-compatible with current JSON), deck validation, command service (validation, dedupe, BUSY, ID_CONFLICT), scenes, simulated adapter, port of FoundationChecks | Codex | `cargo test`, golden JSON round-trip of real files |
| R2a | `deckhand-win` audio: enumerate, volume/mute, default switch (IPolicyConfig), endpoint notifications, comms sync | Codex | read-only probe on this PC |
| R2b | `deckhand-win` displays: DDC/CI brightness, SDR white level, HDR state; bluetooth; metrics; shortcuts | Codex (2nd run) | read-only probe |
| R3 | `deckhand-host`: pipe server, single instance, tray, state push | Codex | C# UI and C# protocol checks against Rust host |
| U1 | Design plan (tokens, type, layout, wireframes), reviewed by Claude before any UI code | AGY | Claude review |
| U2 | Tauri app scaffold + Svelte UI with a mock adapter: control surface, editor, studio, flyout | AGY | screenshots, `npm run build`, `cargo check` |
| U3 | Wire UI to the host (pipe client in src-tauri, typed commands, subscription) | Codex + AGY | live read-only run |
| R4 | Packaging, size/memory budget check, switch-over, retire C# | Claude | measured budgets |

Wave 1 (parallel): R1 (Codex) and U1 (AGY). Wave 2: R2a, R2b, U2. Wave 3: R3, U3. Then R4.

## Process

- Every worker runs in its own git worktree on its own branch (`rr/<task>`) cut from `rust-rewrite`. Workers commit there; merging, pushing and releases happen when the user asks.
- Claude reviews each branch (diff, tests, budgets), then merges into `rust-rewrite`. Releases are tagged `vX.Y.Z` from `rust-rewrite` and published as GitHub releases with the NSIS installer and its SHA-256.
- A task is done only when its "Verified by" column passes.
