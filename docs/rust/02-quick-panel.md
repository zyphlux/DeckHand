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
