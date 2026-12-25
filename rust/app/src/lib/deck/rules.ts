/**
 * Client-side mirror of deck validation and layout helpers from
 * rust/crates/deckhand-core/src/deck.rs and src/DeckHand.Desktop/DeckView.cs.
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
  SavedAction,
  SavedScene,
  SceneStep,
} from "$lib/api/types";

export const DECK_KINDS: readonly DeckWidgetKind[] = [
  "output-volume",
  "input-volume",
  "audio-device",
  "audio-cycle",
  "display-brightness",
  "display-sdr",
  "action",
  "scene",
  "bluetooth",
  "clock",
  "performance",
  "note",
] as const;

export type TileArchetype = "fader" | "button" | "readout";

export interface KindMeta {
  label: string;
  defaultW: number;
  defaultH: number;
  accent: DeckAccent;
  archetype: TileArchetype;
}

export const KIND_META: Record<DeckWidgetKind, KindMeta> = {
  "output-volume": { label: "输出音量", defaultW: 2, defaultH: 1, accent: "blue", archetype: "fader" },
  "input-volume": { label: "麦克风", defaultW: 2, defaultH: 1, accent: "mint", archetype: "fader" },
  "audio-device": { label: "切换输出", defaultW: 1, defaultH: 1, accent: "blue", archetype: "button" },
  "audio-cycle": { label: "循环输出", defaultW: 1, defaultH: 1, accent: "blue", archetype: "button" },
  "display-brightness": { label: "硬件亮度", defaultW: 2, defaultH: 1, accent: "amber", archetype: "fader" },
  "display-sdr": { label: "SDR 亮度", defaultW: 2, defaultH: 1, accent: "amber", archetype: "fader" },
  action: { label: "快捷操作", defaultW: 1, defaultH: 1, accent: "blue", archetype: "button" },
  scene: { label: "场景", defaultW: 1, defaultH: 1, accent: "violet", archetype: "button" },
  bluetooth: { label: "蓝牙音频", defaultW: 1, defaultH: 1, accent: "mint", archetype: "button" },
  clock: { label: "时钟", defaultW: 1, defaultH: 1, accent: "blue", archetype: "readout" },
  performance: { label: "CPU / 内存", defaultW: 1, defaultH: 1, accent: "mint", archetype: "readout" },
  note: { label: "文字", defaultW: 1, defaultH: 1, accent: "amber", archetype: "readout" },
};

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

export const MAX_ROWS = 24;
export const MAX_WIDGET_HEIGHT = 6;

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
  if (page.Columns !== null && page.Columns >= 2 && page.Columns <= 6) {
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
  if (columns < 2 || columns > 6 || width < 1 || width > columns || height < 1 || height > MAX_WIDGET_HEIGHT) {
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
 * Mirrors deck::validate() in rust/crates/deckhand-core/src/deck.rs.
 * Returns null if valid, or a Chinese error string matching the host rules.
 */
export function validateDeck(profile: DeckProfile): string | null {
  if (
    profile.Version !== 1 ||
    profile.Columns < 2 ||
    profile.Columns > 6 ||
    profile.Pages.length < 1 ||
    profile.Pages.length > 15
  ) {
    return "主页配置版本或页面数量无效。";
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

    if (page.Columns !== null && (page.Columns < 2 || page.Columns > 6)) {
      return "页面列数无效。";
    }

    const cols = columnsOf(profile, page);
    for (let i = 0; i < page.Widgets.length; i++) {
      const w = page.Widgets[i];
      if (
        !isValidId(w.Id) ||
        ids.has(w.Id) ||
        !VALID_KINDS.has(w.Kind) ||
        !isNamed(w.Title, 60) ||
        (w.Text !== null && !fitsUtf16(w.Text, 500)) ||
        (w.Target !== null && !fitsUtf16(w.Target, 2048)) ||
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
  const idx = page.Widgets.findIndex((w) => w.Id === widget.Id);
  if (idx >= 0) {
    page.Widgets[idx] = { ...widget };
  } else {
    page.Widgets.push({ ...widget });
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

/** Ordered list of pages sorted by Position ascending. */
export function orderedPages(profile: DeckProfile): DeckPage[] {
  return [...profile.Pages].sort((a, b) => a.Position - b.Position);
}

/** Online outputs an audio-cycle tile rotates through, in system order. */
export function cycleSet(audio: AudioSnapshot, target: string | null): AudioItem[] {
  if (!target) return [...audio.Devices];
  const chosen = new Set(target.split("|").filter(Boolean));
  return audio.Devices.filter((d) => chosen.has(d.Id));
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
