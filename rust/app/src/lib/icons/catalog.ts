/**
 * Curated icon keys available in Icon.svelte for the Inspector icon picker.
 */
export interface IconOption {
  key: string;
  label: string;
}

export const ICON_PICKER_OPTIONS: readonly IconOption[] = [
  { key: "output-volume", label: "扬声器" },
  { key: "audio-device", label: "耳机" },
  { key: "input-volume", label: "麦克风" },
  { key: "output-picker", label: "输出条" },
  { key: "audio-cycle", label: "循环" },
  { key: "app-volume", label: "应用音量" },
  { key: "mixer", label: "混音器" },
  { key: "display-brightness", label: "亮度" },
  { key: "display-sdr", label: "显示器" },
  { key: "hdr", label: "HDR" },
  { key: "media", label: "音乐" },
  { key: "power-mode", label: "电源" },
  { key: "keep-awake", label: "唤醒" },
  { key: "bluetooth", label: "蓝牙" },
  { key: "lock", label: "锁屏" },
  { key: "screen-off", label: "息屏" },
  { key: "scene", label: "场景" },
  { key: "action", label: "闪电" },
  { key: "preset", label: "预设" },
  { key: "launch", label: "启动" },
  { key: "clock", label: "时钟" },
  { key: "performance", label: "性能" },
  { key: "note", label: "文字" },
  { key: "settings", label: "设置" },
  { key: "gamepad", label: "游戏" },
  { key: "globe", label: "网页" },
  { key: "terminal", label: "终端" },
  { key: "folder", label: "文件夹" },
  { key: "moon", label: "夜间" },
  { key: "star", label: "星标" },
  { key: "flame", label: "专注" },
  { key: "bell", label: "提醒" },
] as const;
