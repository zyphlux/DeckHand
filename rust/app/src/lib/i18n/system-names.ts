/**
 * Bidirectional system name mappings (zh-CN <-> en) for default page names
 * and default widget titles per docs/rust/02-quick-panel.md §9, plus
 * canonical Chinese host status/error constants used by MockClient.
 */
import type { UiLocale } from "$lib/api/types";

export const SYSTEM_PAGE_KEYS = {
  quick: "快捷",
  home: "主页",
  devices: "设备",
  mixer: "混音",
  tray: "托盘",
} as const;

const SYSTEM_PAGE_MAP: ReadonlyArray<{ zh: string; en: string }> = [
  { zh: "快捷", en: "Quick" },
  { zh: "主页", en: "Home" },
  { zh: "设备", en: "Devices" },
  { zh: "混音", en: "Mixer" },
  { zh: "托盘", en: "Tray" },
];

const PAGE_LOOKUP = new Map<string, { zh: string; en: string }>();
for (const entry of SYSTEM_PAGE_MAP) {
  PAGE_LOOKUP.set(entry.zh, entry);
  PAGE_LOOKUP.set(entry.en.toLowerCase(), entry);
}

/**
 * Translate a stored page name if it equals one of the known system page names
 * in either Chinese or English; otherwise return the user's custom name verbatim.
 */
export function formatSystemPageName(storedName: string, locale: UiLocale): string {
  const trimmed = storedName.trim();
  if (!trimmed) return storedName;
  const entry = PAGE_LOOKUP.get(trimmed) ?? PAGE_LOOKUP.get(trimmed.toLowerCase());
  if (!entry) return storedName;
  return locale === "en" ? entry.en : entry.zh;
}

/**
 * Default widget titles in either language that should be treated as automatic
 * (empty) so controls always render translated labels unless the user renames them.
 */
const SYSTEM_WIDGET_TITLES_ZH: ReadonlySet<string> = new Set([
  "声音",
  "音量",
  "主音量",
  "此刻",
  "负载",
  "系统负载",
  "麦克风",
  "输出",
  "输出切换条",
  "麦克风切换条",
  "指定输出",
  "循环输出",
  "应用音量",
  "混音",
  "应用混音器",
  "亮度",
  "屏幕亮度",
  "SDR 亮度",
  "HDR",
  "HDR 开关",
  "媒体",
  "媒体控制",
  "电源模式",
  "保持唤醒",
  "蓝牙",
  "蓝牙音频",
  "锁屏",
  "关闭屏幕",
  "时钟",
  "场景",
  "快捷操作",
  "数值预设",
  "启动目标",
  "文字备忘",
  "切换",
]);

const SYSTEM_WIDGET_TITLES_EN: ReadonlySet<string> = new Set([
  "sound",
  "volume",
  "master volume",
  "now",
  "load",
  "performance",
  "mic",
  "microphone",
  "output",
  "audio output",
  "output picker",
  "mic picker",
  "cycle output",
  "app volume",
  "mixer",
  "app mixer",
  "brightness",
  "display brightness",
  "sdr brightness",
  "hdr",
  "media",
  "power mode",
  "keep awake",
  "bluetooth",
  "lock",
  "screen off",
  "clock",
  "scene",
  "quick action",
  "preset",
  "launch",
  "note",
  "switch",
  "cycle",
]);

export function isSystemWidgetTitle(title: string | null | undefined): boolean {
  if (!title) return true;
  const trimmed = title.trim();
  if (!trimmed) return true;
  return (
    SYSTEM_WIDGET_TITLES_ZH.has(trimmed) ||
    SYSTEM_WIDGET_TITLES_EN.has(trimmed.toLowerCase())
  );
}

/**
 * Canonical Chinese wire messages emitted by the Rust host, shared here so
 * MockClient matches the wire contract without scattering CJK literals outside i18n/.
 */
export const MOCK_HOST_ZH = {
  ok: "已完成",
  metricsSample: "监控采样",
  commandFailed: "命令执行失败",
  cannotReadState: "无法读取主机状态",
  invalidUiSettings: "界面设置无效",
  valueRange: "数值必须为 0–100",
  muteRange: "静音值必须为 0 或 1",
  outputNotFound: "未找到指定的音频输出设备",
  noMic: "没有可用麦克风",
  micNotFound: "未找到指定的麦克风设备",
  appSessionNotFound: "找不到该应用的音频会话",
  commsNotRunning: "当前实例未运行通信设备同步",
  syncValueRange: "同步值必须为 0 或 1",
  syncDirRange: "同步方向必须为 output 或 input",
  displayNotFound: "显示器未找到或已离线",
  brightnessUnsupported: "此屏不支持硬件亮度控制",
  hdrOff: "此屏当前未开启 HDR",
  hdrUnsupported: "此显示器不支持 HDR",
  hdrRange: "HDR 开关值必须为 0 或 1",
  noMedia: "当前没有可控制的媒体",
  powerModeFailed: "无法切换电源模式",
  keepAwakeRange: "保持唤醒值必须为 0 或 1",
  invalidLaunchTarget: "启动目标无效",
  phoneNotFound: "未找到已配对的手机",
  btReady: "已就绪",
  btDisconnected: "未连接",
  btConnectedPrefix: "已连接 ",
  actionRequired: "请填写快捷操作名称与目标路径",
  actionNotFound: "快捷操作未找到或已删除",
  actionMissing: "快捷操作不存在",
  sceneRequired: "请填写场景名称",
  sceneNotFound: "场景未找到或已删除",
  sceneMissing: "场景不存在",
  unsupportedActionPrefix: "不支持的动作：",
} as const;
