/**
 * Curated icon keys available in Icon.svelte for the Inspector icon picker.
 */
import type { MessageKey } from "$lib/i18n/index.svelte";

export interface IconOption {
  key: string;
  labelKey: MessageKey;
}

export const ICON_PICKER_OPTIONS: readonly IconOption[] = [
  { key: "output-volume", labelKey: "icons.output-volume" },
  { key: "audio-device", labelKey: "icons.audio-device" },
  { key: "input-volume", labelKey: "icons.input-volume" },
  { key: "output-picker", labelKey: "icons.output-picker" },
  { key: "audio-cycle", labelKey: "icons.audio-cycle" },
  { key: "app-volume", labelKey: "icons.app-volume" },
  { key: "mixer", labelKey: "icons.mixer" },
  { key: "display-brightness", labelKey: "icons.display-brightness" },
  { key: "display-sdr", labelKey: "icons.display-sdr" },
  { key: "hdr", labelKey: "icons.hdr" },
  { key: "media", labelKey: "icons.media" },
  { key: "power-mode", labelKey: "icons.power-mode" },
  { key: "keep-awake", labelKey: "icons.keep-awake" },
  { key: "bluetooth", labelKey: "icons.bluetooth" },
  { key: "lock", labelKey: "icons.lock" },
  { key: "screen-off", labelKey: "icons.screen-off" },
  { key: "scene", labelKey: "icons.scene" },
  { key: "action", labelKey: "icons.action" },
  { key: "preset", labelKey: "icons.preset" },
  { key: "launch", labelKey: "icons.launch" },
  { key: "clock", labelKey: "icons.clock" },
  { key: "performance", labelKey: "icons.performance" },
  { key: "note", labelKey: "icons.note" },
  { key: "settings", labelKey: "icons.settings" },
  { key: "gamepad", labelKey: "icons.gamepad" },
  { key: "globe", labelKey: "icons.globe" },
  { key: "terminal", labelKey: "icons.terminal" },
  { key: "folder", labelKey: "icons.folder" },
  { key: "moon", labelKey: "icons.moon" },
  { key: "star", labelKey: "icons.star" },
  { key: "flame", labelKey: "icons.flame" },
  { key: "bell", labelKey: "icons.bell" },
] as const;
