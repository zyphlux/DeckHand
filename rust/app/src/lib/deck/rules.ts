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
  ResolvedAccent,
  SavedAction,
  SavedScene,
  SceneStep,
} from "$lib/api/types";
import { t, type MessageKey } from "$lib/i18n/index.svelte";
import { systemTargetInfo } from "$lib/launcher/system-targets";
import { isSystemWidgetTitle, SYSTEM_PAGE_KEYS } from "$lib/i18n/system-names";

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
  labelKey: MessageKey;
}

export const PALETTE_GROUPS: readonly PaletteGroup[] = [
  { key: "audio", labelKey: "palette.groups.audio" },
  { key: "display", labelKey: "palette.groups.display" },
  { key: "media", labelKey: "palette.groups.media" },
  { key: "system", labelKey: "palette.groups.system" },
  { key: "quick", labelKey: "palette.groups.quick" },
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
  labelKey: MessageKey;
  descriptionKey: MessageKey;
  group: PaletteGroupKey;
  renderType: ControlRenderType;
  archetype: TileArchetype;
  defaultW: number;
  defaultH: number;
  accent: ResolvedAccent;
}

export const KIND_META: Record<DeckWidgetKind, KindMeta> = {
  "output-volume": {
    labelKey: "kinds.output-volume.label",
    descriptionKey: "kinds.output-volume.description",
    group: "audio",
    renderType: "slider",
    archetype: "fader",
    defaultW: 4,
    defaultH: 1,
    accent: "blue",
  },
  "input-volume": {
    labelKey: "kinds.input-volume.label",
    descriptionKey: "kinds.input-volume.description",
    group: "audio",
    renderType: "slider",
    archetype: "fader",
    defaultW: 4,
    defaultH: 1,
    accent: "mint",
  },
  "output-picker": {
    labelKey: "kinds.output-picker.label",
    descriptionKey: "kinds.output-picker.description",
    group: "audio",
    renderType: "picker",
    archetype: "button",
    defaultW: 4,
    defaultH: 1,
    accent: "blue",
  },
  "input-picker": {
    labelKey: "kinds.input-picker.label",
    descriptionKey: "kinds.input-picker.description",
    group: "audio",
    renderType: "picker",
    archetype: "button",
    defaultW: 4,
    defaultH: 1,
    accent: "mint",
  },
  "audio-device": {
    labelKey: "kinds.audio-device.label",
    descriptionKey: "kinds.audio-device.description",
    group: "audio",
    renderType: "toggle",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "blue",
  },
  "audio-cycle": {
    labelKey: "kinds.audio-cycle.label",
    descriptionKey: "kinds.audio-cycle.description",
    group: "audio",
    renderType: "toggle",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "blue",
  },
  "app-volume": {
    labelKey: "kinds.app-volume.label",
    descriptionKey: "kinds.app-volume.description",
    group: "audio",
    renderType: "slider",
    archetype: "fader",
    defaultW: 4,
    defaultH: 1,
    accent: "blue",
  },
  mixer: {
    labelKey: "kinds.mixer.label",
    descriptionKey: "kinds.mixer.description",
    group: "audio",
    renderType: "mixer",
    archetype: "fader",
    defaultW: 4,
    defaultH: 3,
    accent: "blue",
  },
  "display-brightness": {
    labelKey: "kinds.display-brightness.label",
    descriptionKey: "kinds.display-brightness.description",
    group: "display",
    renderType: "slider",
    archetype: "fader",
    defaultW: 4,
    defaultH: 1,
    accent: "amber",
  },
  "display-sdr": {
    labelKey: "kinds.display-sdr.label",
    descriptionKey: "kinds.display-sdr.description",
    group: "display",
    renderType: "slider",
    archetype: "fader",
    defaultW: 4,
    defaultH: 1,
    accent: "amber",
  },
  hdr: {
    labelKey: "kinds.hdr.label",
    descriptionKey: "kinds.hdr.description",
    group: "display",
    renderType: "toggle",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "amber",
  },
  media: {
    labelKey: "kinds.media.label",
    descriptionKey: "kinds.media.description",
    group: "media",
    renderType: "media",
    archetype: "readout",
    defaultW: 4,
    defaultH: 1,
    accent: "mint",
  },
  "power-mode": {
    labelKey: "kinds.power-mode.label",
    descriptionKey: "kinds.power-mode.description",
    group: "system",
    renderType: "picker",
    archetype: "button",
    defaultW: 4,
    defaultH: 1,
    accent: "amber",
  },
  "keep-awake": {
    labelKey: "kinds.keep-awake.label",
    descriptionKey: "kinds.keep-awake.description",
    group: "system",
    renderType: "toggle",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "violet",
  },
  bluetooth: {
    labelKey: "kinds.bluetooth.label",
    descriptionKey: "kinds.bluetooth.description",
    group: "system",
    renderType: "toggle",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "blue",
  },
  lock: {
    labelKey: "kinds.lock.label",
    descriptionKey: "kinds.lock.description",
    group: "system",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "violet",
  },
  "screen-off": {
    labelKey: "kinds.screen-off.label",
    descriptionKey: "kinds.screen-off.description",
    group: "system",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "violet",
  },
  performance: {
    labelKey: "kinds.performance.label",
    descriptionKey: "kinds.performance.description",
    group: "system",
    renderType: "stat",
    archetype: "readout",
    defaultW: 2,
    defaultH: 1,
    accent: "neutral",
  },
  clock: {
    labelKey: "kinds.clock.label",
    descriptionKey: "kinds.clock.description",
    group: "system",
    renderType: "stat",
    archetype: "readout",
    defaultW: 1,
    defaultH: 1,
    accent: "neutral",
  },
  scene: {
    labelKey: "kinds.scene.label",
    descriptionKey: "kinds.scene.description",
    group: "quick",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "violet",
  },
  action: {
    labelKey: "kinds.action.label",
    descriptionKey: "kinds.action.description",
    group: "quick",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "violet",
  },
  preset: {
    labelKey: "kinds.preset.label",
    descriptionKey: "kinds.preset.description",
    group: "quick",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "violet",
  },
  launch: {
    labelKey: "kinds.launch.label",
    descriptionKey: "kinds.launch.description",
    group: "quick",
    renderType: "button",
    archetype: "button",
    defaultW: 1,
    defaultH: 1,
    accent: "violet",
  },
  note: {
    labelKey: "kinds.note.label",
    descriptionKey: "kinds.note.description",
    group: "quick",
    renderType: "note",
    archetype: "readout",
    defaultW: 2,
    defaultH: 1,
    accent: "neutral",
  },
};

export interface PresetCommandOption {
  command: PresetCommand;
  labelKey: MessageKey;
  shortLabelKey: MessageKey;
  targetType: "none" | "display" | "app";
}

export const PRESET_COMMANDS: readonly PresetCommandOption[] = [
  {
    command: "audio.volume.set",
    labelKey: "presetCommands.outputVolume",
    shortLabelKey: "presetCommands.outputVolumeShort",
    targetType: "none",
  },
  {
    command: "audio.input.volume.set",
    labelKey: "presetCommands.inputVolume",
    shortLabelKey: "presetCommands.inputVolumeShort",
    targetType: "none",
  },
  {
    command: "display.brightness.set",
    labelKey: "presetCommands.displayBrightness",
    shortLabelKey: "presetCommands.displayBrightnessShort",
    targetType: "display",
  },
  {
    command: "display.sdrWhiteLevel.set",
    labelKey: "presetCommands.displaySdr",
    shortLabelKey: "presetCommands.displaySdrShort",
    targetType: "display",
  },
  {
    command: "audio.app.volume.set",
    labelKey: "presetCommands.appVolume",
    shortLabelKey: "presetCommands.appVolumeShort",
    targetType: "app",
  },
] as const;

const VALID_PRESET_COMMANDS = new Set<string>(PRESET_COMMANDS.map((p) => p.command));

export interface AccentOption {
  key: Exclude<DeckAccent, "auto">;
  labelKey: MessageKey;
  cssVar: string;
}

export const ACCENT_OPTIONS: readonly AccentOption[] = [
  { key: "mint", labelKey: "accents.mint", cssVar: "var(--tile-mint)" },
  { key: "blue", labelKey: "accents.blue", cssVar: "var(--tile-blue)" },
  { key: "violet", labelKey: "accents.violet", cssVar: "var(--tile-violet)" },
  { key: "amber", labelKey: "accents.amber", cssVar: "var(--tile-amber)" },
] as const;

const VALID_ACCENTS = new Set<string>(["auto", "mint", "blue", "violet", "amber"]);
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

/** Default semantic accent for a widget kind per spec §6. */
export function kindAccent(kind: string): ResolvedAccent {
  return getKindMeta(kind).accent;
}

/** CSS custom property for rendering a resolved accent dot/swatch. */
export function accentCssVar(resolved: ResolvedAccent): string {
  switch (resolved) {
    case "blue":
      return "var(--tile-blue)";
    case "mint":
      return "var(--tile-mint)";
    case "amber":
      return "var(--tile-amber)";
    case "violet":
      return "var(--tile-violet)";
    case "neutral":
      return "var(--text-muted)";
  }
}

/**
 * Legacy C# decks wrote "mint" on every widget. Detect when every widget in a
 * loaded profile is "mint" so the UI treats them as "auto".
 */
export function isLegacyAllMint(profile: DeckProfile | null | undefined): boolean {
  if (!profile) return false;
  let count = 0;
  for (const page of profile.Pages) {
    for (const w of page.Widgets) {
      count += 1;
      if (w.Accent !== "mint") return false;
    }
  }
  return count > 0;
}

/** Clone a profile and migrate legacy all-mint accents to "auto". */
export function normalizeLegacyAccents(profile: DeckProfile): DeckProfile {
  const copy = cloneProfile(profile);
  if (!isLegacyAllMint(copy)) return copy;
  for (const page of copy.Pages) {
    for (const w of page.Widgets) {
      w.Accent = "auto";
    }
  }
  return copy;
}

/**
 * Resolve the effective accent colour for a widget, implementing spec §6:
 * - "auto" uses the kind colour table.
 * - Legacy all-mint profiles are treated as "auto".
 * - An explicit colour chosen in the inspector always wins.
 */
export function accentOf(
  widget: Pick<DeckWidget, "Kind" | "Accent">,
  profile?: DeckProfile | null
): ResolvedAccent {
  const raw = widget.Accent;
  if (!raw || raw === "auto") {
    return kindAccent(widget.Kind);
  }
  if (raw === "mint" && isLegacyAllMint(profile)) {
    return kindAccent(widget.Kind);
  }
  if (raw === "blue" || raw === "mint" || raw === "amber" || raw === "violet") {
    return raw;
  }
  return kindAccent(widget.Kind);
}

export function getKindLabel(kind: string): string {
  return t(getKindMeta(kind).labelKey);
}

export function getKindDescription(kind: string): string {
  return t(getKindMeta(kind).descriptionKey);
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
 * - Empty or known system default title (zh/en) -> autoName (translated / shortened)
 * - Title matching the raw Windows device name -> shortened version (cleans legacy decks)
 * - Custom Title -> user's Title verbatim
 */
export function resolveWidgetTitle(
  widget: DeckWidget,
  autoName: string,
  rawDeviceName?: string | null
): string {
  const trimmed = widget.Title.trim();
  if (!trimmed || isSystemWidgetTitle(trimmed)) return autoName;
  if (rawDeviceName && trimmed === rawDeviceName.trim()) {
    return shortName(rawDeviceName);
  }
  return trimmed;
}

function isWindowsAbsolutePath(s: string): boolean {
  if (/^[a-zA-Z]:[\\/]/.test(s)) return true;
  const norm = s.replace(/\//g, "\\");
  return /^\\\\[^\\]+\\[^\\]+/.test(norm);
}

/**
 * Validate a launch target syntax without touching files.
 * Mirrors launch_target() in rust/crates/deckhand-core/src/command.rs.
 */
export function isValidLaunchTarget(raw: string | null | undefined): boolean {
  if (!raw) return false;
  if (!isNamed(raw, 2048) || raw.trim() !== raw) return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(raw) || raw.includes('"')) return false;

  const appId = appsFolderId(raw);
  if (appId !== null) {
    // Start-menu entries: AUMIDs, known-folder relative paths or absolute paths.
    return (
      appId.length > 0 &&
      appId.trim() === appId &&
      !/[*?<>|]/.test(appId) &&
      !appId.split(/[\\/]/).includes("..")
    );
  }

  if (isWindowsAbsolutePath(raw)) {
    const path = raw.replace(/\//g, "\\");
    return (
      !path.startsWith("\\\\?\\") &&
      !path.startsWith("\\\\.\\") &&
      !/[*?<>|]/.test(path) &&
      !path.slice(2).includes(":")
    );
  }

  const colonIdx = raw.indexOf(":");
  if (colonIdx <= 0) return false;
  if (raw.includes("\\") || /\s/.test(raw)) return false;

  const scheme = raw.slice(0, colonIdx).toLowerCase();
  const rest = raw.slice(colonIdx + 1);

  if (scheme === "http" || scheme === "https") {
    if (!rest.startsWith("//") || rest.slice(2).startsWith("/")) {
      return false;
    }
    try {
      const url = new URL(raw);
      return (url.protocol === "http:" || url.protocol === "https:") && url.hostname.length > 0;
    } catch {
      return false;
    }
  }

  if (scheme === "ms-settings") {
    if (rest.startsWith("/")) return false;
    try {
      new URL(raw);
      return true;
    } catch {
      return false;
    }
  }

  return false;
}

const APPS_FOLDER_PREFIX = "shell:appsfolder\\";

/** The app id of a `shell:AppsFolder\<id>` target, or null for other targets. */
export function appsFolderId(target: string): string | null {
  return target.slice(0, APPS_FOLDER_PREFIX.length).toLowerCase() === APPS_FOLDER_PREFIX
    ? target.slice(APPS_FOLDER_PREFIX.length)
    : null;
}

export function launchTargetShortName(target: string | null | undefined): string {
  if (!target) return t("controls.launch.default");
  const trimmed = target.trim();
  if (!trimmed) return t("controls.launch.default");
  const known = systemTargetInfo(trimmed);
  if (known) return known.name;
  if (/^ms-settings:/i.test(trimmed)) {
    const seg = trimmed.slice("ms-settings:".length).split(/[/?#]/)[0];
    return seg
      ? t("controls.launch.settingsPage", { name: seg })
      : t("controls.launch.settings");
  }
  if (/^https?:\/\//i.test(trimmed)) {
    try {
      return new URL(trimmed).hostname.replace(/^www\./, "");
    } catch {
      return t("controls.launch.web");
    }
  }
  const appId = appsFolderId(trimmed);
  if (appId !== null && !/[\\/]/.test(appId)) {
    // Packaged app ids look like Publisher.AppName_hash!App; keep the AppName part.
    const family = appId.split("!")[0].split("_")[0];
    return family.split(".").filter(Boolean).pop() || t("controls.launch.default");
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
 * Returns null if valid, or a localized error string matching the host rules.
 */
export function validateDeck(profile: DeckProfile): string | null {
  if (
    profile.Version !== 1 ||
    profile.Columns < MIN_COLUMNS ||
    profile.Columns > MAX_COLUMNS ||
    profile.Pages.length < 1 ||
    profile.Pages.length > 15
  ) {
    return t("validation.deckMeta");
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
      return t("validation.pageMeta");
    }
    ids.add(page.Id);
    positions.add(page.Position);

    if (
      page.Columns !== null &&
      (!Number.isInteger(page.Columns) || page.Columns < MIN_COLUMNS || page.Columns > MAX_COLUMNS)
    ) {
      return t("validation.pageCols", { min: MIN_COLUMNS, max: MAX_COLUMNS });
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
        return t("validation.widgetMeta");
      }

      if (w.Items !== undefined && w.Items !== null) {
        if (
          !Array.isArray(w.Items) ||
          w.Items.length > MAX_ITEMS ||
          w.Items.some((item) => typeof item !== "string" || !isNamed(item, 2048))
        ) {
          return t("validation.itemsLimit", { max: MAX_ITEMS });
        }
      }

      if (w.Kind === "preset") {
        if (typeof w.Command !== "string" || !VALID_PRESET_COMMANDS.has(w.Command)) {
          return t("validation.presetCommand");
        }
        if (
          typeof w.Value !== "number" ||
          !Number.isFinite(w.Value) ||
          w.Value < 0 ||
          w.Value > 100
        ) {
          return t("validation.presetValue");
        }
      } else {
        if (w.Command !== undefined && w.Command !== null && w.Command !== "") {
          if (!VALID_PRESET_COMMANDS.has(w.Command)) {
            return t("validation.presetCommand");
          }
        }

        if (w.Value !== undefined && w.Value !== null) {
          if (!Number.isFinite(w.Value) || w.Value < 0 || w.Value > 100) {
            return t("validation.presetValue");
          }
        }
      }

      if (w.Kind === "launch" && !isValidLaunchTarget(w.Target)) {
        return t("validation.launchTarget");
      }

      ids.add(w.Id);

      for (let j = 0; j < i; j++) {
        if (intersects(page.Widgets[j], w.X, w.Y, w.Width, w.Height)) {
          return t("validation.overlap");
        }
      }
    }
  }

  if (!profile.Pages.some((p) => p.Id === profile.HomePageId)) {
    return t("validation.missingHome");
  }

  if (
    profile.FlyoutPageId !== undefined &&
    profile.FlyoutPageId !== null &&
    profile.FlyoutPageId !== ""
  ) {
    if (!profile.Pages.some((p) => p.Id === profile.FlyoutPageId)) {
      return t("validation.missingFlyout");
    }
  }

  return null;
}

export function cloneProfile(profile: DeckProfile): DeckProfile {
  return JSON.parse(JSON.stringify(profile)) as DeckProfile;
}

/** Omit null/empty FlyoutPageId and strip default optional widget fields before saving. */
export function cleanProfile(profile: DeckProfile): DeckProfile {
  const copy = cloneProfile(profile);
  copy.Pages = copy.Pages.map((p) => ({
    ...p,
    Widgets: p.Widgets.map((w) => cleanWidget(w)),
  }));
  if (!copy.FlyoutPageId) {
    delete copy.FlyoutPageId;
  }
  return copy;
}

const DEFAULT_FLYOUT_KINDS: readonly DeckWidgetKind[] = [
  "output-volume",
  "output-picker",
  "input-volume",
  "media",
];

/**
 * Built-in read-only flyout page shown when DeckProfile.FlyoutPageId is null
 * (legacy decks). Uses deterministic IDs so slider state stays stable.
 */
export const BUILTIN_FLYOUT_PAGE: DeckPage = {
  Id: "00000000-0000-4000-8000-00000000f100",
  Name: SYSTEM_PAGE_KEYS.tray,
  Position: 99,
  Columns: 4,
  Widgets: DEFAULT_FLYOUT_KINDS.map((kind, i) => ({
    Id: `00000000-0000-4000-8000-00000000f10${i + 1}`,
    Kind: kind,
    Title: "",
    X: 0,
    Y: i,
    Width: 4,
    Height: 1,
    Target: null,
    Text: null,
    Accent: "auto",
  })),
};

/** Create a new editable tray page pre-filled with the 4 default flyout controls. */
export function createFlyoutDraftPage(profile: DeckProfile): DeckPage {
  const usedPositions = new Set(profile.Pages.map((p) => p.Position));
  let position =
    profile.Pages.length > 0 ? Math.max(...profile.Pages.map((p) => p.Position)) + 1 : 0;
  if (position > 99 || usedPositions.has(position)) {
    position = 0;
    while (usedPositions.has(position) && position < 99) {
      position += 1;
    }
  }
  return {
    Id: newUuid(),
    Name: SYSTEM_PAGE_KEYS.tray,
    Position: position,
    Columns: 4,
    Widgets: DEFAULT_FLYOUT_KINDS.map((kind, i) => ({
      Id: newUuid(),
      Kind: kind,
      Title: "",
      X: 0,
      Y: i,
      Width: 4,
      Height: 1,
      Target: null,
      Text: null,
      Accent: "auto",
    })),
  };
}

export interface StackedPlacement {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * Stacked single-column layout (4 virtual sub-columns) used by the tray flyout
 * and as a general fallback whenever a grid column would be under 84 px.
 * Ordered by (Y, X): sliders, pickers, media, mixer, note and performance take
 * full-width rows; 1×1 toggles, buttons and clock pack 4 per row.
 */
export function computeStackedLayout(
  widgets: readonly DeckWidget[]
): { ordered: DeckWidget[]; placements: Map<string, StackedPlacement> } {
  const STACK_COLS = 4;
  const ordered = [...widgets].sort((a, b) => a.Y - b.Y || a.X - b.X);
  const placements = new Map<string, StackedPlacement>();

  let curY = 0;
  let curX = 0;

  for (const w of ordered) {
    const meta = getKindMeta(w.Kind);
    let width: number;
    let height: number;

    if (
      meta.renderType === "slider" ||
      meta.renderType === "picker" ||
      meta.renderType === "media" ||
      w.Kind === "performance"
    ) {
      width = STACK_COLS;
      height = 1;
    } else if (meta.renderType === "mixer" || meta.renderType === "note") {
      width = STACK_COLS;
      height = Math.max(1, Math.min(MAX_WIDGET_HEIGHT, w.Height));
    } else {
      // toggle, button, clock: pack 4 per row
      width = 1;
      height = 1;
    }

    if (curX > 0 && curX + width > STACK_COLS) {
      curY += 1;
      curX = 0;
    }

    placements.set(w.Id, { x: curX, y: curY, width, height });

    if (width >= STACK_COLS) {
      curY += height;
      curX = 0;
    } else {
      curX += width;
      if (curX >= STACK_COLS) {
        curY += 1;
        curX = 0;
      }
    }
  }

  return { ordered, placements };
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
    return { profile: null, error: t("validation.missingPage") };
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
    return { profile: null, error: t("validation.missingPage") };
  }
  page.Widgets = page.Widgets.filter((w) => w.Id !== widgetId);
  const err = validateDeck(next);
  if (err) {
    return { profile: null, error: err };
  }
  return { profile: next, error: null };
}

/** Move a widget from one page to the first free slot on another page. */
export function moveWidgetToPage(
  profile: DeckProfile,
  fromPageId: string,
  toPageId: string,
  widgetId: string
): { profile: DeckProfile; error: null } | { profile: null; error: string } {
  if (fromPageId === toPageId) {
    return { profile: cloneProfile(profile), error: null };
  }
  const next = cloneProfile(profile);
  const source = next.Pages.find((p) => p.Id === fromPageId);
  const target = next.Pages.find((p) => p.Id === toPageId);
  if (!source || !target) {
    return { profile: null, error: t("validation.missingPage") };
  }
  const widgetIdx = source.Widgets.findIndex((w) => w.Id === widgetId);
  if (widgetIdx < 0) {
    return { profile: null, error: t("deck.invalidPosition") };
  }
  const original = source.Widgets[widgetIdx];
  const targetCols = columnsOf(next, target);
  const fitWidth = Math.max(1, Math.min(original.Width, targetCols));
  const fitHeight = Math.max(1, Math.min(original.Height, MAX_WIDGET_HEIGHT));
  const spot = findSpace(target, targetCols, fitWidth, fitHeight);
  if (!spot) {
    return { profile: null, error: t("deck.noSpace") };
  }
  source.Widgets.splice(widgetIdx, 1);
  target.Widgets.push(
    cleanWidget({
      ...original,
      X: spot.X,
      Y: spot.Y,
      Width: fitWidth,
      Height: fitHeight,
    })
  );
  const err = validateDeck(next);
  if (err) {
    return { profile: null, error: err };
  }
  return { profile: next, error: null };
}

/**
 * One-click compact repack of a page:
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
      return { page: null, error: t("validation.compactOverflow") };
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

/**
 * Change a page's column count, reflowing any widgets that overflow the narrower
 * grid instead of rejecting the change. Falls back to compactRepackPage if needed.
 */
export function resizePageColumns(
  page: DeckPage,
  nextColumns: number
): { page: DeckPage; error: null } | { page: null; error: string } {
  if (!Number.isInteger(nextColumns) || nextColumns < MIN_COLUMNS || nextColumns > MAX_COLUMNS) {
    return {
      page: null,
      error: t("validation.pageCols", { min: MIN_COLUMNS, max: MAX_COLUMNS }),
    };
  }

  const fitsAll = page.Widgets.every(
    (w) => w.Width <= nextColumns && w.X + w.Width <= nextColumns
  );
  if (fitsAll) {
    return {
      page: {
        ...page,
        Columns: nextColumns,
        Widgets: page.Widgets.map((w) => cleanWidget(w)),
      },
      error: null,
    };
  }

  const kept: DeckWidget[] = [];
  const overflowing: DeckWidget[] = [];
  for (const w of page.Widgets) {
    if (w.Width <= nextColumns && w.X + w.Width <= nextColumns) {
      kept.push(cleanWidget(w));
    } else {
      overflowing.push(w);
    }
  }
  overflowing.sort((a, b) => a.Y - b.Y || a.X - b.X);

  const working: DeckPage = {
    ...page,
    Columns: nextColumns,
    Widgets: [...kept],
  };

  let placedAll = true;
  for (const w of overflowing) {
    const width = Math.max(1, Math.min(w.Width, nextColumns));
    const height = Math.max(1, Math.min(w.Height, MAX_WIDGET_HEIGHT));
    const shiftedX = Math.max(0, nextColumns - width);
    if (
      canPlaceWidget(working, nextColumns, {
        X: shiftedX,
        Y: w.Y,
        Width: width,
        Height: height,
      })
    ) {
      working.Widgets.push(cleanWidget({ ...w, X: shiftedX, Width: width, Height: height }));
    } else {
      const spot = findSpace(working, nextColumns, width, height);
      if (!spot) {
        placedAll = false;
        break;
      }
      working.Widgets.push(
        cleanWidget({ ...w, X: spot.X, Y: spot.Y, Width: width, Height: height })
      );
    }
  }

  if (placedAll) {
    return { page: working, error: null };
  }

  const repacked = compactRepackPage(page, nextColumns);
  if (repacked.error || !repacked.page) {
    return repacked;
  }
  return {
    page: {
      ...repacked.page,
      Columns: nextColumns,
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
    Name: name.trim() || t("studio.scenes.untitled"),
    Steps: steps,
  };
}
