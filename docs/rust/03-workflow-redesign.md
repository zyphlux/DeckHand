# Interaction workflow review and redesign

Status: accepted 2026-12-26 (all three recommendations in §5). Wave 1 started. Branch `rr/workflow`, cut from `rust-rewrite`. Reviewers: Claude, Codex and AGY (Gemini), working independently from the same brief. Each read the code paths, not only the spec. No code was changed and no devices were touched.

## 1. What the app is for

These goals are the yardstick for every finding below (`docs/01-product.md`, `02-quick-panel.md`):

- **Glance and act.** A dense control panel in the style of the Steam Deck quick-access menu. Use comes first and editing second.
- **Fast path.** The tray flyout covers the 3–4 most frequent actions.
- **No IDs, no scripts.** Basic operations never ask the user to type device IDs, paths or key strings.
- **Truthful.** A submitted request is not reported as a success. Partial success is shown as partial. Missing devices degrade cleanly.

## 2. Findings

Columns C, X and A show who reported each item: Claude, Codex (X) and AGY (A). Every item marked "verified" was confirmed in the code.

| # | Sev | Problem | Evidence | C | X | A |
|---|---|---|---|---|---|---|
| F1 | High | **Two contradictory edit models.** The same Inspector and context menus write to a draft in layout mode (saved on 完成, undone by 取消), but outside layout mode they save immediately or after 260 ms, with no undo. Page rename, reorder, set-home, tray page and **delete** are also saved instantly outside edit mode. Users can't predict whether an action is permanent. | `ControlView.svelte:449-494`, `:728-835` | ✓ | ✓ | ✓ |
| F2 | High | **Optimistic deck writes are never rolled back.** `commitProfileChange` sets `appStore.deck` before the save. On failure there's only a toast, so the UI and the file disagree until reload. Overlapping whole-profile saves can finish out of order. The unmount flush ignores rejection. The client `validateDeck` also misses the Rust `launch`/`preset` checks, so some quick edits are bound to fail after they are shown as applied. | `ControlView.svelte:458-494`, `:114-118`, `app.svelte.ts:380-394` | ✓ | ✓ | ✓ |
| F3 | High | **Unsaved layout drafts are lost silently.** Only the rail's `switchView` checks `controlEditDirty`, and when the draft is dirty it just blocks with a toast, offering no Save or Discard. Tray menu items and the flyout buttons send `deckhand://navigate`. That path goes through `navigateBySpec`, which skips the check and unmounts ControlView, so the draft is gone. Closing the window has no guard either. (verified) | `AppShell.svelte:42-48`, `app.svelte.ts:207-218`, `windows.rs:79-89` | ✓ | ✓ | ✓ |
| F4 | High | **The last slider value can be dropped.** Writes are coalesced for 220 ms, and destroying the component clears the timer without flushing. Releasing the pointer doesn't flush either. The flyout closes on blur, so "drag volume, click away" can lose the final value. (verified) | `Fader.svelte:57-66,88`, `SliderControl.svelte` same pattern | | ✓ | |
| F5 | High | **On first run, the tray customization opens the wrong page.** With no `deck.json`, every `deck_load` builds a new default deck with new UUIDs and doesn't save it. The flyout hands its tray-page ID to main, main can't find it, and edit mode opens on Home instead. (verified) | `src-tauri/src/lib.rs:58-72`, `deck.rs:52-59`, `ControlView.svelte:282-295` | | ✓ | ✓ |
| F6 | High | **Editing a scene changes what it runs.** Saving, even just a rename, rebuilds the action steps from the actions that exist now, appends them after the device steps, and drops interleaving, duplicates and missing references. The steps can't be seen, only "N 步". Capture records everything (output, volume, mute, mic, mic mute, every display and SDR level), so three monitors plus a few actions exceed the 12-step cap with no way to trim. A scene can't leave out mic mute, which the product doc says must be configured explicitly. | `ScenesSection.svelte:93-126`, `rules.ts:1261-1321`, `workflow.rs:48` | ✓ | ✓ | ✓ |
| F7 | High | **Partial scene failure leaves the UI stale and the report disappears.** A dispatch error returns no state, so steps that already ran are not reflected. The tile only shows "已应用" and ignores `Value`. The failure text sits in a 2.4 s toast. | `command.rs:290-293`, `ButtonControl.svelte:83-84`, `ScenesSection.svelte:57-71` | ✓ | ✓ | ✓ |
| F8 | High | **The offline state is a dead end.** When the first connect fails, Control and the flyout show an empty body and a small 离线 chip, with no reconnect or start-host action. A saved layout can't render without device state. A corrupt `deck.json` silently falls back to defaults that refuse to save, which the user only finds out after editing. | `ViewTopBar.svelte:22-47`, `flyout/+page.svelte:112-140`, `deck.rs:270-292` | | ✓ | ✓ |
| F9 | Med | **One global host gate.** `CommandService` uses a single mutex with a 2 s wait. A slow DDC/CI or Bluetooth call makes unrelated volume taps fail with "主机忙". Slow operations show only a dimmed button, with no named progress. (verified) | `command.rs:189-220,283-285`, `PhonesSection.svelte`, `ToggleControl.svelte` | | ✓ | ✓ |
| F10 | Med | **Adding a control guesses its binding.** It binds the first scene, action, display, phone or app it finds, launch defaults to `ms-settings:sound`, and preset defaults to "volume 30%". The new tile is only selected: the Inspector doesn't open. A wrong scene or action binding is risky. | `ControlView.svelte:585-679` | ✓ | ✓ | ✓ |
| F11 | Med | **Pin to deck lands somewhere the user can't see.** It writes to the last active page, which may be 托盘, so pinning quietly changes the flyout. Duplicates are allowed. When the page is full it reports an error without offering another page. The active output, mic devices, pickers and SDR (when HDR is off) can't be pinned. | `app.svelte.ts:449-505`, `AudioSection.svelte`, `DisplaysSection.svelte` | ✓ | ✓ | ✓ |
| F12 | Med | **Page management is hidden.** Page settings are reachable only by right-click or long-press on tabs, and narrow tabs shrink to 7 px dots. Tabs show no Home or Tray badge. "+" exists only in edit mode, while delete works outside it. Reducing columns fails with a generic error. | `PageTabs.svelte`, `ControlView.svelte:702-835` | ✓ | ✓ | ✓ |
| F13 | Med | **Narrow-window editing loses arrangement.** Stacked mode turns off drag and resize without saying so, and palette drops ignore where you drop. That leaves typing X/Y coordinates. Narrow windows are a primary form factor. | `DeckGrid.svelte:100-158,283` | | ✓ | ✓ |
| F14 | Med | **Automate drafts are thrown away.** Scene and action forms are component-local, so switching views or picking another item wipes them. Building a scene often means visiting Devices partway through. Actions also ask for raw exe paths and typed shortcut strings, although LaunchPicker already exists. | `ScenesSection.svelte:16-55`, `ActionsSection.svelte` | | ✓ | ✓ |
| F15 | Low | Inspector in edit mode is a modal sheet with a backdrop, so you can't click from tile to tile. "Move to page" exists only in the context menu. The compact toast says 「保存」 while the button reads 完成 (verified). The flyout always opens at the bottom-right of the primary monitor. Settings shows a hard-coded version. A permanent "即将推出" card. | `Inspector.svelte`, `zh-CN.ts:125`, `windows.rs:107-113` | | | ✓ |

On the questions in the brief: Devices duplicating controls that are on the deck is fine. It is the "library", and the deck is the "shelf". The problem is how a control moves from one to the other (F11), not that both exist.

## 3. Redesign

### 3.1 One edit model: autosave + undo (fixes F1, F2, F3, F12)

**Decision (proposed): drop the draft transaction.** Every deck change is saved through a single path, and every change can be undone. Layout mode becomes a *view affordance* only: handles, palette and an outline. It is no longer a transaction. With no draft, nothing can be lost by navigating, closing or using the tray, so F3 disappears instead of being guarded.

The rejected alternative is to keep the draft and add guards everywhere (Save / Discard / Stay on navigate, close and tray). That works, but it keeps two mental models and needs a guard on every entry point we add in future. Autosave matches the "control panel, not a document" goal.

`DeckSession` (new store module, replaces `commitProfileChange` and the draft fields in ControlView):

```
state:  confirmed: DeckProfile      last profile the backend accepted
        shown:     DeckProfile      what the UI renders (= confirmed + queued ops)
        queue:     DeckOp[]         serialized; one deck_save in flight at a time
        undo:      DeckProfile[]    ≤ 20 snapshots; redo stack likewise
        status:    idle | saving | failed(msg)

apply(op):   validate(op) with the full Rust rule set (port the launch/preset checks)
             → push undo → shown = op(shown) → enqueue
flush:       take latest shown → deck_save → ok: confirmed = shown
                                           → err: shown = confirmed, status = failed,
                                              toast "未保存：<msg>" + [重试]
undo/redo:   apply(snapshot) through the same queue
```

- Drag and resize apply once on pointer-up, not on every move.
- Destructive operations (remove widget, delete page) run immediately. The toast then offers **撤销 / Undo** for 6 s, replacing the 3 s two-click arm. This is quicker and safer.
- Ctrl+Z and Ctrl+Y work in Control. The edit bar shows 撤销 and a status dot (saving / saved / failed).
- 取消 is removed. 完成 just leaves layout mode. "Revert all changes made in this edit session" is one entry in the undo menu, implemented by snapshotting on entry.
- Page operations behave the same in both modes. "+" is always on the tab strip, and the active tab gets a visible `⋯` button. Tabs show a small house badge for Home and a tray badge for the tray page. Reducing columns reflows widgets that overflow, and Undo reverts it.

### 3.2 Adding and binding a control (fixes F10, F13, part of F15)

```
Palette tap ─▶ kind needs a target?
                 no  ─▶ place at drop cell / first space ─▶ select
                 yes ─▶ exactly one candidate? ─▶ bind it ─▶ place ─▶ select
                        else ─▶ Target chooser sheet (devices / scenes / actions /
                                LaunchPicker / preset builder) ─▶ place ─▶ select
                                cancel ─▶ nothing added
```

- The Inspector becomes a docked panel with no backdrop at widths of 860 px and up, and opens on the newly added control. Below 860 px it stays a sheet, but tapping another tile switches its target instead of closing it.
- The Inspector gets 移到页面.
- In stacked (narrow) mode the edit bar shows one hint line. Each selected tile gets ↑ ↓ handles to move it in the stack and S/M/L size chips. Coordinate entry moves under 高级.

### 3.3 Pin to deck (fixes F11)

The pin button opens a small popover listing the pages, with 主页 as the default. The tray page is marked, the full page is disabled with a note, and a page that already holds this control shows a check. After pinning, the toast offers **查看** (go to that page and highlight the control) and **撤销**. Every listed device can be pinned, including the current default output, microphones, pickers and SDR.

### 3.4 Scenes as explicit step lists (fixes F6, F7, F14)

```
新建场景 ─▶ 从当前状态开始 (default) | 空白
        ─▶ step list (grouped: 输出 · 麦克风 · 显示器 · 操作), each row:
             [✓] 默认输出 = 扬声器        [✓] 主音量 = 40%
             [ ] 输出静音                 (mute steps default OFF; explicit opt-in)
             [✓] 显示器 1 亮度 = 60%       … drag to reorder, edit value inline
        ─▶ counter  7 / 12  (save disabled over the cap, with reason)
        ─▶ 保存
编辑 = same editor on the stored steps. Rename never touches steps.
重新采集 = explicit button that refreshes the values of checked device steps only.
```

- Scene and action drafts live in a shared `automateDraft` store, so leaving the view and coming back keeps them.
- Actions use LaunchPicker and the file dialog for targets. Shortcuts are recorded by pressing the keys (a keycap capture field), not typed as text.
- **Run result.** On failure the host returns the fresh `State`, plus `Value` = steps completed, in the error reply. This is additive and keeps v1 shapes. The UI shows a persistent result strip: "夜间：完成 3/5 步，第 4 步失败（显示器 2 不支持亮度）[重试失败步骤] [关闭]". A scene tile shows a ✓/⚠ badge until it is next tapped.

### 3.5 Host and device feedback (fixes F8, F9, F4)

- **Per-subsystem gates** in `CommandService`: audio, display, bluetooth, system and workflow. A slow DDC or Bluetooth call never blocks volume. Scenes take the gates their steps need, in a fixed order so they can't deadlock. Protocol behaviour stays the same, and BUSY is still returned per gate.
- **Slow operations** get a named in-place state. Bluetooth shows 连接中… with a spinner on the device row or tile, and the same goes for HDR switching. A DDC fader shows its value as pending (already partly done) until the host confirms.
- **Slider flush.** Pointer-up writes immediately. Destroying the component flushes the pending value through `appStore`, so the write outlives the component.
- **Host status.** `src-tauri` emits `deckhand://host-status {Connected, Error}` and exposes `host_reconnect`. When offline, Control and the flyout render the saved layout with controls disabled, plus one card: 主机未运行 [启动并重连].
- **Deck file problems** show at startup as a banner, before any editing: 布局文件无法读取，已用默认布局（不会覆盖原文件）[打开所在文件夹].
- **First run.** `deck_load` saves the generated default deck the first time, so both windows get the same IDs (F5). Brightness sliders are added only for displays that support it.

### 3.6 Navigation and windows (rest of F3, F15)

- `navigate()` is the only navigation entry point. With §3.1 in place it needs no dirty guard. Automate drafts survive navigation because of §3.4.
- The flyout opens on the work area of the monitor whose tray was clicked, using the cursor position.
- The flyout pencil sends `edit=flyout` (semantic), never a page ID.
- Settings reads the version from the build and shows the host working set rather than total RAM.

## 4. Plan

This follows the orchestration model in `00-plan.md`. Each wave is a set of `rr/<task>` branches, reviewed by Claude.

| Wave | Task | Owner | Scope | Verified by |
|---|---|---|---|---|
| W1 | `rr/deck-session` | AGY | §3.1 `DeckSession` store, undo/redo, port the missing validation rules, remove draft and quick-save paths, page tab badges and `⋯` | vitest for queue ordering, rollback, undo and validation parity against Rust fixtures; `npm run check`, `npm run build` |
| W1 | `rr/host-gates` | Codex | §3.5 per-subsystem gates; state + completed-step count on scene failure; first-run deck persisted; brightness filter | `cargo test` with a simulated slow adapter (volume not blocked during a 5 s DDC call); C# protocol parity checks still pass |
| W1 | `rr/fader-flush` | AGY | §3.5 slider flush on pointer-up and on destroy | vitest; mock-mode check that closing the flyout still writes the value |
| W2 | `rr/add-flow` | AGY | §3.2 target chooser, docked inspector, stacked reorder, §3.3 pin popover | screenshots at 360, 800 and 1200 px; mock-mode walkthrough |
| W2 | `rr/scenes` | Codex (core) + AGY (UI) | §3.4 step editor, keycap capture, LaunchPicker in actions, run-result strip | `cargo test` for scene round-trip (rename keeps steps byte-for-byte); vitest |
| W3 | `rr/offline` | Codex + AGY | §3.5 host-status event, reconnect, offline layout, deck-file banner, flyout positioning | live read-only run with the host stopped and then started |

Data compatibility: nothing in this plan changes `deck.json` or the workflow file shapes. The scene-failure `State` and `Value` are additive reply fields.

## 5. Decisions (accepted 2026-12-26)

1. **Autosave + undo (§3.1) vs keeping the draft with guards.** Accepted: autosave + undo.
2. **Mute steps default off when capturing a scene.** Accepted: off.
3. **Undo toast replaces the two-click confirm for destructive operations.** Accepted. This supersedes the inline-confirm rule in `02-quick-panel.md` §8.3.
