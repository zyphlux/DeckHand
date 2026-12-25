# DeckHand UI Design Plan (v2 — Rust + Tauri 2)

## 1. Aesthetic Direction & Core Principles

DeckHand is a Windows 11 personal desk-control instrument—kept on a compact secondary screen, snapped to a narrow edge window, or summoned above the system tray, and operated by mouse, keyboard, and touch.

**Direction: Anodized Studio Console (精工控制台)**
Grounded in the industrial vernacular of tactile audio/lighting hardware consoles rather than dark SaaS dashboards: matte anodized surfaces, recessed fader wells, crisp 1px machined seams, oversized DIN-style tabular readouts, and restrained functional colour that encodes hardware domain and live state.

**Design Principles:**
1. **One bold signature, quiet surroundings.** Full-height tactile precision faders (40–44 px tracks with subtle 10% scale ticks, solid fill, and a crisp leading needle) are the signature element of the interface. Everything around them stays architectural and restrained.
2. **Structure over decoration.** No backdrop dot grids, no ambient corner glow washes, no decorative gradients on cards, and no identical pill borders on every control. Tonal surface hierarchy and 1px hairline seams separate content.
3. **Colour encodes function.** Cobalt signals audio and primary controls; warm ochre signals light (DDC/CI brightness and HDR); crimson signals mute or destructive actions; sage signals live connection or active sync.
4. **Honest density across 360×320 to 1920×1080.** Every interactive control maintains a minimum 40×40 px touch target. Chrome shrinks or collapses on narrow screens instead of squeezing controls into unusable slivers.
5. **Direct, native Chinese copy.** Keep the established C# Chinese terminology where clear; drop English ALL-CAPS eyebrows (`AUDIO`, `INSPECTOR`, `MODULES`), drop unsequenced numbering (`01 · AUDIO`), drop middle-dot meta chains (`A · B`), and drop arrow-suffixed button labels (`→`).

---

## 2. Token System

All tokens are defined as CSS custom properties on `:root` (dark default) and `[data-theme="light"]`, structured for direct reuse in the Tauri 2 + Svelte 5 app.

### 2.1 Base Palette (6 Named Colours)

| Name | Base Hex | Role |
|---|---|---|
| **Graphite Chassis** | `#181A1D` | Matte anodized dark base (neither pitch `#0B0B0B` nor midnight navy `#0A0D13`) |
| **Alabaster Shell** | `#ECEAE4` | Matte stone-aluminum light base (neither sterile `#FFFFFF` nor editorial cream `#F4F1EA`) |
| **Cobalt Signal** | `#2F6BFF` | Primary interactive accent, active audio controls, selection outline |
| **Ochre Filament** | `#D99020` | Luminance accent: DDC/CI monitor brightness, HDR badges, edit-mode rail |
| **Crimson Mute** | `#DC3E52` | Mute latch, offline/error state, destructive removal |
| **Sage Active** | `#2E9E6E` | Live host connection, active Bluetooth link, comms sync active |

### 2.2 Semantic Colour Tokens (Dark Default & Light Theme)

| Semantic Token | Dark (`:root`) | Light (`[data-theme="light"]`) | Usage |
|---|---|---|---|
| `--bg-canvas` | `#121417` | `#E4E2DC` | Recessed grid tray & window backdrop |
| `--bg-surface` | `#1B1E23` | `#F6F5F1` | Tiles, studio panels, sidebar, top chrome |
| `--bg-raised` | `#23272F` | `#FFFFFF` | Interactive buttons, flyout shell, active tabs |
| `--bg-inset` | `#0E1013` | `#D8D5CD` | Recessed fader wells, text inputs, keycaps |
| `--bg-hover` | `#2B303A` | `#EDEBE5` | Subtle hover state on interactive rows/buttons |
| `--border-subtle` | `#2A2F39` | `#CECBC2` | Default 1px structural seams & tile outlines |
| `--border-strong` | `#3F4756` | `#AFAEA4` | Hover borders, dividers, inactive radio rings |
| `--edge-highlight` | `rgba(255, 255, 255, 0.045)` | `rgba(255, 255, 255, 0.75)` | 1px top inset machined bevel on tiles |
| `--text-primary` | `#F0F2F5` | `#16181C` | Primary titles, readouts, device names (AA/AAA) |
| `--text-secondary` | `#A1AAB8` | `#4C5361` | Secondary labels, descriptions (≥ 6.5:1 contrast) |
| `--text-muted` | `#7E8796` | `#606876` | Timestamps, secondary metadata (≥ 4.6:1 contrast) |
| `--accent` | `#5294FF` | `#2355D6` | Primary cobalt text/strokes/selection ring |
| `--accent-solid` | `#2B6CF6` | `#2355D6` | Primary solid buttons (white `#FFFFFF` text ≥ 5.0:1) |
| `--accent-tint` | `rgba(82, 148, 255, 0.16)` | `rgba(35, 85, 214, 0.10)` | Active selection wash, active device row |
| `--ochre` | `#F0AD3C` | `#AD6E08` | Display brightness fader, HDR indicator |
| `--ochre-tint` | `rgba(240, 173, 60, 0.16)` | `rgba(173, 110, 8, 0.11)` | HDR chip, advisory banner tint |
| `--danger` | `#F05669` | `#C72E42` | Mute active, error notices, remove action |
| `--danger-tint` | `rgba(240, 86, 105, 0.16)` | `rgba(199, 46, 66, 0.10)` | Muted button fill, error callout surface |
| `--sage` | `#40C48D` | `#1C8357` | Host online dot, Bluetooth connected, comms sync |
| `--sage-tint` | `rgba(64, 196, 141, 0.16)` | `rgba(28, 131, 87, 0.11)` | Connected badge, `mint` tile accent wash |
| `--focus-ring` | `#79ADFF` | `#1D4ED8` | 2px keyboard focus outline (`outline-offset: 2px`) |

**Luminous Fader Fill & Needle Tokens:**
Rather than multiplying a base accent at low opacity over `--bg-inset` (which turns cobalt muddy navy and ochre muddy brown in dark mode), each domain defines a calibrated directional fill gradient (`--fader-fill-*`) and a high-contrast needle (`--fader-needle-*`), with 10% scale ticks layered above the fill:
- Audio Cobalt: `rgba(46,114,255,0.56) → rgba(88,158,255,0.82)` + `#DFEEFF` needle (dark) / `rgba(35,85,214,0.34) → rgba(46,108,242,0.52)` + `#1841B4` needle (light).
- Display Ochre: `rgba(232,158,28,0.64) → rgba(255,198,72,0.88)` + `#FFF7DF` needle (dark) / `rgba(204,130,8,0.38) → rgba(232,158,24,0.58)` + `#8C5303` needle (light).
- Mic Sage: `rgba(42,178,122,0.56) → rgba(78,220,158,0.80)` + `#DDFDF0` needle (dark) / `rgba(24,138,90,0.34) → rgba(36,172,114,0.52)` + `#116641` needle (light).

**Compatibility mapping for `deck.json` stored tile accents (`Accent` field):**
Existing user profiles store `"mint"`, `"blue"`, `"violet"`, or `"amber"`. Each maps cleanly to a calibrated token pair without breaking saved files:
- `"blue"` → `--tile-blue`: `#4D8EFF` (dark) / `#2355D6` (light)
- `"amber"` → `--tile-amber`: `#E5A132` (dark) / `#AD6E08` (light)
- `"mint"` → `--tile-mint`: `#3CBA86` (dark) / `#1C8357` (light)
- `"violet"` → `--tile-violet`: `#9E82FF` (dark) / `#6544D1` (light)

### 2.3 Typography & Scale

Zero external font downloads. All faces are pre-installed on Windows 11.

| Role | Token | Font Stack | Features |
|---|---|---|---|
| **UI & CJK Body** | `--font-ui` | `'Segoe UI Variable Text', 'Segoe UI', 'Microsoft YaHei UI', sans-serif` | Clean Chinese legibility at 12–16 px |
| **Numeric & Display** | `--font-display` | `'Bahnschrift', 'Segoe UI Variable Display', 'Segoe UI', sans-serif` | `font-variant-numeric: tabular-nums;` for jitter-free live counters |
| **Technical / Keys** | `--font-mono` | `'Cascadia Mono', 'Consolas', 'Microsoft YaHei UI', monospace` | Strictly for file paths and keyboard shortcuts (`Ctrl+Shift+S`), never eyebrows |

| Step | Token | Size / Line-Height | Weight | Usage |
|---|---|---|---|---|
| **Clock / Hero Readout** | `--type-hero` | `38px / 1.0` | `300` (Light) | Clock tile `HH:mm`, Studio performance primary figures |
| **Fader Readout** | `--type-metric` | `24px / 1.05` | `400` (Regular) | Tile & Studio fader numeric value (`68%`) |
| **Page Title** | `--type-title` | `22px / 1.25` | `600` (SemiBold) | Studio section heading (`音频`) |
| **Module Title** | `--type-heading` | `14px / 1.35` | `600` (SemiBold) | Studio card headers, action tile primary labels |
| **Body / Control** | `--type-body` | `13px / 1.45` | `400–500` | Device rows, buttons, inspector inputs, notes (max line length ≤ 72 ch) |
| **Caption / Meta** | `--type-caption` | `12px / 1.4` | `400–500` | Tile header labels, secondary device names, helper notes |
| **Micro Tag** | `--type-micro` | `11px / 1.2` | `500` | Keycaps, `HDR` / `DDC/CI` / `当前` tags, fader scale ticks |

### 2.4 Spacing, Radii, Elevation & Motion

- **Spacing Scale (4 px base):** `--sp-1: 4px`, `--sp-2: 8px`, `--sp-3: 12px`, `--sp-4: 16px`, `--sp-5: 20px`, `--sp-6: 24px`.
  - Deck grid gutter: `8px` (`--sp-2`) — tight hardware module fit.
  - Tile internal padding: `12px 14px` (normal) / `8px 10px` (dense 1-row or compact 360 px viewport).
  - Studio panel padding: `18px 20px`; Studio column gap: `16px`.
  - Touch target floor: `--touch-min: 40px` on all interactive buttons, tabs, fader tracks, checkboxes/switches, and swatch targets.
- **Tiered Radii (distinct by hierarchy, not one radius on everything):**
  - `--radius-panel: 12px` — Studio cards, inspector drawer, tray flyout shell
  - `--radius-tile: 10px` — Control surface deck tiles
  - `--radius-control: 6px` — Fader tracks, buttons, inputs, device rows, nav items
  - `--radius-tag: 4px` — Hardware badges (`HDR`, `当前`, `DDC/CI`), keycaps, pip bars
- **Elevation (restraint over blur):**
  - `--elev-flat`: none (tiles rely on tonal lift `--bg-surface` over `--bg-canvas` + `1px solid var(--border-subtle)` + `inset 0 1px 0 var(--edge-highlight)`).
  - `--elev-float`: `0 12px 32px rgba(0, 0, 0, 0.36), 0 2px 6px rgba(0, 0, 0, 0.22)` (dark) / `0 12px 28px rgba(18, 22, 28, 0.16), 0 2px 6px rgba(18, 22, 28, 0.08)` (light) — used **only** on the floating Tray Flyout, mobile Edit Bottom Sheet, and actively dragged tile.
- **Motion:**
  - `--dur-snap: 110ms` (`cubic-bezier(0.2, 0, 0, 1)`) — button press, mute latch, toggle switch, focus ring.
  - `--dur-panel: 180ms` (`cubic-bezier(0.16, 1, 0.3, 1)`) — single orchestrated deck page flip (horizontal 18 px translate + opacity settle), inspector sheet open, flyout rise-in (10 px).
  - Zero ambient looping animations. `@media (prefers-reduced-motion: reduce)` collapses all durations and transforms to `0ms` / `none`.

---

## 3. Layout Concepts & Wireframes

All layouts are **left-aligned** for scannability and CJK reading flow, with numeric readouts **right-aligned** inside fader/meter rows so digits anchor vertically.

### 3.1 Surface 1 — Control Surface (控制面 · Normal Mode)

One-sentence concept: A recessed dark-anodized grid tray crowned by a single 48 px command rail, letting hardware tiles occupy ~90% of the viewport without decorative chrome.

**Wide (1200×800 — 4-column page):**
```text
+------------------------------------------------------------------------------+
| [##] [ 主页 | 工作 | 夜间 ]  (<)(>)            ● 已连接  [编辑] [工作室] [☼] |
+------------------------------------------------------------------------------+
| +-----------------------------------+  +-----------------+ +---------------+ |
| | ▏输出音量   扬声器 (USB DAC)   [🔇]|  | 时钟             | | 性能          | |
| |  [██████████████▏        ]   68%  |  |                  | | CPU [███  ]24%| |
| +-----------------------------------+  | 14:08   星期五    | | MEM [█████]18G| |
| +-----------------+ +---------------+  |         12月25日  | +---------------+ |
| | ▏循环输出        | | ▏麦克风    [🎙]|  +-----------------+ +---------------+ |
| |  扬声器 (USB)    | | [█████████▏]82%|  +---------------------------------+ |
| |  下一切换：耳机   | +---------------+  | ▏主屏亮度  Studio Display  [HDR] | |
| |  ━━━  ━  ━      | +---------------+  |  [█████████████████▏     ]  76%  | |
| +-----------------+ | ▏夜间场景      |  +---------------------------------+ |
| +-----------------+ |  4 步  [执行]  |  +-----------------+ +---------------+ |
| | ▏蓝牙音频        | +---------------+  | ▏截屏           | | ▏便签          | |
| |  iPhone 16 Pro  |                    |  Ctrl  Shift  S  | | 晚间会议前切回 | |
| |  已连接    [断开]|                    +-----------------+ | 耳机并关主屏灯 | |
| +-----------------+                                        +---------------+ |
+------------------------------------------------------------------------------+
```

**Narrow (360×320 / 480×640 — clamped to 2 responsive columns below 540 px):**
```text
+--------------------------------------+
| [##] [主页|工作] ●   [编辑][工作室][☼]|
+--------------------------------------+
| +----------------------------------+ |
| | ▏输出音量  扬声器 (USB DAC)   [🔇]| |
| |  [█████████████▏        ]   68%  | |
| +----------------------------------+ |
| +----------------+ +---------------+ |
| | ▏循环输出       | | 时钟          | |
| | 扬声器 (USB)    | | 14:08         | |
| | ━━━  ━  ━      | | 12月25日 周五  | |
| +----------------+ +---------------+ |
| +----------------------------------+ |
| | ▏主屏亮度  Studio Display   [HDR] | |
| |  [███████████████▏      ]   76%  | |
| +----------------------------------+ |
+--------------------------------------+
```
*Alignment & responsive rule:* Below `540px`, multi-column decks adapt cleanly to a 2-column dense-packed grid (`grid-auto-flow: dense`, spanning full-width `span 2` for wide fader tiles and multi-line notes) so there are no empty row holes, touch targets never fall under 40 px, and horizontal scroll never appears.

---

### 3.2 Surface 2 — Edit Mode (控制面 · 编辑模式)

One-sentence concept: The same canvas gains a 2 px ochre edit rail, recessed dashed grid slots, and a docked right-hand inspector on wide screens (or slide-up sheet on narrow screens) plus a single-row bottom module palette.

**Wide (1200×800):**
```text
+==============================================================================+
| [##] [ 主页 | 工作 ] [+ 页面] [页面设置]             [取消]  [  保存布局  ]  |
+----------------------------------------------------+-------------------------+
| ┌ - - - - - - - - - ┐ ┌ - - - - - - - - - ┐       | 模块属性                 |
| | ⋮⋮ 输出音量    [≡] | | ⋮⋮ 时钟        [≡] |       |                         |
| |  [████████▏] 68%  | |  14:08   星期五    |       | 显示名称                 |
| |                 ◢ | |                 ◢ |       | [ 主音量              ] |
| └ - - - - - - - - - ┘ └ - - - - - - - - - ┘       | 模块类型                 |
| ╔═══════════════════╗ ┌ - - - - - - - - - ┐       | [ 输出音量          ▾ ] |
| ║ ⋮⋮ 循环输出    [≡] ║ |   + 空网格位       |       | 绑定设备                 |
| ║  扬声器 (USB)     ║ |                   |       | [ 跟随系统默认输出   ▾ ] |
| ║  ━━━ ━ ━       ◢ ║ └ - - - - - - - - - ┘       | 强调色  (●)( )( )( )    |
| ╚═══════════════════╝                             | 尺寸  2 × 1 格           |
|                                                   | [宽-][宽+][高-][高+]     |
|                                                   | ▸ 坐标位置               |
|                                                   | [ 应用修改 ] [移除模块]  |
+----------------------------------------------------+-------------------------+
| 添加模块  [输出音量] [麦克风] [切换输出] [循环输出] [硬件亮度] [SDR亮度] [场景] |
+------------------------------------------------------------------------------+
```

**Narrow (360×320 / 480×640):**
```text
+======================================+
| [主页|工作] [+]     [≡] [取消] [保存] |
+======================================+
| ╔══════════════════════════════════╗ |
| ║ 输出音量             扬声器 (DAC) ║ |
| ║ [████████████▏        ]  68% [🔇]◢║ |
| ╚══════════════════════════════════╝ |
| ┌ - - - - - - - ┐ ┌ - - - - - - - ┐ |
| | 循环输出       | | 时钟          | |
| | 扬声器 (USB)   | | 14:08   周五  | |
| └ - - - - - - - ┘ └ - - - - - - - ┘ |
+--------------------------------------+
| + [输出音量] [麦克风] [循环输出] [亮度]→|
+--------------------------------------+
  (Clicking or pressing Enter on a tile selects it and opens the bottom-sheet inspector; the topbar [≡] button toggles it on demand.)
```

---

### 3.3 Surface 3 — Studio (工作室 · Audio Section)

One-sentence concept: A calm two-zone workspace—a 220 px left library rail on wide screens collapsing to a compact horizontal tab bar on narrow screens—with left-aligned structured hardware modules and direct pin-to-deck actions.

**Wide (1200×800):**
```text
+-------------------+----------------------------------------------------------+
| [##] DeckHand     | 音频                                 [ 刷新 ] [ 打开控制面 ]|
|      工作室        | 管理默认输入输出、音量与通信设备跟随。                     |
|                   +----------------------------------------------------------+
| ▎音频             | +--------------------------+ +-------------------------+ |
|  显示器           | | 音频输出                 | | 麦克风                  | |
|  快捷操作         | | ▎● 扬声器 (USB DAC) [当前]| | ▎● Shure MV7 USB  [当前]| |
|  手机与设备       | |  ○ WH-1000XM5      [固定]| |  ○ 阵列麦克风          | |
|  性能             | |  ○ 显示器音频      [固定]| |                         | |
|  场景             | |                          | | 输入音量            82% | |
|                   | | 主音量              68%  | | [███████████████▏     ] | |
|                   | | [████████████▏        ]  | |                         | |
|                   | |                          | | [麦克风静音] [固定到控制面]| |
|                   | | [输出静音][固定音量][循环]| +-------------------------+ |
|                   | +--------------------------+                             |
|                   | +------------------------------------------------------+ |
|                   | | 通信设备跟随                                         | |
|                   | | Discord、Teams 选用「默认」时跟随 Windows 默认通信设备。| |
|                   | | 播放：通信设备跟随默认输出   当前：扬声器 (USB DAC) [●]| |
|                   | | 录音：通信麦克风跟随默认麦克风 当前：Shure MV7 USB  [●]| |
| ● 主机在线         | | ⚠ 检测到 CommunicationDeviceSwitcherService 仍已安装 | |
|   更新于 14:08:22  | +------------------------------------------------------+ |
+-------------------+----------------------------------------------------------+
```

**Narrow (360×320 / 480×640):**
```text
+--------------------------------------+
| [音频][显示器][操作][设备][性能][场景] |
+--------------------------------------+
| 音频                    [刷新][控制面]|
+--------------------------------------+
| +----------------------------------+ |
| | 音频输出                         | |
| | ▎● 扬声器 (USB DAC)       [当前] | |
| |  ○ WH-1000XM5             [固定] | |
| | 主音量                      68%  | |
| | [██████████████▏              ]  | |
| | [ 输出静音 ]  [ 固定到控制面 ]    | |
| +----------------------------------+ |
| +----------------------------------+ |
| | 麦克风                           | |
| | ...                              | |
| +----------------------------------+ |
+--------------------------------------+
```

---

### 3.4 Surface 4 — Tray Flyout (托盘快速控制)

One-sentence concept: A zero-bloat 356 px hardware popover anchored above the system tray with immediate 44 px faders for master audio and DDC/CI display brightness.

**Standard (356 px popover, centered or bottom-right anchored at 1200×800) & Narrow (360×320 full-bleed):**
```text
+----------------------------------------+
| [##] 快速控制  14:08      [控制面][工作室]|
+----------------------------------------+
| 音频输出                               |
| 扬声器 (USB DAC)                   [🔇] |
| [█████████████████▏            ]  68%  |
+----------------------------------------+
| 显示器亮度                             |
| Studio Display 5K                [HDR] |
| [███████████████████▏          ]  76%  |
| LG 27GN950                             |
| [████████████▏                 ]  52%  |
+----------------------------------------+
```

---

## 4. Tile Anatomy (All 12 Module Kinds)

Tiles avoid the uniform "SaaS card kit" look by dropping decorative coloured left stripes and differentiating hardware surface treatment by module archetype (`10px` radius, crisp `1px` seams, functional colour strictly inside controls, icons, and state chips):
- **Recessed Fader Bays (`tile--fader`):** `output-volume`, `input-volume`, `display-brightness`, `display-sdr` sit in a slightly darker recessed matte surface (`--bg-tile-fader`) with subtle top inner shadow; muted tiles signal state with a crimson border tint and crimson mute button.
- **Raised Hardware Keys (`tile--button`):** `audio-device`, `audio-cycle`, `action`, `scene`, `bluetooth` read as pressable anodized hardware buttons (`--bg-tile-button`) with a top specular highlight bevel, `2px` bottom keycap lip, and tactile depression on press.
- **Flush Matte Readouts (`tile--readout`):** `clock`, `performance`, `note` sit flush on `--bg-surface` with hairline borders and zero elevation, clearly distinguishing passive displays from interactive keys.

| # | Kind (`deck.json`) | Chinese Label | Standard (≥ 2 rows or wide) | Dense (1-row compact) | Offline / Missing State |
|---|---|---|---|---|---|
| 1 | `output-volume` | 输出音量 | Top row: title + default device name (ellipsis) + 40 px mute button (crimson fill when muted). Bottom row: 44 px Cobalt tactile fader + right-aligned tabular `%`. | Single line: compact header label + 40 px mute button + 40 px inline fader + `%` (device name in `title` tooltip). | Amber inline notice: `没有可用音频设备` |
| 2 | `input-volume` | 麦克风 | Same structure as `output-volume`, keyed with mic icon and Sage/Cobalt accent; crimson latch when muted (`已静音`). | Single line: mic mute button + inline fader + `%`. | Amber inline notice: `没有可用麦克风` |
| 3 | `audio-device` | 切换输出 | Whole tile is a tactile press target. Left icon block + device name + state label (`当前输出` or `点按切换`). Active state lights the 2 px left rail and shows a crisp `当前` badge. | Same compact single-row layout without secondary caption. | `输出设备未选择或已离线` |
| 4 | `audio-cycle` | 循环输出 | Whole tile is a tactile tap target. Current output name (bold), upcoming output (`下一切换：<name>`), and segmented horizontal ring pips at bottom (active pip widened to 18 px). | Current output name + ring pips tucked right; next name in tooltip. | `< 2` online devices notice |
| 5 | `display-brightness` | 硬件亮度 | Top row: title + display name + `HDR`/`SDR` tag (ochre when HDR). Bottom row: 44 px Ochre tactile fader (`hardware brightness`) + `%`. | Header + inline 40 px Ochre fader + `%` (display name + mode in tooltip). | `显示器未选择或已离线` or `不支持硬件亮度` |
| 6 | `display-sdr` | SDR 亮度 | Same as `display-brightness` with `SDR 内容亮度` label when HDR is active. | Inline 40 px Ochre fader + `%`. | When HDR off: `此屏当前未开启 HDR` |
| 7 | `action` | 快捷操作 | Whole tile clickable. Icon + action title + rendered monochrome keycaps (`Ctrl` `Shift` `S`) in `--font-mono`, or truncated executable name if no shortcut. Crisp active press feedback. | Icon + title + compact keycap row. | `快捷操作未选择或已删除` |
| 8 | `scene` | 场景 | Whole tile clickable. Icon + scene name + step count badge (`4 步`) + inline execution status line (`执行中…` / `已完成 4 步`). | Icon + scene name + `4 步` badge (status replaces badge briefly on run). | `场景未选择或已删除` |
| 9 | `bluetooth` | 蓝牙音频 | Whole tile clickable. Phone icon + device name + connection dot (`已连接` in Sage or `未连接`) + right action verb (`断开` / `连接`). | Icon + phone name + Sage/neutral status dot. | `手机未选择或已离线` |
| 10 | `clock` | 时钟 | Oversized `Bahnschrift` `HH:mm` (`--type-hero`) paired beside stacked `星期五` + `12月25日`. No scrollbar; scales cleanly inside tile. | Slightly tighter `28px` time + inline `12月25日`. | Always available |
| 11 | `performance` | CPU / 内存 | Two calibrated horizontal meter tracks (`CPU` in Cobalt, `内存` in Sage/Violet) with segmented background well and right-aligned tabular readouts (`24%`, `18.4 G`). | Compact two-line stack with thinner 6 px meter bars. | Inline error text (`采样不可用`) |
| 12 | `note` | 文字 | Clean title + readable multi-line user note (`--type-body`, 1.5 line-height, scrollable if overflowing). | Single/two-line clamped note. | Empty subtle hint (`在编辑模式中输入内容`) |

---

## 5. Self-Review Against the Brief (Two-Pass Revision)

Following the `frontend-design` two-pass process, here is what I changed from my initial design draft before writing any code:

1. **Rejected the "Braun near-black + international orange" first pass.**
   - *Why:* My first instinct for a "technical hardware desk console" was `#0E0F11` dark charcoal with a single bright `#FF5500` vermilion accent. Reviewing that against the `frontend-design` calibration notes revealed it landed squarely on AI cliché #2 (near-black + single bright vermilion accent).
   - *Change:* Shifted to matte anodized Graphite (`#181A1D` / `#1B1E23`) paired with a disciplined two-signal functional palette: **Cobalt Signal** (`#2F6BFF` / `#4D8EFF`) for audio/controls and **Ochre Filament** (`#D99020` / `#E5A132`) for display luminance/HDR, plus Alabaster Shell (`#ECEAE4`) for light mode. Every colour now carries domain meaning instead of acting as a generic accent splash.

2. **Replaced generic thin range sliders with recessed 40–44 px tactile fader bars.**
   - *Why:* The C# app used a thin gradient slider with a small round thumb. On a secondary touch screen or at 360×320, a thin slider is fiddly and visually indistinguishable from a default web form.
   - *Change:* Made the tactile full-height recessed fader bar (with subtle 10% scale ticks and a sharp leading needle) the single signature element of the UI. It directly satisfies the 40 px touch-target constraint while giving DeckHand an unmistakable physical-console identity.

3. **Cut all template chrome inherited from the C# screenshots.**
   - *Why:* The old C# UI carried `01 · AUDIO` numbered overlines, `INSPECTOR` / `MODULES` / `OUTPUT` ALL-CAPS mono eyebrows, `A · B` middle-dot chains, `→` button arrows, dot-grid wallpaper, and radial corner glows.
   - *Change:* Stripped every one of those out. Studio sections use unnumbered Chinese titles (they are a library, not a sequence), metadata uses clean spatial alignment or micro-tags, and surfaces rely on crisp 1px machined borders instead of glowing gradients.

4. **Reworked narrow Edit Mode (`360×320` and `480×640`) to use a bottom-sheet inspector.**
   - *Why:* In the first wireframe, keeping even a narrow side inspector squeezed the editable grid below usable touch widths at 480 px.
   - *Change:* Below `860px`, the inspector becomes an on-demand slide-up sheet triggered directly by selecting a tile (or via the single contextual inspector icon in the edit topbar), keeping the grid and the horizontal module palette comfortably usable even on a 360×320 secondary display.

---

## 6. Pass 2 Changes

1. **Horizontal overflow at narrow widths (≥ 360 px):** Removed fixed width / `min-width` bottlenecks across the topbar, fader rows, and tile internals. `.topbar__left` now flexes with `min-width: 0` while `.page-tabs` scrolls horizontally if needed and `.topbar__right` stays `flex-shrink: 0`; `.tile__fader-row .fader` uses `flex: 1 1 0%; width: auto; min-width: 0;`; `.fader__track` lowers `min-width` to `48px` (`40px` compact, `44px` narrow); `.meter-row` uses `minmax(0, 1fr)`; narrow typography/gaps tighten cleanly so nothing overflows horizontally at 360 px or 480 px.
2. **Flyout window fit (320–400 px):** Changed `.flyout-panel` to `width: min(356px, 100%); max-width: 356px;` and aligned `.flyout-stage` top-left (`align-items: flex-start; justify-content: flex-start;`) below `540px` instead of stretching to `100%`. Tightened flyout fader gaps and readout widths (`min-width: 38–42px`) with `flex-shrink: 0` header actions so the header, fader track, percentage readout, and mute button fit cleanly on one line across 320–400 px.
3. **Narrow grid packing:** Added `grid-auto-flow: dense;` to `.deck-grid` at `≤ 540px` and set `note` tiles to `--sm-span: 2` (full-width on narrow viewports) alongside fader tiles so single-column tiles pair up with zero empty half-row holes.
4. **Dropped coloured left stripes & differentiated tile hardware treatments:** Removed `.tile::before` stripes completely. Split tiles into three material classes—recessed instrument bays (`.tile--fader`), raised tactile hardware keys with bevel + 2 px bottom lip + press depression (`.tile--button`), and flush matte readout plates (`.tile--readout`)—leaving functional colour inside fader fills, icons, cycle pips, and state chips.
5. **Higher-luminance dark-mode fader fills & crisp needles:** Replaced the dim `opacity: 0.24` overlay with dedicated luminous directional gradient fill tokens (`--fader-fill-accent`, `--fader-fill-ochre`, `--fader-fill-sage`, `--fader-fill-violet`) and high-contrast needles (`#DFEEFF`, `#FFF7DF`, `#DDFDF0`) with 10% scale ticks layered above the fill, plus tuned light-mode fills while preserving AAA readout contrast.
6. **Removed per-tile edit noise & preserved keyboard accessibility:** Dropped the `属性` button from every tile. Tiles are now selected by clicking directly, displaying a clear 2 px cobalt selection ring + halo and showing the corner resize handle prominently on the selected tile. All tiles in edit mode are keyboard-focusable (`tabindex="0"`, `role="button"`, `aria-pressed`) with `Enter` / `Space` selection (focus preserved across re-render) and inner fader/button tab stops suppressed; below `860px`, selecting a tile or tapping the single topbar inspector icon toggles the bottom-sheet inspector.
