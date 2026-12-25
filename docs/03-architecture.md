# 系统架构

## 1. 建议技术栈

这些是设计基线，尚未通过原型验证。Windows 11 x64 为首发目标；Windows 10、ARM64 另行评估。手机规划 Android 和 iOS，首发顺序待确认。

| 层 | 选择 | 原因 |
|---|---|---|
| Windows 主机 | C# / .NET 10 LTS | Windows COM、WinRT、Win32 接入便利 |
| 桌面界面 | WPF + MVVM | 多窗口、托盘、窗口样式控制成熟；响应式页面导航，触摸分页可选 |
| 手机 App | Flutter / Dart | Android/iOS 共用大部分界面与协议代码 |
| 局域网服务 | ASP.NET Core Kestrel，HTTPS + WebSocket | 命令请求和状态推送分离 |
| 本地通信 | 当前用户 ACL 的 Named Pipe，版本化 JSON 消息 | 不为桌面界面额外开放网络端口 |
| 本地存储 | SQLite + JSON 布局字段 | 事务、版本迁移、配置关联 |
| 敏感信息 | Windows DPAPI；手机 Keychain/Keystore | 与普通配置、导出文件隔离 |

不优先用 Electron：主要工作是 Windows 设备集成，额外浏览器运行时不是必要条件。不强求手机与桌面共用 UI 代码，优先共享协议和组件语义。

## 2. 组件与边界

```mermaid
flowchart TB
  Desktop[WPF 主窗口与独立窗口] -->|Named Pipe| Host[用户会话 Control Host]
  Phone[Flutter 手机 App] -->|HTTPS / WSS| Gateway[局域网网关]
  Gateway --> Host
  Host --> Commands[命令校验与场景执行器]
  Host --> State[权威状态存储与事件发布]
  Commands --> Audio[音频适配器]
  Commands --> Display[显示器适配器]
  Commands --> Bluetooth[蓝牙音频适配器]
  Commands --> Automation[软件 / 快捷键 / 窗口]
  Display --> Worker[可恢复的显示器工作进程]
  Host --> Metrics[监控采样器]
  Metrics --> Sensors[可选传感器辅助进程]
  Audio --> State
  Display --> State
  Bluetooth --> State
  Metrics --> State
  Host --> DB[(配置数据库与凭据存储)]
```

Control Host 每个登录用户仅一个实例，启动桌面窗口时自动启动；包含托盘入口。关闭 UI 可以保留主机，退出应用则显式停止监听、计时和音频接收。不实现 Session 0 系统服务，以避免交互桌面、音频和蓝牙会话错位。

局域网网关在主机内运行，可关闭；本地界面与远程客户端统一进入命令层，不能绕过能力检查。显示器调用放入工作进程以处理阻塞；这只能隔离用户态故障，不能消除驱动/内核故障。传感器辅助进程仅在启用相关能力时启动。

所有子进程随一个安装包交付。主机通过受限 IPC 调用辅助进程；高权限辅助进程只提供固定能力，不接受任意路径/命令。安装与权限策略在技术验证后定稿。

## 3. 控制与状态模型

Host 是唯一权威状态源。流程：接收命令 → 身份/权限/参数校验 → 能力检查 → 按资源排队 → 执行 → 回读或等待系统通知 → 更新状态 → 发布结果。外部系统变化同样进入状态层。

每个资源保存稳定标识、显示名、能力、当前值、观测时间、状态质量、版本。名称只作展示；设备 ID 变化时重新匹配并要求必要确认，不能按列表下标绑定设备。

显示资源分别保存 colorMode、hdrSupported、hardwareBrightness、sdrWhiteLevel；支持性与当前状态分离。新增 display.sdrWhiteLevel.set，与 display.brightness.set（硬件）独立；模式变化时重新校验命令并刷新能力，不把 HDR/WCG 混为一谈。SDR 调节适配器未验证前对外报告不可写。

命令分为绝对设置（如音量设为 40）与有副作用动作（如快捷键）。客户端优先使用绝对值，避免多端 toggle 冲突。每个资源串行；亮度等连续写入合并为最新目标值。场景多资源按固定顺序申请执行权，冲突返回 BUSY，不死锁。

普通写入按主机接收顺序处理，可带 expectedRevision 防止覆盖过期配置。页面编辑必须检查版本。状态推送包含 serverEpoch 与递增 sequence；重连、epoch 改变或发现缺口时获取完整快照。命令结果和状态事件分别发送。

## 4. 协议草案 v1

| 接口 | 用途 |
|---|---|
| POST /v1/pairings | 使用一次性凭据发起配对；等电脑确认 |
| POST /v1/sessions | 以配对凭据换短期访问令牌 |
| GET /v1/capabilities | 查询版本与可用能力，需认证 |
| GET /v1/state | 取完整状态快照，需认证 |
| POST /v1/commands | 提交有类型的动作，返回命令 ID |
| GET /v1/commands/{id} | 查询执行结果，不重复提交 |
| GET /v1/events | WSS 升级，推送结果与状态 |

```json
{
  "protocolVersion": 1,
  "commandId": "uuid",
  "type": "display.brightness.set",
  "resourceId": "display:stable-id",
  "payload": { "percent": 40 },
  "expectedRevision": 28
}
```

主机根据动作类型限制超时与有效期，不允许客户端无限延长。相同客户端+commandId 去重。进程崩溃期间的副作用可能无法确认，返回 UNKNOWN，不承诺 exactly-once，不自动重试快捷键、文本输入、关机等操作。客户端不缓存离线命令。

错误码至少包含 UNAUTHORIZED、FORBIDDEN、NOT_SUPPORTED、DEVICE_OFFLINE、INVALID_ARGUMENT、BUSY、TIMEOUT、FOCUS_DENIED、STATE_CONFLICT、PARTIAL_SUCCESS、UNKNOWN。结果附用户可读说明与可重试标记，日志详情不直接暴露到手机。

## 5. 配对与局域网安全

- 遥控默认关闭，用户启用后仅在选定私有网络接口监听；不启用 UPnP 或公网映射。
- mDNS 用于发现，不作为信任依据；网络隔离或发现失败时支持手动地址。
- 电脑生成本地证书，二维码携带指纹、地址和短期一次性随机凭据。手机只对这次配对的主机校验固定证书，不全局关闭 TLS 校验。
- 手动配对需要核对双方短校验码及电脑确认；凭据一次使用、短期失效、限速。
- 确认后颁发独立客户端凭据，保存在平台安全存储；令牌可撤销，撤销同时关闭现有连接。
- 权限分为只读、常用控制、已保存快捷操作、高影响系统操作；默认不允许高影响操作。
- 手机触发已保存 actionId，不提交任意可执行路径、脚本或文本输入。高影响动作由主机签发短期确认挑战并校验授权。
- 防火墙提示与私有网络入站规则在启用遥控时处理。网络切到公共网络后暂停监听并提示。
- Host 锁屏时默认暂停远程控制；恢复需解锁。无密码登录/多用户切换场景按活动会话校验，不能控制其他用户会话。

## 6. 数据与存储

| 实体 | 关键字段 |
|---|---|
| DeviceBinding | id、系统标识、用户名称、能力、匹配信息 |
| Page / Widget | id、类型、绑定、参数、顺序、版本 |
| Layout | pageId、平台/设备、客户区尺寸类、组件位置、尺寸 |
| WindowPlacement | windowId、显示器绑定、普通/全屏模式、自由/半屏预设、工作区相对位置、恢复尺寸、置顶偏好 |
| Action | id、类型、参数、目标、权限分类 |
| Scene / Step | id、动作引用、顺序、超时、失败策略 |
| Client | id、名称、权限、凭据引用、最近连接 |
| Timer | id、类型、截止时间/暂停剩余时间 |
| Settings | schemaVersion、显示/启动/网络偏好 |

普通配置放在 LocalAppData 下应用目录；SQLite 事务更新，迁移前备份。导出带 schemaVersion 和校验信息，不含令牌、私钥及默认不含日志。导入进行大小/类型/路径检查，预览设备缺失和动作后再启用。

桌面 WindowPlacementService 负责工作区、任务栏和 DPI 换算；ResponsiveLayoutService 按每个窗口客户区宽高独立计算布局。原生贴靠/自由缩放是用户输入，不能被持续的预设恢复逻辑覆盖。布局计算短时合并尺寸事件，避免拖动窗口时反复写库；尺寸稳定后保存。半屏预设在工作区变化时重新计算，自由窗口只做可见范围修正。

性能数据默认仅内存环形缓存，避免持续写盘。日志轮转并设置上限，记录模块、错误码与命令关联 ID；不记录令牌、配对码、宏输入正文或完整个人文件路径。

## 7. 工程目录建议

```text
src/DeskControl.Domain             资源、动作、场景模型
src/DeskControl.Application        用例、执行器、状态服务
src/DeskControl.Windows            COM / WinRT / Win32 适配器
src/DeskControl.Host               生命周期、托盘、IPC、网关
src/DeskControl.Desktop            WPF 界面和窗口管理
src/DeskControl.DisplayWorker      显示器阻塞调用隔离
src/DeskControl.SensorWorker       可选硬件传感器
apps/mobile                       Flutter App
contracts                         JSON Schema 与协议样例
tests                             单元、协议、集成测试
docs                              产品与技术文档
```
