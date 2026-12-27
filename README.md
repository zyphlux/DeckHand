# DeckHand

[English](#english) | [中文](#中文)

---

## English

DeckHand is a desk-control hub for Windows 11. It brings volume, audio devices, multi-monitor brightness and HDR, media playback, power, quick launch and scene automation onto one freely arranged control surface. It is built for a secondary screen, a narrow edge window or the tray flyout, and works with mouse, keyboard or touch.

### Features

- **Control surface (Deck)**: a multi-page grid of tiles you can drag and resize. Tiles cover output/input volume, device switching, per-app volume and a mixer, monitor brightness and SDR brightness, HDR, media controls, power mode, keep awake, lock, screen off, value presets, a clock, performance stats and notes.
- **Launch tiles**: pick software from the Windows "All apps" list (including Store apps and Steam games, with their real icons), or a file, a folder, a Windows Settings page (Display, Sound, Bluetooth, Wi‑Fi, Windows Update and more) or a system tool (Control Panel, Task Manager, Device Manager and more).
- **Devices**: audio output and input, communications-device sync, displays, Bluetooth audio receiving.
- **Automate**: saved quick actions (launch a program, send a shortcut) and scenes that run steps in order.
- **Tray**: tray menu and a quick flyout for volume and brightness.
- **Interface**: Chinese and English, dark and light themes.
- **Lightweight**: the background host is event-driven with no polling, and UI windows are destroyed when hidden.

Every core feature is built in, with no third-party tools or cloud services. Capabilities your hardware doesn't support are shown as unavailable rather than hidden.

### Status

- The `rust-rewrite` branch is porting the app from C#/.NET (`src/`) to Rust + Tauri 2 + Svelte 5 (`rust/`). See [docs/rust/00-plan.md](docs/rust/00-plan.md).
- The C# app stays as the reference implementation. The Rust app reads the same settings files and speaks the same local protocol, so it is a drop-in replacement.
- Phone remote control over the LAN is planned but not implemented yet.

### Getting started (Rust app)

Requirements: Windows 11, Rust stable (MSVC toolchain), Node.js 24 with npm, Visual Studio 2022 Build Tools with the Windows SDK, and the WebView2 runtime.

```powershell
cd rust/app
npm install
npm run tauri dev      # run the UI and the background host for development
npm run tauri build    # build the installer (builds deckhand-host first)
```

Checks and tests:

```powershell
cd rust
cargo test --workspace   # core logic runs against a simulated adapter; no real device is changed
cd app
npm run check            # Svelte / TypeScript type check
```

C# reference app: build with `build.ps1`, start with `start.cmd`, verify with `scripts/verify.ps1`.

### Installing and upgrading

The installer recognises an existing DeckHand installation by its identifier, `com.deckhand.app`. When the installed version is older, it upgrades in place: one confirmation page, the same folder, no uninstall step. Your layout, scenes, settings, autostart and shortcuts are kept. DeckHand closes during the upgrade and starts again afterwards. Running the same version offers repair or uninstall, and an older installer can't replace a newer version.

For a release, raise the version in `rust/app/src-tauri/tauri.conf.json` (the installer's version) and keep `rust/app/package.json`, `rust/app/src-tauri/Cargo.toml` and `[workspace.package] version` in `rust/Cargo.toml` in step (the tray compares that one against GitHub; a host test fails if it drifts). Never change `identifier` or `productName`, or installers stop recognising existing installations. The installer script is `rust/app/src-tauri/installer.nsi`, Tauri's template with the DeckHand upgrade changes marked; re-sync it when upgrading `@tauri-apps/cli`.

DeckHand checks this repository's GitHub releases for a newer version: the tray every 6 hours, or **Settings → Software update → Check for updates** on demand. When it finds one, the tray shows a notification once per release, and Settings shows the notes and a Download button that opens the release page. Pre-releases count. Nothing is downloaded or installed automatically; run the new installer to upgrade in place. Automatic checks can be turned off in the same section. The result is cached in `update-check.json`.

### Repository layout

| Path | Contents |
|---|---|
| `rust/crates/deckhand-core` | Models, deck validation, command service, scenes, simulated adapter. Pure Rust, no Windows APIs |
| `rust/crates/deckhand-win` | windows-rs adapters: audio, displays, Bluetooth, metrics, shortcuts, app discovery |
| `rust/crates/deckhand-host` | Background host: single instance, named-pipe server, tray, state push |
| `rust/app` | Tauri 2 UI process (SvelteKit + TypeScript); talks to the host over the pipe |
| `src/`, `tests/` | C#/.NET reference implementation |
| `contracts/` | Local protocol contract |
| `docs/` | Product, design, architecture and progress documents |

### Local protocol

The UI and the background host talk only over a per-user **named pipe**. No TCP port is opened.

- **Transport**: the pipe name includes a SHA-256 prefix of the user SID and the Windows session ID, and remote clients are rejected. Each frame is a 4-byte little-endian length followed by UTF-8 JSON, up to 1 MiB.
- **Request**: `{"Id":"<GUID>","Type":"audio.volume.set","ResourceId":"…","Value":50,"Version":1}`. Field names are PascalCase and case-sensitive.
- **Reply**: `Id`, `Success`, `Code`, `Message`, `State`, `Value`. A successful write returns the read-back value and a fresh state snapshot.
- **Subscription**: `state.subscribe` keeps the connection open and pushes state when devices change, coalesced to at most once per 100 ms.
- **Safeguards**: a command allow-list, range checks, de-duplication by command GUID (`ID_CONFLICT`), and serialized execution (`BUSY` after 2 s in the queue). Launch targets must be absolute paths, http/https or `ms-settings:` URLs, or `shell:AppsFolder\` apps.

The full definition is in [contracts/local-ipc-v1.md](contracts/local-ipc-v1.md).

### Data and settings

Settings live in `%LocalAppData%\DeckHand`: `deck.json` (control-surface layout), `window*.json` (window placement), the workflow files (quick actions and scenes) and `audio-sync.json` (communications-device sync). On first start, settings are copied from the old `DeskControl` folder, which is kept as a backup.

### Documentation

| Document | Purpose |
|---|---|
| [Product goals and requirements](docs/01-product.md) | Positioning, users, features, scope, success criteria (Chinese) |
| [Software and interaction design](docs/02-design.md) | Pages, windows, touch, states, settings (Chinese) |
| [System architecture](docs/03-architecture.md) | Technology, process boundaries, protocol, permissions, data (Chinese) |
| [Implementation plan](docs/04-implementation.md) | Windows APIs, modules, milestones, tests (Chinese) |
| [Decisions, risks and references](docs/05-decisions.md) | Settled and open questions, references (Chinese) |
| [Rust rewrite plan](docs/rust/00-plan.md) | Architecture, milestones and process |
| [UI design plan](docs/rust/design/01-design-plan.md) | Colour, type, layout and interaction |

### License

Copyright © 2026 lzy-0321. All rights reserved.

This project is not open source. You may not copy, modify, distribute or otherwise use the code or assets in this repository without written permission from the copyright holder. See [LICENSE](LICENSE). Third-party components and their licenses are listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md), and the installer ships the full license texts of all dependencies (`THIRD-PARTY-LICENSES.txt`, generated by `npm run licenses` in `rust/app`). `.agents/skills` and `.claude/skills` are third-party development material under their own licenses.

---

## 中文

DeckHand 是一个 Windows 11 桌面控制中心：把音量、音频设备、多显示器亮度与 HDR、媒体播放、电源、快捷启动和场景自动化集中到一块可自由编排的控制面板上，适合放在副屏、窄边窗口或托盘弹出面板里，用鼠标、键盘或触摸操作。

### 功能

- **控制面板（Deck）**：多页、可拖拽缩放的磁贴网格。磁贴类型包括输出/输入音量、设备切换、应用音量与混音器、显示器亮度与 SDR 亮度、HDR 开关、媒体控制、电源模式、保持唤醒、锁屏、关闭屏幕、数值预设、时钟、性能监控和文字备忘。
- **启动磁贴**：从系统“所有应用”列表中选择软件（含商店应用和 Steam 游戏，显示真实图标），或选择文件、文件夹、Windows 设置页面（显示、声音、蓝牙、Wi‑Fi、Windows 更新等）和系统工具（控制面板、任务管理器、设备管理器等）。
- **设备**：音频输出/输入、通信设备同步、显示器、蓝牙音频接收。
- **自动化**：保存的快捷操作（启动程序、发送快捷键）和按顺序执行的场景。
- **托盘**：托盘菜单和快捷弹出面板，可快速调节音量和亮度。
- **界面**：中英文双语，深色/浅色主题。
- **轻量**：后台主机事件驱动、无轮询；界面窗口隐藏时即销毁。

核心功能全部内建，不依赖第三方工具或云服务；当前硬件不支持的能力会如实显示为不可用。

### 项目状态

- `rust-rewrite` 分支正在把应用从 C#/.NET（`src/`）重写为 Rust + Tauri 2 + Svelte 5（`rust/`）。计划见 [docs/rust/00-plan.md](docs/rust/00-plan.md)。
- C# 版本保留作参考实现。Rust 版本沿用相同的配置文件和本地协议，可以直接替换。
- 局域网手机遥控仍在规划中，尚未实现。

### 快速开始（Rust 版本）

环境要求：Windows 11、Rust stable（MSVC 工具链）、Node.js 24 与 npm、Visual Studio 2022 Build Tools（含 Windows SDK）、WebView2 运行时。

```powershell
cd rust/app
npm install
npm run tauri dev      # 开发运行（界面 + 后台主机）
npm run tauri build    # 打包安装程序（会先构建 deckhand-host）
```

检查与测试：

```powershell
cd rust
cargo test --workspace   # 核心逻辑使用模拟设备，不会改动真实设备
cd app
npm run check            # Svelte / TypeScript 类型检查
```

C# 参考版本：运行 `build.ps1` 构建，双击 `start.cmd` 启动，`scripts/verify.ps1` 验证。

### 安装与升级

安装程序通过标识 `com.deckhand.app` 识别已安装的 DeckHand。若已安装的版本较旧，会原地升级：只有一个确认页，沿用原文件夹，不先卸载。布局、场景、设置、开机启动和快捷方式都会保留。升级期间 DeckHand 会暂时关闭，完成后自动重新启动。运行相同版本的安装程序会提供修复或卸载；旧版本安装程序不能覆盖新版本。

发布新版本时，提高 `rust/app/src-tauri/tauri.conf.json` 中的版本号（即安装程序版本），并同步 `rust/app/package.json`、`rust/app/src-tauri/Cargo.toml` 以及 `rust/Cargo.toml` 中的 `[workspace.package] version`（托盘用它与 GitHub 比较版本；不一致时主机测试会失败）。不要修改 `identifier` 或 `productName`，否则安装程序将无法识别已有安装。安装脚本为 `rust/app/src-tauri/installer.nsi`，基于 Tauri 模板并标注了 DeckHand 的升级改动；升级 `@tauri-apps/cli` 时需要同步该文件。

DeckHand 会检查本仓库的 GitHub Releases 是否有新版本：托盘每 6 小时自动检查一次，也可以在 **设置 → 软件更新 → 检查更新** 手动检查。发现新版本时，托盘对每个版本只弹一次提醒；设置页会显示更新内容和「前往下载」按钮，点击打开发布页。预览版也算在内。不会自动下载或安装，运行新的安装程序即可覆盖升级。可以在同一区块关闭自动检查。检查结果缓存在 `update-check.json`。

### 目录结构

| 路径 | 内容 |
|---|---|
| `rust/crates/deckhand-core` | 数据模型、布局校验、命令服务、场景、模拟设备。纯 Rust，不调用 Windows API |
| `rust/crates/deckhand-win` | 基于 windows-rs 的系统适配：音频、显示器、蓝牙、性能、快捷操作、应用发现 |
| `rust/crates/deckhand-host` | 后台主机：单实例、命名管道服务、托盘、状态推送 |
| `rust/app` | Tauri 2 界面进程（SvelteKit + TypeScript），通过命名管道与主机通信 |
| `src/`、`tests/` | C#/.NET 参考实现 |
| `contracts/` | 本地协议契约 |
| `docs/` | 产品、设计、架构与进展文档 |

### 本地协议

界面与后台主机之间只通过当前用户的 **命名管道** 通信，不开放任何 TCP 端口。

- **传输**：管道名包含用户 SID 的 SHA-256 前缀和 Windows 会话 ID，并拒绝远程客户端。每帧为 4 字节小端长度 + UTF-8 JSON，单帧最大 1 MiB。
- **请求**：`{"Id":"<GUID>","Type":"audio.volume.set","ResourceId":"…","Value":50,"Version":1}`，字段名使用 PascalCase，大小写敏感。
- **响应**：包含 `Id`、`Success`、`Code`、`Message`、`State`、`Value`。写入成功后返回回读值和最新状态快照。
- **订阅**：`state.subscribe` 保持连接，设备变化时推送状态，最快每 100 ms 合并一次。
- **安全约束**：命令白名单、参数范围校验、按命令 GUID 去重（`ID_CONFLICT`）、主机串行执行（排队超过 2 秒返回 `BUSY`）。启动目标只接受绝对路径、http/https、`ms-settings:` 链接和 `shell:AppsFolder\` 应用。

完整定义见 [contracts/local-ipc-v1.md](contracts/local-ipc-v1.md)。

### 数据与配置

配置保存在 `%LocalAppData%\DeckHand`：`deck.json`（控制面板布局）、`window*.json`（窗口位置）、工作流文件（快捷操作与场景）和 `audio-sync.json`（通信设备同步）。首次启动时会自动从旧的 `DeskControl` 目录复制配置，旧目录保留作备份。

### 文档

| 文档 | 用途 |
|---|---|
| [产品目标与需求](docs/01-product.md) | 定位、用户、功能、范围与成功标准 |
| [软件与交互设计](docs/02-design.md) | 页面、多窗口、触摸、状态与配置体验 |
| [系统架构](docs/03-architecture.md) | 技术选型、进程边界、协议、权限与数据 |
| [实现与交付计划](docs/04-implementation.md) | Windows 接口、模块任务、里程碑与测试 |
| [决策、风险与资料](docs/05-decisions.md) | 已定事项、待验证事项、参考资料 |
| [Rust 重写计划](docs/rust/00-plan.md) | 架构、里程碑与流程 |
| [界面设计规范](docs/rust/design/01-design-plan.md) | 色彩、字体、布局与交互 |

### 许可

版权所有 © 2026 lzy-0321。保留所有权利。

本项目不是开源软件。未经版权所有者书面许可，不得复制、修改、分发或以其他方式使用本仓库中的代码和资源。详见 [LICENSE](LICENSE)。第三方组件及其许可见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)；安装包附带全部依赖库的许可文本（`THIRD-PARTY-LICENSES.txt`，在 `rust/app` 运行 `npm run licenses` 生成）。`.agents/skills` 与 `.claude/skills` 为第三方开发资料，适用其各自的许可。
