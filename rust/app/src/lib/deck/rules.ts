/**
 * Client-side mirror of deck validation, naming, and layout helpers from
 * rust/crates/deckhand-core/src/deck.rs and docs/rust/02-quick-panel.md.
 */
import type {
  AudioItem,
  AudioSnapshot,
  DeckAccent,
  DeckPage,
  DeckProfile,
  DeckWidget,
  DeckWidgetKind,
  DeviceState,
  DisplayItem,
  PresetCommand,
  SavedAction,
  SavedScene,
  SceneStep,
} from "$lib/api/types";

export const MIN_COLUMNS = 2;
export const MAX_COLUMNS = 8;
export const MAX_ROWS = 24;
export const MAX_WIDGET_HEIGHT = 6;
export const MAX_ITEMS = 12;

export const DECK_KINDS: readonly DeckWidgetKind[] = [
  "output-volume",
  "input-volume",
  "output-picker",
  "input-picker",
  "audio-device",
  "audio-cycle",
  "app-volume",
  "mixer",
  "display-brightness",
  "display-sdr",
  "hdr",
  "media",
  "power-mode",
  "keep-awake",
  "bluetooth",
  "lock",
  "screen-off",
  "performance",
  "clock",
  "scene",
  "action",
  "preset",
  "launch",
  "note",
] as const;

export type PaletteGroupKey = "audio" | "display" | "system" | "media" | "quick";

export interface PaletteGroup {
  key: PaletteGroupKey;
  label: string;
}

export const PALETTE_GROUPS: readonly PaletteGroup[] = [
  { key: "audio", label: "音频" },
  { key: "display", label: "显示" },
  { key: "media", label: "媒体" },
  { key: "system", label: "系统" },
  { key: "quick", label: "快捷" },
] as const;

export type ControlRenderType =
  | "slider"
  | "toggle"
  | "button"
  | "picker"
  | "media"
  | "mixer"
  | "stat"
  | "note";

export type TileArchetype = "fader" | "button" | "readout";

export interface KindMeta {
  label: string;
  description: string;
  group: PaletteGroupKey;
  renderType: ControlRenderType;
  archetype: TileArchetype;
  defaultW: number;
  defaultH: number;
  accent: DeckAccent;
}

export const KIND_META: Record<DeckWidgetKind, KindMeta> = {
  "output-volume": {
    label: "主音量",
    description: "调节系统默认输出音量与静音",
    group: "audio",
    renderType: "slider",
    archetype: "fader",
    defaultW: 4,
    defaultH: 1,
    accent: "blue",
  },
  "input-volume": {
    label: "麦克风",
    description: "调节默认麦克风增益与静音",
    group: "audio",
    renderType: "slider",
    archetype: "fader",
    defaultW: 4,
    defaultH: 1,
    accent: "mint",
  },
  "output-picker": {
    label: "输出切换条",
    description: "一行分段按钮，快速切换音频输出",
    group: "audio",
    renderType: "picker",
    archetype: "button",
    defaultW: 4,
    defaultH: 1,
    accent: "blue",
  },
  "input-picker": {
    label: "麦克风切换条",
    description: "一行分段按钮，快速切换录音设备",
    group: "audio",
    renderType: "picker",
    archetype: "button",
    defaultW: 4,
    defaultH: 1,
    accent: "mint",
  },
  "audio-device": {
    label: "指定输出",
    description: "点按切换到某个固定输出设备",
    group: "audio",
    renderType: "toggle",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "blue",
  },
  "audio-cycle": {
    label: "循环输出",
    description: "单键在多个音频输出之间依次切换",
    group: "audio",
    renderType: "toggle",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "blue",
  },
  "app-volume": {
    label: "应用音量",
    description: "单独控制某个程序的音量与静音",
    group: "audio",
    renderType: "slider",
    archetype: "fader",
    defaultW: 4,
    defaultH: 1,
    accent: "violet",
  },
  mixer: {
    label: "应用混音器",
    description: "集中调节所有正在发声的应用音量",
    group: "audio",
    renderType: "mixer",
    archetype: "fader",
    defaultW: 4,
    defaultH: 3,
    accent: "violet",
  },
  "display-brightness": {
    label: "屏幕亮度",
    description: "通过 DDC/CI 调节显示器硬件亮度",
    group: "display",
    renderType: "slider",
    archetype: "fader",
    defaultW: 4,
    defaultH: 1,
    accent: "amber",
  },
  "display-sdr": {
    label: "SDR 亮度",
    description: "调节 HDR 模式下 SDR 内容的亮度",
    group: "display",
    renderType: "slider",
    archetype: "fader",
    defaultW: 4,
    defaultH: 1,
    accent: "amber",
  },
  hdr: {
    label: "HDR 开关",
    description: "一键开启或关闭指定显示器的 HDR",
    group: "display",
    renderType: "toggle",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "amber",
  },
  media: {
    label: "媒体控制",
    description: "显示正在播放的曲目并控制切歌与暂停",
    group: "media",
    renderType: "media",
    archetype: "readout",
    defaultW: 4,
    defaultH: 1,
    accent: "mint",
  },
  "power-mode": {
    label: "电源模式",
    description: "在节能、平衡、性能之间快速切换",
    group: "system",
    renderType: "picker",
    archetype: "button",
    defaultW: 4,
    defaultH: 1,
    accent: "amber",
  },
  "keep-awake": {
    label: "保持唤醒",
    description: "临时阻止系统与显示器进入休眠",
    group: "system",
    renderType: "toggle",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "mint",
  },
  bluetooth: {
    label: "蓝牙音频",
    description: "连接或断开已配对手机的蓝牙音频",
    group: "system",
    renderType: "toggle",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "blue",
  },
  lock: {
    label: "锁屏",
    description: "立即锁定当前 Windows 会话",
    group: "system",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "amber",
  },
  "screen-off": {
    label: "关闭屏幕",
    description: "立刻熄灭显示器，动鼠标即可唤醒",
    group: "system",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "amber",
  },
  performance: {
    label: "系统负载",
    description: "紧凑双进度条，实时显示 CPU 与内存",
    group: "system",
    renderType: "stat",
    archetype: "readout",
    defaultW: 2,
    defaultH: 1,
    accent: "mint",
  },
  clock: {
    label: "时钟",
    description: "紧凑时间与日期小块",
    group: "system",
    renderType: "stat",
    archetype: "readout",
    defaultW: 1,
    defaultH: 1,
    accent: "blue",
  },
  scene: {
    label: "场景",
    description: "一键应用保存的整套音频与亮度配置",
    group: "quick",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "violet",
  },
  action: {
    label: "快捷操作",
    description: "执行工作室中保存的程序或快捷键",
    group: "quick",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "blue",
  },
  preset: {
    label: "数值预设",
    description: "一键把音量或亮度设为固定百分比",
    group: "quick",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "violet",
  },
  launch: {
    label: "启动目标",
    description: "打开程序路径、网页或 Windows 设置页",
    group: "quick",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "blue",
  },
  note: {
    label: "文字备忘",
    description: "单行或多行简短文字标签",
    group: "quick",
    renderType: "note",
    archetype: "readout",
    defaultW: 2,
    defaultH: 1,
    accent: "amber",
  },
};

export interface PresetCommandOption {
  command: PresetCommand;
  label: string;
  shortLabel: string;
  targetType: "none" | "display" | "app";
}

export const PRESET_COMMANDS: readonly PresetCommandOption[] = [
  { command: "audio.volume.set", label: "主输出音量", shortLabel: "音量", targetType: "none" },
  { command: "audio.input.volume.set", label: "麦克风音量", shortLabel: "麦克风", targetType: "none" },
  { command: "display.brightness.set", label: "屏幕亮度", shortLabel: "亮度", targetType: "display" },
  { command: "display.sdrWhiteLevel.set", label: "SDR 亮度", shortLabel: "SDR", targetType: "display" },
  { command: "audio.app.volume.set", label: "应用音量", shortLabel: "应用音量", targetType: "app" },
] as const;

const VALID_PRESET_COMMANDS = new Set<string>(PRESET_COMMANDS.map((p) => p.command));

export interface AccentOption {
  key: DeckAccent;
  label: string;
  cssVar: string;
}

export const ACCENT_OPTIONS: readonly AccentOption[] = [
  { key: "blue", label: "钴蓝", cssVar: "var(--tile-blue)" },
  { key: "mint", label: "青松", cssVar: "var(--tile-mint)" },
  { key: "violet", label: "紫罗兰", cssVar: "var(--tile-violet)" },
  { key: "amber", label: "琥珀", cssVar: "var(--tile-amber)" },
] as const;

const VALID_ACCENTS = new Set<string>(["mint", "blue", "violet", "amber"]);
const VALID_KINDS = new Set<string>(DECK_KINDS);
const UUID_RE =
  /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const COMPACT_UUID_RE = /^[0-9a-f]{32}$/i;

export function getKindMeta(kind: string): KindMeta {
  if (kind in KIND_META) {
    return KIND_META[kind as DeckWidgetKind];
  }
  return KIND_META.note;
}

export function isDeckKind(kind: string): kind is DeckWidgetKind {
  return VALID_KINDS.has(kind);
}

export function getPresetCommandMeta(command: string | null | undefined): PresetCommandOption {
  return PRESET_COMMANDS.find((p) => p.command === command) ?? PRESET_COMMANDS[0];
}

/**
 * Default widget size for a given kind and page column count per spec §2:
 * sliders/pickers/media/mixer span min(columns, 4); toggles/buttons are 1×1.
 */
export function defaultSizeForKind(
  kind: string,
  columns: number
): { width: number; height: number } {
  const meta = getKindMeta(kind);
  const clampedCols = Math.max(MIN_COLUMNS, Math.min(MAX_COLUMNS, columns));
  const width = Math.max(1, Math.min(meta.defaultW, clampedCols, 4));
  const height = Math.max(1, Math.min(meta.defaultH, MAX_WIDGET_HEIGHT));
  return { width, height };
}

/**
 * Remove trailing parenthesised driver suffix from Windows device names.
 * E.g. "Razer BlackShark V2 Pro (Razer BlackShark V2 Pro)" -> "Razer BlackShark V2 Pro".
 */
export function shortName(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed) return "";
  const stripped = trimmed
    .replace(/\s*\([^()]*\)\s*$/, "")
    .replace(/\s*（[^（）]*）\s*$/, "")
    .trim();
  return stripped.length > 0 ? stripped : trimmed;
}

/**
 * Resolve display label for a widget:
 * - Empty Title -> autoName (already shortened)
 * - Title matching the raw Windows device name -> shortened version (cleans legacy decks)
 * - Custom Title -> user's Title verbatim
 */
export function resolveWidgetTitle(
  widget: DeckWidget,
  autoName: string,
  rawDeviceName?: string | null
): string {
  const trimmed = widget.Title.trim();
  if (!trimmed) return autoName;
  if (rawDeviceName && trimmed === rawDeviceName.trim()) {
    return shortName(rawDeviceName);
  }
  return trimmed;
}

/** Validate a launch target: absolute Windows path or http/https/ms-settings URL (<= 2048 chars). */
export function isValidLaunchTarget(raw: string | null | undefined): boolean {
  if (!raw) return false;
  const trimmed = raw.trim();
  if (trimmed.length === 0 || trimmed.length > 2048) return false;
  if (/^https?:\/\/[^\s]+$/i.test(trimmed)) {
    try {
      const url = new URL(trimmed);
      return (url.protocol === "http:" || url.protocol === "https:") && url.hostname.length > 0;
    } catch {
      return false;
    }
  }
  if (/^ms-settings:[a-z0-9._:/?&=-]*$/i.test(trimmed)) {
    return true;
  }
  // Windows drive-letter absolute path (C:\... or C:/...) or UNC path (\\server\share)
  if (/^[a-zA-Z]:[\\/][^<>:"|?*\r\n]+$/.test(trimmed)) {
    return true;
  }
  if (/^\\\\[^\\/\s]+\\[^\\/\s]+(?:\\[^<>:"|?*\r\n]*)?$/.test(trimmed)) {
    return true;
  }
  return false;
}

export function launchTargetShortName(target: string | null | undefined): string {
  if (!target) return "启动";
  const trimmed = target.trim();
  if (!trimmed) return "启动";
  if (/^ms-settings:/i.test(trimmed)) {
    const seg = trimmed.slice("ms-settings:".length).split(/[/?#]/)[0];
    return seg ? `设置 · ${seg}` : "系统设置";
  }
  if (/^https?:\/\//i.test(trimmed)) {
    try {
      return new URL(trimmed).hostname.replace(/^www\./, "");
    } catch {
      return "网页";
    }
  }
  const parts = trimmed.split(/[\\/]+/).filter(Boolean);
  const leaf = parts[parts.length - 1] ?? trimmed;
  return leaf.replace(/\.(exe|lnk|bat|cmd|msc)$/i, "") || leaf;
}

/** Generate an RFC 4122 v4 UUID compatible with deckhand-core's valid_id(). */
export function newUuid(): string {
  if (typeof crypto !== "undefined" && typeof crypto.randomUUID === "function") {
    return crypto.randomUUID();
  }
  const hex = () => Math.floor(Math.random() * 16).toString(16);
  let out = "";
  for (let i = 0; i < 36; i++) {
    if (i === 8 || i === 13 || i === 18 || i === 23) out += "-";
    else if (i === 14) out += "4";
    else if (i === 19) out += ((Math.floor(Math.random() * 4) + 8) & 0xf).toString(16);
    else out += hex();
  }
  return out;
}

/** Mirrors valid_id() in rust/crates/deckhand-core/src/lib.rs. */
export function isValidId(id: string): boolean {
  const trimmed = id.trim();
  if (
    (trimmed.startsWith("(") && trimmed.endsWith(")")) ||
    (trimmed.startsWith("{") && trimmed.endsWith("}"))
  ) {
    const inner = trimmed.slice(1, -1);
    return inner.length === 36 && UUID_RE.test(inner);
  }
  return (
    (trimmed.length === 36 && UUID_RE.test(trimmed)) ||
    (trimmed.length === 32 && COMPACT_UUID_RE.test(trimmed))
  );
}

function fitsUtf16(text: string, max: number): boolean {
  return text.length <= max;
}

function isNamed(text: string, max: number): boolean {
  return text.trim().length > 0 && fitsUtf16(text, max);
}

/** Legacy pages inherit the deck column width. */
export function columnsOf(profile: DeckProfile, page: DeckPage): number {
  if (page.Columns !== null && page.Columns >= MIN_COLUMNS && page.Columns <= MAX_COLUMNS) {
    return page.Columns;
  }
  return profile.Columns;
}

export function intersects(
  w: Pick<DeckWidget, "X" | "Y" | "Width" | "Height">,
  x: number,
  y: number,
  width: number,
  height: number
): boolean {
  return x < w.X + w.Width && x + width > w.X && y < w.Y + w.Height && y + height > w.Y;
}

/** Check whether a candidate rectangle fits in bounds and does not overlap other widgets. */
export function canPlaceWidget(
  page: DeckPage,
  columns: number,
  rect: { X: number; Y: number; Width: number; Height: number },
  ignoreWidgetId?: string
): boolean {
  if (
    !Number.isInteger(rect.X) ||
    !Number.isInteger(rect.Y) ||
    !Number.isInteger(rect.Width) ||
    !Number.isInteger(rect.Height)
  ) {
    return false;
  }
  if (rect.Width < 1 || rect.Width > columns) return false;
  if (rect.Height < 1 || rect.Height > MAX_WIDGET_HEIGHT) return false;
  if (rect.X < 0 || rect.X > columns - rect.Width) return false;
  if (rect.Y < 0 || rect.Y > MAX_ROWS - rect.Height) return false;

  return !page.Widgets.some(
    (other) =>
      other.Id !== ignoreWidgetId &&
      intersects(other, rect.X, rect.Y, rect.Width, rect.Height)
  );
}

/** First free rectangle in row-major order, or null when full. */
export function findSpace(
  page: DeckPage,
  columns: number,
  width: number,
  height: number
): { X: number; Y: number } | null {
  if (
    columns < MIN_COLUMNS ||
    columns > MAX_COLUMNS ||
    width < 1 ||
    width > columns ||
    height < 1 ||
    height > MAX_WIDGET_HEIGHT
  ) {
    return null;
  }
  for (let y = 0; y <= MAX_ROWS - height; y++) {
    for (let x = 0; x <= columns - width; x++) {
      if (!page.Widgets.some((w) => intersects(w, x, y, width, height))) {
        return { X: x, Y: y };
      }
    }
  }
  return null;
}

/**
 * Strip unset/default optional fields before saving so deck.json stays compact
 * and byte-compatible with existing decks when new fields are unused.
 */
export function cleanWidget(w: DeckWidget): DeckWidget {
  const out: DeckWidget = {
    Id: w.Id,
    Kind: w.Kind,
    Title: w.Title,
    X: w.X,
    Y: w.Y,
    Width: w.Width,
    Height: w.Height,
    Target: w.Target,
    Text: w.Text,
    Accent: w.Accent,
  };
  if (w.Icon && w.Icon.trim().length > 0) {
    out.Icon = w.Icon.trim();
  }
  if (w.ShowLabel === false) {
    out.ShowLabel = false;
  }
  if (w.ShowValue === false) {
    out.ShowValue = false;
  }
  if (Array.isArray(w.Items) && w.Items.length > 0) {
    out.Items = [...w.Items];
  }
  if (w.Command && w.Command.trim().length > 0) {
    out.Command = w.Command.trim();
  }
  if (w.Value !== undefined && w.Value !== null && Number.isFinite(w.Value)) {
    out.Value = Math.max(0, Math.min(100, Math.round(w.Value)));
  }
  return out;
}

/**
 * Mirrors deck::validate() in rust/crates/deckhand-core/src/deck.rs + spec §2.
 * Returns null if valid, or a Chinese error string matching the host rules.
 */
export function validateDeck(profile: DeckProfile): string | null {
  if (
    profile.Version !== 1 ||
    profile.Columns < MIN_COLUMNS ||
    profile.Columns > MAX_COLUMNS ||
    profile.Pages.length < 1 ||
    profile.Pages.length > 15
  ) {
    return "主页配置版本、列数或页面数量无效。";
  }

  const ids = new Set<string>();
  const positions = new Set<number>();

  for (const page of profile.Pages) {
    if (
      !isValidId(page.Id) ||
      ids.has(page.Id) ||
      !isNamed(page.Name, 40) ||
      !Number.isInteger(page.Position) ||
      page.Position < -99 ||
      page.Position > 99 ||
      positions.has(page.Position) ||
      page.Widgets.length > 40
    ) {
      return "页面名称、顺序或标识无效；位置编号不能重复。";
    }
    ids.add(page.Id);
    positions.add(page.Position);

    if (
      page.Columns !== null &&
      (!Number.isInteger(page.Columns) || page.Columns < MIN_COLUMNS || page.Columns > MAX_COLUMNS)
    ) {
      return `页面列数必须在 ${MIN_COLUMNS}–${MAX_COLUMNS} 之间。`;
    }

    const cols = columnsOf(profile, page);
    for (let i = 0; i < page.Widgets.length; i++) {
      const w = page.Widgets[i];
      if (
        !isValidId(w.Id) ||
        ids.has(w.Id) ||
        !VALID_KINDS.has(w.Kind) ||
        !fitsUtf16(w.Title, 60) ||
        (w.Text !== null && !fitsUtf16(w.Text, 500)) ||
        (w.Target !== null && !fitsUtf16(w.Target, 2048)) ||
        (w.Icon !== undefined && w.Icon !== null && !fitsUtf16(w.Icon, 60)) ||
        !VALID_ACCENTS.has(w.Accent) ||
        !Number.isInteger(w.Width) ||
        w.Width < 1 ||
        w.Width > cols ||
        !Number.isInteger(w.Height) ||
        w.Height < 1 ||
        w.Height > MAX_WIDGET_HEIGHT ||
        !Number.isInteger(w.X) ||
        w.X < 0 ||
        w.X > cols - w.Width ||
        !Number.isInteger(w.Y) ||
        w.Y < 0 ||
        w.Y > MAX_ROWS - w.Height
      ) {
        return "模块内容或尺寸无效。";
      }

      if (w.Items !== undefined && w.Items !== null) {
        if (
          !Array.isArray(w.Items) ||
          w.Items.length > MAX_ITEMS ||
          w.Items.some((item) => typeof item !== "string" || !fitsUtf16(item, 2048))
        ) {
          return `选项列表最多 ${MAX_ITEMS} 项，每项不超过 2048 字符。`;
        }
      }

      if (w.Command !== undefined && w.Command !== null && w.Command !== "") {
        if (!VALID_PRESET_COMMANDS.has(w.Command)) {
          return "预设命令不受支持。";
        }
      }

      if (w.Value !== undefined && w.Value !== null) {
        if (!Number.isFinite(w.Value) || w.Value < 0 || w.Value > 100) {
          return "预设数值必须在 0–100 之间。";
        }
      }

      ids.add(w.Id);

      for (let j = 0; j < i; j++) {
        if (intersects(page.Widgets[j], w.X, w.Y, w.Width, w.Height)) {
          return "模块位置重叠，请移动到空白位置。";
        }
      }
    }
  }

  if (!profile.Pages.some((p) => p.Id === profile.HomePageId)) {
    return "默认主页不存在。";
  }

  return null;
}

export function cloneProfile(profile: DeckProfile): DeckProfile {
  return JSON.parse(JSON.stringify(profile)) as DeckProfile;
}

/** Immutable append/replace of a widget by ID with full validation. */
export function updateWidget(
  profile: DeckProfile,
  pageId: string,
  widget: DeckWidget
): { profile: DeckProfile; error: null } | { profile: null; error: string } {
  const next = cloneProfile(profile);
  const page = next.Pages.find((p) => p.Id === pageId);
  if (!page) {
    return { profile: null, error: "页面不存在" };
  }
  const cleaned = cleanWidget(widget);
  const idx = page.Widgets.findIndex((w) => w.Id === cleaned.Id);
  if (idx >= 0) {
    page.Widgets[idx] = cleaned;
  } else {
    page.Widgets.push(cleaned);
  }
  const err = validateDeck(next);
  if (err) {
    return { profile: null, error: err };
  }
  return { profile: next, error: null };
}

/** Immutable removal of a widget by ID with full validation. */
export function removeWidget(
  profile: DeckProfile,
  pageId: string,
  widgetId: string
): { profile: DeckProfile; error: null } | { profile: null; error: string } {
  const next = cloneProfile(profile);
  const page = next.Pages.find((p) => p.Id === pageId);
  if (!page) {
    return { profile: null, error: "页面不存在" };
  }
  page.Widgets = page.Widgets.filter((w) => w.Id !== widgetId);
  const err = validateDeck(next);
  if (err) {
    return { profile: null, error: err };
  }
  return { profile: next, error: null };
}

/**
 * One-click compact repack of a page (draft operation, user still presses Save):
 * - Preserves order by (Y, X).
 * - Sliders, pickers, media -> full-width, height 1.
 * - Mixer -> full-width, keeps its height.
 * - Toggles, buttons, clock -> 1×1 packed into neat rows.
 * - Performance -> min(2, cols)×1; Note -> full-width, height 1.
 */
export function compactRepackPage(
  page: DeckPage,
  columns: number
): { page: DeckPage; error: null } | { page: null; error: string } {
  const cols = Math.max(MIN_COLUMNS, Math.min(MAX_COLUMNS, columns));
  const sorted = [...page.Widgets].sort((a, b) => a.Y - b.Y || a.X - b.X);
  const packed: DeckWidget[] = [];

  let curY = 0;
  let curX = 0;

  for (const w of sorted) {
    const meta = getKindMeta(w.Kind);
    let width = 1;
    let height = 1;

    if (
      meta.renderType === "slider" ||
      meta.renderType === "picker" ||
      meta.renderType === "media" ||
      meta.renderType === "note"
    ) {
      width = cols;
      height = 1;
    } else if (meta.renderType === "mixer") {
      width = cols;
      height = Math.max(1, Math.min(MAX_WIDGET_HEIGHT, w.Height));
    } else if (w.Kind === "performance") {
      width = Math.min(2, cols);
      height = 1;
    } else {
      // toggle, button, clock
      width = 1;
      height = 1;
    }

    if (curX > 0 && curX + width > cols) {
      curY += 1;
      curX = 0;
    }
    if (curY + height > MAX_ROWS) {
      return { page: null, error: "当前页模块过多，紧凑排列后超出 24 行上限。" };
    }

    packed.push(
      cleanWidget({
        ...w,
        X: curX,
        Y: curY,
        Width: width,
        Height: height,
      })
    );

    if (width >= cols) {
      curY += height;
      curX = 0;
    } else {
      curX += width;
      if (curX >= cols) {
        curY += 1;
        curX = 0;
      }
    }
  }

  return {
    page: {
      ...page,
      Widgets: packed,
    },
    error: null,
  };
}

/** Ordered list of pages sorted by Position ascending. */
export function orderedPages(profile: DeckProfile): DeckPage[] {
  return [...profile.Pages].sort((a, b) => a.Position - b.Position);
}

/** Online outputs an audio-cycle tile rotates through, respecting Items order if set. */
export function cycleSet(
  audio: AudioSnapshot,
  target: string | null,
  items?: string[] | null
): AudioItem[] {
  if (items && items.length > 0) {
    const byId = new Map(audio.Devices.map((d) => [d.Id, d]));
    const ordered: AudioItem[] = [];
    for (const id of items) {
      const dev = byId.get(id);
      if (dev && !ordered.some((o) => o.Id === dev.Id)) {
        ordered.push(dev);
      }
    }
    return ordered;
  }
  if (!target) return [...audio.Devices];
  const chosen = new Set(target.split("|").filter(Boolean));
  return audio.Devices.filter((d) => chosen.has(d.Id));
}

/** Devices shown in an output-picker or input-picker, preserving Items order when specified. */
export function pickerDevices(devices: AudioItem[], items?: string[] | null): AudioItem[] {
  if (!items || items.length === 0) return [...devices];
  const byId = new Map(devices.map((d) => [d.Id, d]));
  const ordered: AudioItem[] = [];
  for (const id of items) {
    const dev = byId.get(id);
    if (dev && !ordered.some((o) => o.Id === dev.Id)) {
      ordered.push(dev);
    }
  }
  return ordered;
}

export function nextInCycle(ring: AudioItem[], current: AudioItem | undefined): AudioItem {
  const idx = current ? ring.findIndex((d) => d.Id === current.Id) : -1;
  return ring[(idx + 1) % ring.length];
}

export function displayBrightnessPercent(display: DisplayItem): number {
  const span = Math.max(1, display.Maximum - display.Minimum);
  const pct = (100 * (display.Current - display.Minimum)) / span;
  return Math.max(0, Math.min(100, Math.round(pct)));
}

export function isDisplayHdrSupported(display: DisplayItem): boolean {
  if (typeof display.HdrSupported === "boolean") return display.HdrSupported;
  return Boolean(display.Color.HdrSupported);
}

/** Snapshot current audio & display state + optional actions into a SavedScene. */
export function buildSceneFromState(
  name: string,
  state: DeviceState,
  extraActions: SavedAction[] = []
): SavedScene {
  const steps: SceneStep[] = [];
  const defaultOut = state.Audio.Devices.find((d) => d.IsDefault);
  if (!state.Audio.Error && defaultOut) {
    steps.push({ Type: "audio.output.set", ResourceId: defaultOut.Id, Value: null });
    steps.push({
      Type: "audio.volume.set",
      ResourceId: null,
      Value: Math.round(state.Audio.Volume * 100),
    });
    steps.push({
      Type: "audio.mute.set",
      ResourceId: null,
      Value: state.Audio.Muted ? 1 : 0,
    });
  }
  if (state.Input && !state.Input.Error) {
    const defaultMic = state.Input.Devices.find((d) => d.IsDefault);
    if (defaultMic) {
      steps.push({ Type: "audio.input.set", ResourceId: defaultMic.Id, Value: null });
      steps.push({
        Type: "audio.input.volume.set",
        ResourceId: null,
        Value: Math.round(state.Input.Volume * 100),
      });
      steps.push({
        Type: "audio.input.mute.set",
        ResourceId: null,
        Value: state.Input.Muted ? 1 : 0,
      });
    }
  }
  for (const d of state.Displays) {
    if (d.BrightnessSupported) {
      steps.push({
        Type: "display.brightness.set",
        ResourceId: d.Id,
        Value: displayBrightnessPercent(d),
      });
    }
    if (d.Color.Mode === "HDR" && d.Color.SdrPercent !== null && d.Color.DevicePath) {
      steps.push({
        Type: "display.sdrWhiteLevel.set",
        ResourceId: d.Color.DevicePath,
        Value: Math.round(d.Color.SdrPercent),
      });
    }
  }
  for (const act of extraActions) {
    steps.push({ Type: "action.run", ResourceId: act.Id, Value: null });
  }
  return {
    Id: newUuid(),
    Name: name.trim() || "未命名场景",
    Steps: steps,
  };
}
