import { zhCN, type MessageKey, type Messages } from "./zh-CN";
import { en } from "./en";
import { formatSystemPageName, isSystemWidgetTitle } from "./system-names";

export type { MessageKey, Messages };
export type Locale = "zh-CN" | "en";
export { isSystemWidgetTitle };

let currentLocale = $state<Locale>("zh-CN");

export function getLocale(): Locale {
  return currentLocale;
}

export function setLocale(next: Locale): void {
  currentLocale = next;
  if (typeof document !== "undefined") {
    document.documentElement.lang = next;
  }
}

export function detectSystemLocale(): Locale {
  if (typeof navigator !== "undefined" && typeof navigator.language === "string") {
    if (navigator.language.toLowerCase().startsWith("zh")) {
      return "zh-CN";
    }
  }
  return "en";
}

function lookup(dict: Messages, key: string): string {
  const parts = key.split(".");
  let node: unknown = dict;
  for (const part of parts) {
    if (node && typeof node === "object" && part in node) {
      node = (node as Record<string, unknown>)[part];
    } else {
      return key;
    }
  }
  return typeof node === "string" ? node : key;
}

export function t(key: MessageKey, params?: Record<string, string | number>): string {
  const dict: Messages = currentLocale === "en" ? en : zhCN;
  const raw = lookup(dict, key);
  if (!params) return raw;
  return raw.replace(/\{(\w+)\}/g, (match, name: string) =>
    Object.prototype.hasOwnProperty.call(params, name) ? String(params[name]) : match
  );
}

/** Display a stored page name with system-name translation (zh-CN <-> en). */
export function displayPageName(storedName: string): string {
  return formatSystemPageName(storedName, currentLocale);
}

/** Format HH:mm for the header and clock widget using Intl.DateTimeFormat(locale). */
export function formatTimeShort(date: Date): string {
  return new Intl.DateTimeFormat(currentLocale, {
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  }).format(date);
}

/** Format HH:mm:ss for sync / metrics timestamps using Intl.DateTimeFormat(locale). */
export function formatTimeLong(date: Date): string {
  return new Intl.DateTimeFormat(currentLocale, {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
    hourCycle: "h23",
  }).format(date);
}

/** Format a date and time of day, e.g. for the last update check. */
export function formatDateTime(date: Date): string {
  return new Intl.DateTimeFormat(currentLocale, {
    month: "numeric",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  }).format(date);
}

/** Format compact month/day + short weekday for the clock widget. */
export function formatDateShort(date: Date): string {
  return new Intl.DateTimeFormat(currentLocale, {
    month: "numeric",
    day: "numeric",
    weekday: "short",
  }).format(date);
}

/**
 * Exact Chinese -> English translations for known messages emitted by
 * deckhand-core, deckhand-win, src-tauri, and MockClient.
 */
const HOST_MESSAGES_EN: Record<string, string> = {
  // deckhand-core/src/command.rs
  "不支持启动": "Launching is not supported",
  "协议版本不兼容": "Incompatible protocol version",
  "命令 ID 无效": "Invalid command ID",
  "启动目标无效": "Invalid launch target",
  "命令参数无效": "Invalid command arguments",
  "数值必须为 0–100": "Value must be between 0 and 100",
  "静音值必须为 0 或 1": "Mute value must be 0 or 1",
  "设备标识无效": "Invalid device ID",
  "同步方向必须为 output/input，值为 0 或 1":
    "Sync direction must be output/input with value 0 or 1",
  "不支持的动作": "Unsupported action",
  "主机忙，请稍后重试": "Host is busy — try again shortly",
  "结果未确认：主机状态异常": "Result unconfirmed: host state error",
  "相同 ID 不得提交不同命令": "Duplicate command ID with different payload",
  "已完成": "Done",
  "监控采样": "Metrics sample",

  // deckhand-core/src/deck.rs
  "网格尺寸无效": "Invalid grid size",
  "主页配置版本或页面数量无效。": "Invalid deck version or page count.",
  "页面名称、顺序或标识无效；位置编号不能重复。":
    "Invalid page name, order, or ID; positions must be unique.",
  "页面列数无效。": "Invalid column count.",
  "模块内容或尺寸无效。": "Invalid control content or size.",
  "模块位置重叠，请移动到空白位置。": "Controls overlap — move to an empty slot.",
  "默认主页不存在。": "Home page does not exist.",
  "托盘快捷面板页面不存在。": "Tray panel page does not exist.",
  "页面不存在": "Page does not exist",
  "主页配置损坏，已保留原文件；请备份并移开 deck.json 后再保存。":
    "Deck config is corrupted and preserved. Back up and move deck.json before saving.",

  // deckhand-core/src/frame.rs & settings.rs & ui_settings.rs & sim.rs
  "消息过大": "Message too large",
  "消息长度无效": "Invalid message length",
  "空消息": "Empty message",
  "无效配置路径": "Invalid config path",
  "窗口配置无效或版本不兼容": "Invalid or incompatible window config",
  "无效窗口标识": "Invalid window ID",
  "原配置损坏或版本不兼容，已保留原文件；请先备份并移开该文件":
    "Config is corrupted or incompatible and was preserved. Back up and move it first.",
  "界面设置无效": "Invalid UI settings",
  "找不到该应用的音频会话": "Audio session for this app was not found",
  "找不到显示器": "Display not found",
  "缺少数值": "Missing value",

  // deckhand-core/src/workflow.rs
  "快捷操作参数无效": "Invalid quick action parameters",
  "快捷键必须指定本地 exe 程序": "Shortcuts must target a local .exe program",
  "请选择完整本地路径或 http/https 网址": "Enter a full local path or an http/https URL",
  "场景需要名称及 1–12 个动作": "Scene requires a name and 1–12 steps",
  "场景数值超出范围": "Scene value is out of range",
  "静音值无效": "Invalid mute value",
  "场景动作不受支持": "Unsupported scene action",
  "场景设备/快捷操作缺失": "Missing device or action in scene step",
  "快捷键必须以普通按键结束": "Shortcut must end with a regular key",
  "请使用修饰键加一个普通按键": "Use modifier keys followed by a regular key",
  "工作流配置版本无效": "Invalid workflow config version",
  "标识重复": "Duplicate ID",
  "原工作流配置损坏，保留原文件，禁止覆盖":
    "Workflow config is corrupted and preserved; overwriting is blocked",
  "最多保存 100 个快捷操作和 100 个场景": "At most 100 quick actions and 100 scenes can be saved",
  "快捷操作不存在": "Quick action does not exist",
  "场景不存在": "Scene does not exist",
  "场景超过执行时间预算": "Scene exceeded execution time limit",
  "不支持监控": "Monitoring is not supported",

  // deckhand-win/src/adapter.rs
  "未建立音频连接": "No audio connection",
  "已断开": "Disconnected",
  "显示器读取失败": "Failed to read displays",
  "当前没有可控制的媒体": "No controllable media playing",
  "无法锁屏": "Unable to lock screen",
  "无法关闭屏幕": "Unable to turn off screen",
  "此实例未启用通信设备同步": "Communication device sync is not enabled on this instance",

  // deckhand-win/src/audio/mod.rs
  "只读模式已阻止设备写入": "Device writes are blocked in read-only mode",
  "设备已离线": "Device is offline",
  "音量必须在 0 到 1 之间": "Volume must be between 0 and 1",
  "音量回读未确认": "Volume readback unconfirmed",
  "静音状态回读未确认": "Mute state readback unconfirmed",
  "默认设备回读未确认": "Default device readback unconfirmed",
  "无法启动音频工作线程": "Failed to start audio worker thread",
  "音频工作线程已停止": "Audio worker thread stopped",

  // deckhand-win/src/bluetooth.rs & host status strings
  "无法为该设备建立音频接收": "Cannot open audio receiver for this device",
  "请求超时": "Request timed out",
  "系统拒绝": "Denied by system",
  "未知错误": "Unknown error",
  "蓝牙音频已建立": "Bluetooth audio connected",
  "蓝牙音频已断开": "Bluetooth audio disconnected",
  "已就绪": "Ready",
  "未连接": "Not connected",
  "模拟状态": "Simulated",

  // deckhand-win/src/comms_sync.rs
  "未知的同步方向": "Unknown sync direction",
  "无法保存通信设备同步设置": "Failed to save communication sync settings",
  "无法启动通信设备同步线程": "Failed to start communication sync thread",
  "通信设备同步线程已停止": "Communication sync thread stopped",
  "未知设备": "Unknown device",

  // deckhand-win/src/display/
  "显示器调用超时，结果未确认；写入可能已发生，请刷新确认":
    "Display call timed out; change may have applied — refresh to verify",
  "显示器工作线程启动失败或意外退出": "Display worker failed to start or exited unexpectedly",
  "亮度百分比或范围无效": "Invalid brightness percentage or range",
  "显示器已离线": "Display is offline",
  "映射不明确、不支持或亮度超出范围":
    "Ambiguous display mapping, unsupported, or brightness out of range",
  "显示拓扑正在变化，请刷新": "Display topology is changing — please refresh",
  "复制显示存在多个目标，暂不映射 SDR 白电平":
    "Duplicated display has multiple targets; SDR white level mapping disabled",
  "目标 HDR 屏幕不可用或映射不明确，请刷新":
    "Target HDR display unavailable or ambiguous — please refresh",
  "HDR 状态已改变，无法设置 SDR 亮度": "HDR state changed — cannot set SDR brightness",
  "显示模式已改变，SDR 调整停止": "Display mode changed — SDR adjustment stopped",
  "SDR 白电平写入后回读不一致，请刷新": "SDR white level readback mismatch — please refresh",
  "显示器不支持 HDR": "Display does not support HDR",
  "写入后无法回读": "Unable to read back after writing",
  "亮度回读与目标不一致，请刷新确认": "Brightness readback mismatch — refresh to verify",
  "物理显示器映射不明确，硬件控制已禁用":
    "Ambiguous physical display mapping — hardware control disabled",
  "显示器枚举失败": "Failed to enumerate displays",
  "未匹配到显示目标": "No matching display target",
  "无 DDC/CI 物理显示器接口": "No DDC/CI physical display interface",

  // deckhand-win/src/metrics.rs, power.rs, shortcuts.rs
  "无法读取 CPU 时间": "Unable to read CPU time",
  "无法读取内存": "Unable to read memory",
  "无法读取网络流量": "Unable to read network traffic",
  "电源模式无效": "Invalid power mode",
  "无法切换电源模式": "Unable to switch power mode",
  "无法保持唤醒": "Unable to keep system awake",
  "快捷操作目标不存在": "Quick action target does not exist",
  "快捷操作初始化失败": "Failed to initialize quick action",
  "快捷操作线程启动失败": "Failed to start quick action thread",
  "快捷操作执行失败": "Failed to execute quick action",
  "目标程序尚未运行或没有可用窗口": "Target app is not running or has no available window",
  "FOCUS_DENIED：无法激活目标窗口，未发送快捷键":
    "FOCUS_DENIED: Unable to focus target window; shortcut was not sent",
  "快捷键发送未确认，目标可能需要更高权限":
    "Shortcut delivery unconfirmed; target may require elevated privileges",

  // src-tauri & MockClient
  "找不到本地应用数据目录": "Local app data folder not found",
  "布局配置不可用": "Deck config unavailable",
  "无法访问布局配置": "Unable to access deck config",
  "界面设置不可用": "UI settings unavailable",
  "无法保存界面设置": "Failed to save UI settings",
  "已保存界面设置，但未能通知其他窗口": "UI settings saved, but failed to notify other windows",
  "无法访问界面设置": "Unable to access UI settings",
  "主机响应标识不匹配": "Host reply ID mismatch",
  "连接主机超时": "Timed out connecting to host",
  "主机请求超时，结果未确认": "Host request timed out — result unconfirmed",
  "主机启动超时": "Host startup timed out",
  "未找到指定的音频输出设备": "Audio output device not found",
  "没有可用麦克风": "No microphone available",
  "未找到指定的麦克风设备": "Microphone device not found",
  "当前实例未运行通信设备同步": "Communication device sync is not running on this instance",
  "同步值必须为 0 或 1": "Sync value must be 0 or 1",
  "同步方向必须为 output 或 input": "Sync direction must be output or input",
  "显示器未找到或已离线": "Display not found or offline",
  "此屏不支持硬件亮度控制": "This display does not support hardware brightness control",
  "此屏当前未开启 HDR": "HDR is not enabled on this display",
  "此显示器不支持 HDR": "This display does not support HDR",
  "HDR 开关值必须为 0 或 1": "HDR value must be 0 or 1",
  "保持唤醒值必须为 0 或 1": "Keep awake value must be 0 or 1",
  "未找到已配对的手机": "Paired phone not found",
  "请填写快捷操作名称与目标路径": "Enter a name and target path",
  "快捷操作未找到或已删除": "Quick action not found or deleted",
  "请填写场景名称": "Enter a scene name",
  "场景未找到或已删除": "Scene not found or deleted",
  "命令执行失败": "Command failed",
  "无法读取主机状态": "Unable to read host state",
  "后台任务失败": "Background task failed",
  "检查更新过于频繁，请稍后再试": "Too many update checks. Try again later.",
  "更新信息过大": "Update response was too large",
  "无法解析更新信息": "Couldn't read the update response",
  "无法保存更新检查结果": "Couldn't save the update check result",
  "无法保存更新设置": "Couldn't save update settings",
  "更新链接无效": "Invalid update link",
  "无法打开浏览器": "Couldn't open the browser",
};

const HOST_PREFIXES_EN: ReadonlyArray<readonly [string, string]> = [
  ["结果未确认：", "Result unconfirmed: "],
  ["主机通信失败：", "Host communication failed: "],
  ["无法打开窗口：", "Failed to open window: "],
  ["通信设备同步失败：", "Communication sync failed: "],
  ["无法监听音频设备变化：", "Failed to watch audio device changes: "],
  ["蓝牙音频操作失败：", "Bluetooth audio failed: "],
  ["蓝牙音频连接失败：", "Bluetooth audio connection failed: "],
  ["无效或重复快捷键：", "Invalid or duplicate shortcut key: "],
  ["快捷操作启动失败：", "Failed to launch quick action: "],
  ["不支持的动作：", "Unsupported action: "],
  ["无法精确识别 HDR/WCG：", "Unable to determine HDR/WCG state: "],
  ["SDR 白电平读取失败：", "Failed to read SDR white level: "],
  ["显示拓扑读取失败：", "Failed to read display topology: "],
  ["Windows 拒绝 SDR 白电平设置：", "Windows rejected SDR white level change: "],
  ["无法切换 HDR：", "Unable to toggle HDR: "],
  ["亮度写入失败：", "Failed to write brightness: "],
  ["无法初始化网络：", "Network unavailable: "],
  ["无法设置网络超时：", "Network unavailable: "],
  ["无法连接更新服务器：", "Couldn't reach the update server: "],
  ["无法创建网络请求：", "Couldn't create the request: "],
  ["更新服务器没有响应：", "The update server didn't respond: "],
  ["无法读取服务器响应：", "Couldn't read the server response: "],
  ["读取更新信息失败：", "Couldn't read the update response: "],
  ["更新服务器返回错误：", "The update server returned an error: "],
];

const CODE_FALLBACKS_EN: Record<string, string> = {
  BUSY: "Host is busy — try again shortly",
  ID_CONFLICT: "Duplicate command ID with different payload",
  VERSION_MISMATCH: "Incompatible protocol version",
  NOT_SUPPORTED: "Unsupported action",
  INVALID_ARGUMENT: "Invalid command arguments",
  DEVICE_ERROR: "Device operation failed",
  UNKNOWN: "Unknown error",
};

const CODE_FALLBACKS_ZH: Record<string, string> = {
  BUSY: "主机忙，请稍后重试",
  ID_CONFLICT: "相同 ID 不得提交不同命令",
  VERSION_MISMATCH: "协议版本不兼容",
  NOT_SUPPORTED: "不支持的动作",
  INVALID_ARGUMENT: "命令参数无效",
  DEVICE_ERROR: "设备操作失败",
  UNKNOWN: "未知错误",
};

const SCENE_ERR_RE =
  /^场景已完成 (\d+)\/(\d+) 步；第 (\d+) 步失败：(.+)。已停止后续动作，未回滚。$/;
const AUDIO_WIN_ERR_RE = /^音频设备操作失败（(.+)）$/;
const BT_CONNECTED_RE = /^已连接 (.+)$/;

function translateMessageToEn(msg: string): string {
  const exact = HOST_MESSAGES_EN[msg];
  if (exact) return exact;

  const btMatch = BT_CONNECTED_RE.exec(msg);
  if (btMatch) {
    return `Connected to ${btMatch[1]}`;
  }

  const sceneMatch = SCENE_ERR_RE.exec(msg);
  if (sceneMatch) {
    const [, completed, total, step, inner] = sceneMatch;
    return `Scene completed ${completed}/${total} steps; step ${step} failed: ${translateMessageToEn(inner)}. Remaining steps stopped without rollback.`;
  }

  const audioMatch = AUDIO_WIN_ERR_RE.exec(msg);
  if (audioMatch) {
    return `Audio device operation failed (${audioMatch[1]})`;
  }

  for (const [zhPrefix, enPrefix] of HOST_PREFIXES_EN) {
    if (msg.startsWith(zhPrefix)) {
      const rest = msg.slice(zhPrefix.length);
      return `${enPrefix}${translateMessageToEn(rest)}`;
    }
  }

  return msg;
}

/**
 * Translate known Chinese host/Tauri error messages into English when locale is `en`,
 * falling back to the original message for unknown strings.
 */
export function hostError(
  code?: string | null,
  message?: string | null
): string {
  const trimmed = message?.trim() ?? "";
  if (currentLocale === "en") {
    if (trimmed) {
      return translateMessageToEn(trimmed);
    }
    if (code && CODE_FALLBACKS_EN[code]) {
      return CODE_FALLBACKS_EN[code];
    }
    return en.errors.operationFailed;
  }

  if (trimmed) return trimmed;
  if (code && CODE_FALLBACKS_ZH[code]) {
    return CODE_FALLBACKS_ZH[code];
  }
  return zhCN.errors.operationFailed;
}
