/**
 * Curated Windows Settings pages and classic system tools for launch tiles.
 * Names live here (not in the i18n dictionaries) because they are catalog data
 * keyed by URI or tool key; both locales are kept side by side.
 */
import { getLocale } from "$lib/i18n/index.svelte";

interface Names {
  zh: string;
  en: string;
}

export interface SettingsPage {
  uri: string;
  names: Names;
  /** Icon glyph from lib/icons. */
  icon: string;
}

export interface SettingsGroup {
  key: string;
  names: Names;
  icon: string;
  pages: SettingsPage[];
}

export interface ToolMeta {
  names: Names;
  icon: string;
}

const p = (uri: string, zh: string, en: string, icon: string): SettingsPage => ({
  uri: `ms-settings:${uri}`,
  names: { zh, en },
  icon,
});

export const SETTINGS_GROUPS: SettingsGroup[] = [
  {
    key: "system",
    names: { zh: "系统", en: "System" },
    icon: "pc",
    pages: [
      p("display", "显示", "Display", "display-brightness"),
      p("nightlight", "夜间模式", "Night light", "moon"),
      p("sound", "声音", "Sound", "output-volume"),
      p("sound-devices", "所有声音设备", "All sound devices", "audio-device"),
      p("apps-volume", "音量合成器", "Volume mixer", "mixer"),
      p("notifications", "通知", "Notifications", "bell"),
      p("quiethours", "专注", "Focus", "target"),
      p("powersleep", "电源和睡眠", "Power & sleep", "power-mode"),
      p("batterysaver", "电池和节电模式", "Battery saver", "keep-awake"),
      p("storagesense", "存储", "Storage", "layers"),
      p("multitasking", "多任务处理", "Multitasking", "compact"),
      p("clipboard", "剪贴板", "Clipboard", "note"),
      p("remotedesktop", "远程桌面", "Remote Desktop", "pc"),
      p("about", "系统信息", "About", "info"),
    ],
  },
  {
    key: "devices",
    names: { zh: "蓝牙和设备", en: "Bluetooth & devices" },
    icon: "bluetooth",
    pages: [
      p("bluetooth", "蓝牙和设备", "Bluetooth & devices", "bluetooth"),
      p("printers", "打印机和扫描仪", "Printers & scanners", "layers"),
      p("mousetouchpad", "鼠标", "Mouse", "target"),
      p("devices-touchpad", "触摸板", "Touchpad", "target"),
      p("pen", "笔和 Windows Ink", "Pen & Windows Ink", "edit"),
      p("typing", "输入", "Typing", "note"),
      p("autoplay", "自动播放", "AutoPlay", "play"),
      p("usb", "USB", "USB", "pin"),
      p("mobile-devices", "移动设备", "Mobile devices", "phone"),
    ],
  },
  {
    key: "network",
    names: { zh: "网络和 Internet", en: "Network & internet" },
    icon: "globe",
    pages: [
      p("network-status", "网络状态", "Network status", "globe"),
      p("network-wifi", "WLAN", "Wi-Fi", "globe"),
      p("network-ethernet", "以太网", "Ethernet", "globe"),
      p("network-vpn", "VPN", "VPN", "lock"),
      p("network-mobilehotspot", "移动热点", "Mobile hotspot", "phone"),
      p("network-airplanemode", "飞行模式", "Airplane mode", "screen-off"),
      p("network-proxy", "代理", "Proxy", "sync"),
    ],
  },
  {
    key: "personalization",
    names: { zh: "个性化", en: "Personalization" },
    icon: "palette",
    pages: [
      p("personalization-background", "背景", "Background", "palette"),
      p("colors", "颜色", "Colors", "palette"),
      p("themes", "主题", "Themes", "palette"),
      p("lockscreen", "锁屏界面", "Lock screen", "lock"),
      p("personalization-start", "开始", "Start", "home"),
      p("taskbar", "任务栏", "Taskbar", "compact"),
      p("fonts", "字体", "Fonts", "note"),
    ],
  },
  {
    key: "apps",
    names: { zh: "应用", en: "Apps" },
    icon: "layers",
    pages: [
      p("appsfeatures", "安装的应用", "Installed apps", "layers"),
      p("defaultapps", "默认应用", "Default apps", "star"),
      p("startupapps", "启动", "Startup", "flame"),
      p("optionalfeatures", "可选功能", "Optional features", "plus"),
    ],
  },
  {
    key: "accounts",
    names: { zh: "账户", en: "Accounts" },
    icon: "phone",
    pages: [
      p("yourinfo", "你的信息", "Your info", "info"),
      p("signinoptions", "登录选项", "Sign-in options", "lock"),
      p("emailandaccounts", "电子邮件和账户", "Email & accounts", "bell"),
    ],
  },
  {
    key: "time",
    names: { zh: "时间和语言", en: "Time & language" },
    icon: "clock",
    pages: [
      p("dateandtime", "日期和时间", "Date & time", "clock"),
      p("regionlanguage", "语言和区域", "Language & region", "globe"),
      p("speech", "语音", "Speech", "input-volume"),
    ],
  },
  {
    key: "gaming",
    names: { zh: "游戏", en: "Gaming" },
    icon: "gamepad",
    pages: [
      p("gaming-gamebar", "Game Bar", "Game Bar", "gamepad"),
      p("gaming-gamedvr", "捕获", "Captures", "media"),
      p("gaming-gamemode", "游戏模式", "Game Mode", "performance"),
    ],
  },
  {
    key: "accessibility",
    names: { zh: "辅助功能", en: "Accessibility" },
    icon: "info",
    pages: [
      p("easeofaccess-display", "文本大小", "Text size", "note"),
      p("easeofaccess-colorfilter", "颜色滤镜", "Color filters", "palette"),
      p("easeofaccess-magnifier", "放大镜", "Magnifier", "search"),
      p("easeofaccess-narrator", "讲述人", "Narrator", "output-volume"),
      p("easeofaccess-keyboard", "键盘", "Keyboard", "note"),
    ],
  },
  {
    key: "privacy",
    names: { zh: "隐私和安全性", en: "Privacy & security" },
    icon: "lock",
    pages: [
      p("windowsdefender", "Windows 安全中心", "Windows Security", "lock"),
      p("privacy-location", "位置", "Location", "target"),
      p("privacy-webcam", "摄像头", "Camera", "media"),
      p("privacy-microphone", "麦克风", "Microphone", "input-volume"),
      p("findmydevice", "查找我的设备", "Find my device", "search"),
    ],
  },
  {
    key: "update",
    names: { zh: "Windows 更新", en: "Windows Update" },
    icon: "refresh",
    pages: [
      p("windowsupdate", "Windows 更新", "Windows Update", "refresh"),
      p("windowsupdate-history", "更新历史记录", "Update history", "clock"),
      p("windowsupdate-options", "高级选项", "Advanced options", "sliders"),
      p("recovery", "恢复", "Recovery", "sync"),
      p("troubleshoot", "疑难解答", "Troubleshoot", "alert"),
      p("activation", "激活", "Activation", "check"),
    ],
  },
];

/** Keys match deckhand-win's SYSTEM_TOOLS; the backend reports which exist. */
export const TOOL_META: Record<string, ToolMeta> = {
  control: { names: { zh: "控制面板", en: "Control Panel" }, icon: "sliders" },
  taskmgr: { names: { zh: "任务管理器", en: "Task Manager" }, icon: "performance" },
  explorer: { names: { zh: "文件资源管理器", en: "File Explorer" }, icon: "folder" },
  devmgmt: { names: { zh: "设备管理器", en: "Device Manager" }, icon: "pc" },
  diskmgmt: { names: { zh: "磁盘管理", en: "Disk Management" }, icon: "layers" },
  compmgmt: { names: { zh: "计算机管理", en: "Computer Management" }, icon: "pc" },
  services: { names: { zh: "服务", en: "Services" }, icon: "settings" },
  eventvwr: { names: { zh: "事件查看器", en: "Event Viewer" }, icon: "alert" },
  taskschd: { names: { zh: "任务计划程序", en: "Task Scheduler" }, icon: "clock" },
  mmsys: { names: { zh: "声音（经典）", en: "Sound (classic)" }, icon: "output-volume" },
  ncpa: { names: { zh: "网络连接", en: "Network Connections" }, icon: "globe" },
  powercfg: { names: { zh: "电源选项", en: "Power Options" }, icon: "power-mode" },
  appwiz: { names: { zh: "程序和功能", en: "Programs and Features" }, icon: "layers" },
  sysdm: { names: { zh: "系统属性", en: "System Properties" }, icon: "info" },
  resmon: { names: { zh: "资源监视器", en: "Resource Monitor" }, icon: "performance" },
  msinfo32: { names: { zh: "系统信息", en: "System Information" }, icon: "info" },
  msconfig: { names: { zh: "系统配置", en: "System Configuration" }, icon: "sliders" },
  cleanmgr: { names: { zh: "磁盘清理", en: "Disk Cleanup" }, icon: "trash" },
  regedit: { names: { zh: "注册表编辑器", en: "Registry Editor" }, icon: "terminal" },
  cmd: { names: { zh: "命令提示符", en: "Command Prompt" }, icon: "terminal" },
  powershell: { names: { zh: "Windows PowerShell", en: "Windows PowerShell" }, icon: "terminal" },
};

/** File name (lower case) of each tool, for naming tiles saved before a title was set. */
const TOOL_BY_FILE: Record<string, string> = {
  "control.exe": "control",
  "taskmgr.exe": "taskmgr",
  "explorer.exe": "explorer",
  "devmgmt.msc": "devmgmt",
  "diskmgmt.msc": "diskmgmt",
  "compmgmt.msc": "compmgmt",
  "services.msc": "services",
  "eventvwr.msc": "eventvwr",
  "taskschd.msc": "taskschd",
  "mmsys.cpl": "mmsys",
  "ncpa.cpl": "ncpa",
  "powercfg.cpl": "powercfg",
  "appwiz.cpl": "appwiz",
  "sysdm.cpl": "sysdm",
  "resmon.exe": "resmon",
  "msinfo32.exe": "msinfo32",
  "msconfig.exe": "msconfig",
  "cleanmgr.exe": "cleanmgr",
  "regedit.exe": "regedit",
  "cmd.exe": "cmd",
  "powershell.exe": "powershell",
};

export function localName(names: Names): string {
  return getLocale() === "en" ? names.en : names.zh;
}

const PAGE_BY_URI = new Map(
  SETTINGS_GROUPS.flatMap((g) => g.pages.map((page) => [page.uri.toLowerCase(), page] as const))
);

export function settingsPageFor(target: string): SettingsPage | null {
  return PAGE_BY_URI.get(target.trim().toLowerCase()) ?? null;
}

/** Catalog entry for a tool path under the Windows directory, if it is one. */
export function toolFor(target: string): ToolMeta | null {
  const trimmed = target.trim();
  if (!/^[a-z]:\\windows\\/i.test(trimmed)) return null;
  const file = trimmed.split(/[\\/]/).pop()?.toLowerCase() ?? "";
  const key = TOOL_BY_FILE[file];
  return key ? TOOL_META[key] : null;
}

/** Localized name and glyph for a known settings page or tool target. */
export function systemTargetInfo(
  target: string | null | undefined
): { name: string; icon: string } | null {
  if (!target) return null;
  const page = settingsPageFor(target);
  if (page) return { name: localName(page.names), icon: page.icon };
  const tool = toolFor(target);
  return tool ? { name: localName(tool.names), icon: tool.icon } : null;
}
