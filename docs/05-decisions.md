# 决策、风险与参考资料

## 1. 已确认与建议分离

| 事项 | 状态 |
|---|---|
| 音频切换、亮度、蓝牙接收内建，无外部辅助工具依赖 | 用户已确认 |
| shortcut 指软件快捷方式/快捷键，不是 Shotcut 剪辑软件 | 用户已确认 |
| 多页面、多个窗口、局域网手机 App | 用户已确认 |
| 副屏可能无触摸；支持竖屏仅占一半，不依赖全屏或滑动 | 用户已确认；键鼠导航与响应式半屏纳入 P0 |
| 需求表中的扩展功能 | 用户认可，按阶段实现 |
| WPF/.NET 主机 + Flutter 手机、SQLite、HTTPS/WSS | 本文建议，M0 后定稿 |
| Windows 11 x64 首发 | 本文建议，用户系统版本尚待检测 |
| Android/iOS 首发顺序 | 待确认，不阻碍协议和 Windows 开发 |
| 商品名称、收费方式、视觉品牌、分发渠道 | 未决定，不属于当前实现前置条件 |

## 2. 核心风险和处理

| 风险 | 影响 | 处理 |
|---|---|---|
| 默认音频切换涉及兼容互操作 | 系统更新可能失效 | 独立适配器、版本测试、清晰错误；不退回外部工具伪装内建 |
| DDC/CI 与驱动/固件不一致 | 无法调光、阻塞，极端情况下系统故障 | 保守探测、设备排除、串行限速；不能宣称进程隔离消除内核风险 |
| WinRT 蓝牙桌面/打包条件 | 连接建立或持续播放失败 | M0 使用最终拟采用环境验证，必要时内置专用组件 |
| 输入焦点与 UIPI | 快捷键误发或不能控制高权限程序 | 验证目标，拒绝不安全发送；不默认整应用提权 |
| 手机网络与系统后台限制 | 发现失败、连接中断 | 手动配对、显式授权、前台重连；不承诺跨网/后台常连 |
| 功能膨胀 | 开发延迟、质量下降 | 按里程碑闭环，完整范围保留但进阶能力独立交付 |
| 全部内建的维护成本 | 同时维护多种设备接口 | 模块化、能力模型、兼容测试、故障隔离 |

## 3. 竞品定位依据

资料调查日期：2026-09-13；未进行完整安装对比测试。未在文档中找到某项能力不等于产品不支持。

- [TouchCompanion](https://amsatools.com/touchcompanion)：最直接的普通副屏软件对标，已提供组件、监控、宏与焦点处理。
- [Virtual Stream Deck](https://www.elgato.com/uk/en/explorer/products/stream-deck/virtual-stream-deck-beta-overview/)：多面板、插件与宏生态，存在解锁条件。
- [CORSAIR XENEON EDGE 组件](https://www.corsair.com/us/en/explorer/gamer/monitors/what-can-i-use-the-xeneon-edge-for/)：音量、系统监控和应用启动等组合已存在。
- [Macro Deck](https://github.com/Macro-Deck-App)：免费开源与手机/浏览器控制，手机遥控本身不是差异化。
- [AIDA64 SensorPanel](https://www.aida64.com/user-manual/sensorpanel/designing-new-panel)：监控面板与显示器布局对标。

本产品差异化是待验证假设：统一安装、减少配置、核心能力内建、通用屏幕、真实状态与设备恢复。不能宣传“市场唯一”或把尚未测量的轻量稳定当作事实。

## 4. 实现参考资料

以下链接是接口与选型依据，具体兼容范围以开发时的官方资料、锁定版本和实测为准。

| 来源 | 用途 |
|---|---|
| [微软 Core Audio](https://learn.microsoft.com/en-us/windows/win32/coreaudio/core-audio-apis-in-windows-vista) | 设备、端点、会话音量；不作为默认设备设置接口已公开的依据 |
| [微软 Monitor Configuration](https://learn.microsoft.com/en-us/windows/win32/monitor/monitor-configuration) | DDC/CI 显示器控制 |
| [微软蓝牙音频接收](https://learn.microsoft.com/en-us/windows/apps/develop/media-playback/enable-remote-audio-playback) | AudioPlaybackConnection 生命周期和远端音频接收 |
| [.NET 支持政策](https://learn.microsoft.com/en-us/dotnet/core/releases-and-support) | 运行时选型与维护 |
| [Flutter 支持平台](https://docs.flutter.dev/reference/supported-platforms) | Android/iOS 平台规划 |
| [LibreHardwareMonitor 源码](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) | 候选内嵌传感器能力与许可证评估 |

引用用于支持接口可用性和候选方案，不代表所有功能通过正式公开 API 实现。尤其音频路由、默认设备切换、焦点保持与硬件传感器必须保留验证记录。

## 5. 后续决策记录格式

每个重大变更记录：日期、问题、候选方案、最终决定、理由、受影响需求、验证证据、可逆性。优先记录安装方式、音频兼容适配器、手机首发平台和传感器权限方案。
