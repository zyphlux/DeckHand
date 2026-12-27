# Quick panel (v2 UI) — shared spec

The user's feedback on the v1 UI is that it shows too much. They want "just a control panel, like the Steam Deck quick access menu": no repeated device names, no hint text, no empty space, and minimal chrome. They also want much more customization and more useful functions.

This file is the contract between the UI work (U5, `rust/app/src`) and the host work (R5, `rust/crates`). Both sides follow it exactly. Names are PascalCase on the wire.

## 1. Design direction

- **One idea:** every widget is a *control*. A control has one icon, at most one short label, and one value. Nothing else.
- **Dense rows like the Steam Deck QAM.** A grid of compact cells. The row height is fixed at about 64 px (the touch target), and the gap is 8 px.
  - A **slider** is 1 row tall. Its icon button on the left mutes or toggles, the track sits in the middle and the value is on the right.
  - A **toggle/button** is a 1×1 square with an icon on top and a short label below. Its on state is a filled accent.
  - A **picker** is a row of segmented chips.
- **Remove:**
  - the second line of device names
  - "点按…" hints
  - HDR/SDR badges on sliders (show the mode only in the HDR toggle)
  - the big clock tile (the time moves into the header)
  - the text "已连接" (show only a red dot plus "离线" when disconnected)
  - the theme button in the header (move it to the overflow menu)
- **Header:** one 44 px row. On the left are page tabs (icon-only dots when the window is narrow; names when wide). On the right are the time (HH:mm, small and muted), edit (pencil) and an overflow button (⋯) containing 工作室, 主题 and 关于.
- **Labels:** each widget shows `Title`, or a short automatic name when `Title` is empty: the device's friendly name with the parenthesised driver part removed. For example, "Razer BlackShark V2 Pro (Razer BlackShark V2 Pro)" becomes "Razer BlackShark V2 Pro". The setting `ShowLabel` can hide the label.
- **One component set** is used by `/`, `/flyout` and edit mode. The flyout is the same panel at 356 px.
- Keep the existing tokens and themes (dark default, light). Respect reduced motion, keep focus visible, and keep `role=slider` on faders.

## 2. Deck model additions (all optional, additive)

`DeckWidget` gets new optional fields. Each one uses `serde(default)` and is skipped when `None`, so existing `deck.json` files load and save byte-compatibly when the fields aren't used.

| Field | Type | Meaning |
| --- | --- | --- |
| `Icon` | string? | Icon key override (one of the UI's icon names). |
| `ShowLabel` | bool? | Default true. |
| `ShowValue` | bool? | Default true (sliders, stats). |
| `Items` | string[]? | Ordered ids for pickers and cycles (device ids, display ids, app ids). Max 12 items, each ≤ 2048 chars. |
| `Command` | string? | For `preset`: one of `audio.volume.set`, `audio.input.volume.set`, `display.brightness.set`, `display.sdrWhiteLevel.set`, `audio.app.volume.set`. |
| `Value` | number? | For `preset`: 0–100. |

`DeckPage.Columns` widens from 2–6 to 2–8. The rows limit stays 24 and the height limit stays 1–6.

The default size of every slider kind becomes `(columns, 1)`, capped at 4, with height 1. The default for toggle/button kinds is `(1, 1)`.

## 3. Widget kinds

Existing kinds keep working, rendered in the new compact style:

| Kind | Render |
| --- | --- |
| `output-volume`, `input-volume`, `display-brightness`, `display-sdr` | slider |
| `audio-device` | toggle (active when it's the default device) |
| `audio-cycle` | toggle (label = current device short name; tap = next) |
| `bluetooth` | toggle |
| `scene`, `action` | button |
| `clock` | compact time + date chip |
| `performance` | two mini bars in one row |
| `note` | one-line text (wraps if taller) |

New kinds:

| Kind | Render | Uses |
| --- | --- | --- |
| `output-picker` / `input-picker` | segmented chips of `Items` (or all devices when `Items` is empty) | `audio.output.set` / `audio.input.set` |
| `app-volume` | slider for one app (`Target` = app id; shows the app name) | `audio.app.volume.set`, `audio.app.mute.set` |
| `mixer` | stacked mini-sliders for all active app sessions (height = rows) | same |
| `media` | now playing title · artist, prev / play-pause / next | `media.*` |
| `hdr` | toggle per display (`Target` = display id) | `display.hdr.set` |
| `power-mode` | 3-chip picker: 节能 / 平衡 / 性能 | `power.mode.set` |
| `keep-awake` | toggle 保持唤醒 | `system.awake.set` |
| `lock` | button 锁屏 | `system.lock` |
| `screen-off` | button 关闭屏幕 | `system.display.off` |
| `launch` | button; `Target` = absolute file path or a URL (`http`, `https`, `ms-settings`); `Icon` optional | `launch.run` |
| `preset` | button "音量 30%" etc.; `Target` + `Command` + `Value` | that command |

## 4. Protocol additions (v1.2, additive)

All are normal v1 request/reply commands. Every write replies with the fresh `State` and triggers a push.

| Type | ResourceId | Value | Notes |
| --- | --- | --- | --- |
| `audio.app.volume.set` | app id | 0–100 | |
| `audio.app.mute.set` | app id | 0/1 | |
| `media.playpause` | – | – | Current GSMTC session. |
| `media.next` | – | – | |
| `media.previous` | – | – | |
| `display.hdr.set` | display id | 0/1 | Advanced colour on/off. |
| `power.mode.set` | `efficiency` \| `balanced` \| `performance` | – | Power mode overlay. |
| `system.awake.set` | – | 0/1 | Host keeps the system and display awake while 1. Not persisted. |
| `system.lock` | – | – | |
| `system.display.off` | – | – | |
| `launch.run` | path or URL | – | Absolute existing path, or a URL with an `http`/`https`/`ms-settings` scheme. Max 2048 characters. Uses ShellExecute. |

Additions to `DeviceState` (all optional / default empty):

```jsonc
"Apps": [ { "Id": "…", "Name": "Discord", "ProcessName": "Discord.exe", "Volume": 80, "Muted": false } ],
"Media": { "Title": "…", "Artist": "…", "App": "Apple Music", "Playing": true, "CanPrevious": true, "CanNext": true },   // or null
"Power": { "Mode": "balanced", "OnBattery": false },   // or null
"KeepAwake": false
```

- `Apps` lists only active audio sessions on the default output, grouped by process. The app id is stable while the process lives (process name works when there's a single process).
- `DisplayItem` gets an optional `HdrSupported: bool`. The current HDR state stays in the existing colour field.

Error texts are Chinese and follow the existing style, e.g. "找不到该应用的音频会话", "当前没有可控制的媒体", "无法切换电源模式", "启动目标无效".

## 5. Languages: 中文 and English

The app is bilingual. The UI language is `zh-CN` or `en`.

- **The preference** lives in a new file `%LocalAppData%\DeckHand\ui-settings.json`:

  ```json
  { "Version": 1, "Language": "zh-CN", "Theme": "dark" }
  ```

  - `Language` is `"zh-CN"`, `"en"` or `null`. `null` means follow Windows: English unless the user's UI language starts with `zh`.
  - `Theme` is `"dark"`, `"light"` or `null`.
  - A missing or broken file means defaults; the app never fails on it.
- **Tauri commands** (src-tauri): `ui_settings_load() -> UiSettings` and `ui_settings_save(settings)`. Both validate (known values only) and write atomically. When saved, the app emits `deckhand://ui-settings` to all windows so open windows switch language live.
- **Frontend:** `src/lib/i18n/` with `zh-CN.ts` (source of truth) and `en.ts`, typed so a missing key is a type error, plus a tiny `t(key, params?)` helper backed by a `$state` locale. Every user-facing string in components goes through `t()`.
  - Default deck page names (快捷/主页/设备/混音) are stored data and are not translated after creation.
  - Automatic widget labels (kind names) are translated.
  - **Host error texts arrive in Chinese** (the protocol stays unchanged for C# parity). The UI maps them to English by reply `Code` plus a lookup table of the known Chinese messages, falling back to the original text.
- **Host tray:** reads `ui-settings.json` (same rule for `null`) each time the menu opens, so the menu is 打开控制面 / 打开工作室 / 退出应用与后台, or *Open control panel* / *Open studio* / *Quit DeckHand*.
- **Switcher:** in the ⋯ overflow menu: 语言 / Language → 中文 · English. In `?mock` browser runs, the preference is kept in localStorage.
- **Installer:** already Chinese + English.

## 6. Colour by kind (user feedback: "now it's all green, I don't like it")

The v1 design gave each kind its own colour, and the user liked that. Restore it:

- `Accent` gains the value `"auto"`, which means "use the kind colour". New widgets and new default decks use `"auto"`.
- **Legacy decks:** the C# app wrote `"mint"` for every widget. When **every** widget in a loaded profile is `"mint"`, the UI treats them all as `"auto"`, and the next save writes `"auto"`. An explicit colour chosen in the inspector always wins.
- **Kind colours:**

  | Colour | Kinds |
  | --- | --- |
  | blue | output-volume, audio-device, audio-cycle, output-picker, app-volume, mixer, bluetooth |
  | mint | input-volume, input-picker, media |
  | amber | display-brightness, display-sdr, hdr, power-mode |
  | violet | scene, action, launch, preset, keep-awake, lock, screen-off |
  | neutral (no fill, muted icon) | clock, performance, note |

- **The colour shows on:** the slider fill and icon, the toggle's "on" fill, the active chip and the button icon. Surfaces stay neutral.
- **Inspector:** the colour row starts with "自动 / Auto", then mint, blue, violet and amber.

## 7. Tray flyout is its own page (user feedback: "the flyout shouldn't contain everything; it should be customizable, otherwise it's unusable")

- `DeckProfile.FlyoutPageId` (optional string) names the page the flyout shows. It's validated to exist and omitted from JSON when null.
- New default decks add a page 托盘 holding output-volume, output-picker, input-volume and media, and point `FlyoutPageId` at it.
- **When `FlyoutPageId` is null** (all legacy decks), the flyout does **not** show the home page. It shows a built-in default set (the same four controls) rendered from live state, plus a one-line hint button "自定义托盘面板 / Customize tray panel". Pressing it opens the main window in edit mode on a new page 托盘 (pre-filled with those four controls) and sets `FlyoutPageId` in the draft; the user saves.
- **Page settings:** a switch "用作托盘快捷面板 / Use as tray panel" (only one page at a time). The flyout's pencil button opens the main window in edit mode on the flyout page via `open_window('main')` plus a startup hint, e.g. a `?edit=<pageId>` query handled by the main route.
- The flyout lays out its page as one column of full-width rows: sliders, pickers and media each take a full row, and 1×1 toggles/buttons pack 4 per row. It ignores the page's column count, so nothing gets squeezed.
- **General rule for every window:** if a column would be narrower than 84 px, the grid falls back to the same stacked single-column layout (ordered by y, x). A slider must never shrink to a stub like "Odys…".

## 8. One window, redesigned interaction (user feedback: "combine Studio and the control panel into a single tab so we don't have too many tabs open; redesign the overall interaction logic")

### 8.1 Windows

There are only two windows: **main** and the tray **flyout**. The separate Studio window is removed.

- `--window studio` (tray, old shortcuts, single-instance) opens or focuses **main** and navigates to the Devices view.
- `open_window(kind, view?)`: `kind` is `main` or `flyout`. `view` is one of `control | devices | automate | settings`, optionally followed by `/<section>` (e.g. `devices/audio`). Rust validates it, then either loads `/?view=…` for a new window or emits `deckhand://navigate { View }` to an existing one.
- **Tray menu** (each row has a Segoe Fluent Icons glyph):
  - 快捷面板 / Quick panel → flyout (bold default item, same as left click)
  - 打开 DeckHand / Open DeckHand → main, control view
  - separator
  - 设备 / Devices → main, devices view
  - 自动化 / Automate → main, automate view
  - 设置 / Settings → main, settings view
  - separator + 更新到 {tag} / Update to {tag} → settings/update (only while a newer release is known)
  - separator
  - 退出 DeckHand / Quit DeckHand

  Left click opens the flyout. The menu follows the app theme (dark, light or system) and is per-monitor DPI aware.
- **Window titles:** main is "DeckHand"; the flyout is "DeckHand". There are no Chinese strings in Rust window code.

### 8.2 Information architecture (main window)

A **left navigation rail** (56 px, icons with tooltips; it expands to 200 px with labels when the window is ≥ 1100 px wide; it becomes a bottom tab bar under 560 px wide) has four destinations, in order:

1. **控制 / Control:** the quick panel (deck pages). This is the default view.
2. **设备 / Devices:** the former Studio sections, as one scrollable page with sticky section chips:
   - 音频 / Audio: outputs and inputs, set default, communications sync, per-app volumes
   - 显示 / Displays: brightness, SDR white, HDR
   - 蓝牙 / Bluetooth
   - 性能 / Performance
3. **自动化 / Automate:** scenes and actions (create, edit, run, delete).
4. **设置 / Settings:**
   - language (中文 / English / System)
   - theme
   - tray panel (choose the flyout page, or edit it)
   - comms sync toggles (moved here from Audio, also linked from there)
   - about (version, host status, memory)

There is a **single top bar per view (44 px):**
- the view title on the left
- view-specific actions on the right: Control has page tabs, edit and time; Devices and Automate have a search/filter only if needed
- the global offline indicator (only when offline)

**The ⋯ overflow menu is removed**: everything it held now lives in Settings. Theme gets a quick toggle at the bottom of the rail.

### 8.3 Interaction rules

- **Use first, edit second.** In Control, a tap or drag operates the control.
- **One edit model (autosave + undo).** Every deck mutation — whether from layout edit mode, context menus, the Inspector, page management, pinning, or Settings — is validated up front, applied optimistically, persisted through a single serialized save queue, and added to a 20-step undo/redo stack (`Ctrl+Z`, `Ctrl+Y`, `Ctrl+Shift+Z` in Control outside text inputs). On save failure the UI rolls back to the last confirmed profile and shows an error toast with a **重试 / Retry** action.
- **Context menu:** right-click or long-press (500 ms) on a control opens 编辑 / Edit…, 换颜色 / Colour, 更换目标 / Change target, 移到页面 / Move to page, 删除 / Remove. This allows small changes without entering layout edit mode. Edit… opens the inspector as a right-side sheet over the panel.
- **Layout edit mode** (pencil or the E key) is a view affordance for arranging (grid slots, drag/resize handles, and the palette bottom sheet), not a save transaction. The top bar shows a save status dot (saving / saved / failed), Undo/Redo with an undo menu containing "撤销本次编辑的全部更改 / Revert all changes in this edit session", Compact, Inspector, and **完成 / Done** (no Cancel). `Esc` closes menus/inspector or leaves layout mode.
- **Pages:** tabs in the Control top bar show small Home and Tray badges; ←/→ or Ctrl+Tab switch pages; "+" is always visible; the active tab has a visible `⋯` button (alongside right-click and 500 ms long-press) opening the page menu (rename, columns, reorder, set as home, use as tray panel, delete). Reducing columns automatically reflows overflowing widgets, and Undo reverts it.
- **Navigation keyboard:** Ctrl+1…4 switch views. The rail is fully keyboard-reachable with a visible focus ring.
- The last view and page are remembered in `localStorage` and restored on open.
- **Flyout:** its pencil opens main → Control in edit mode on the flyout page (creating and autosaving a tray page if none exists yet). A small "打开 DeckHand / Open DeckHand" link sits at the bottom.
  - The window is 356 px wide and as tall as its content: it opens hidden, the page measures itself and calls `fit_flyout(height)`, and Rust clamps the height (160–640 px, and never taller than the work area), anchors the window 12 px from the bottom-right corner of the work area, and shows it. If the page never calls, Rust shows it at 480 px after 700 ms.
  - A picker whose chips don't fit scrolls sideways: the hidden side fades out, a mouse wheel scrolls it, and the current choice is kept in view.
- **Destructive deck actions** (remove control, delete page) execute immediately and show a 6 s toast with **撤销 / Undo**, replacing the 3 s two-click inline confirm. (Automate views keep inline confirm until migrated.)

## 9. Complete bilingual coverage

- **No hard-coded user-facing string anywhere in `src/`** except stored user data and the language endonyms. Remove the unused legacy `components/tiles/*` (ActionTile etc.).
- **System names:** stored names that equal a known default are *system names* and are shown translated:
  - pages: 快捷/Quick, 主页/Home, 设备/Devices, 混音/Mixer, 托盘/Tray
  - widget titles equal to a known default kind label in either language, such as 声音, 音量, 此刻, 负载, 麦克风, 输出, 媒体, 保持唤醒, 锁屏, 蓝牙, 切换, HDR
  
  Widget titles that match are treated as empty (automatic, translated). Renaming makes a name user data, which is never translated.
- New default decks written by core store **empty** widget titles, so they are automatic. Page names stay as the Chinese system names (mapped on display).
- **Host state text** (`BluetoothStatus`, `BluetoothError`, `WorkflowError` and any other Chinese status string in `DeviceState`) goes through the same translation table as host errors.
- **Date and time** use `Intl` with the active locale.
