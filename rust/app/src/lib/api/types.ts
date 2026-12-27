/**
 * Wire JSON types matching rust/crates/deckhand-core/src/model.rs,
 * contracts/local-ipc-v1.md, and docs/rust/02-quick-panel.md (v1.2).
 * Field names are PascalCase.
 */

export interface AudioItem {
  Id: string;
  Name: string;
  IsDefault: boolean;
}

export interface AudioSnapshot {
  Devices: AudioItem[];
  /** Normalized 0.0–1.0 scalar volume. */
  Volume: number;
  Muted: boolean;
  Error: string | null;
}

export interface AppAudioItem {
  Id: string;
  Name: string;
  ProcessName: string;
  /** Percentage 0–100. */
  Volume: number;
  Muted: boolean;
}

export interface MediaState {
  Title: string;
  Artist: string;
  App: string;
  Playing: boolean;
  CanPrevious: boolean;
  CanNext: boolean;
}

export type PowerMode = "efficiency" | "balanced" | "performance";

export interface PowerState {
  Mode: PowerMode | string;
  OnBattery: boolean;
}

export interface BluetoothItem {
  Id: string;
  Name: string;
}

export interface ColorState {
  Mode: string;
  HdrSupported: boolean | null;
  SdrWhiteNits: number | null;
  Error: string | null;
  DevicePath: string | null;
  FriendlyName: string | null;
  SdrPercent: number | null;
}

export interface DisplayItem {
  Id: string;
  Name: string;
  Left: number;
  Top: number;
  Width: number;
  Height: number;
  BrightnessSupported: boolean;
  Minimum: number;
  Current: number;
  Maximum: number;
  Error: string | null;
  Color: ColorState;
  HdrSupported?: boolean;
}

export interface CommsSyncState {
  Output: boolean;
  Input: boolean;
  OutputDevice: string | null;
  InputDevice: string | null;
  ExternalService: boolean;
  Error: string | null;
}

export interface SavedAction {
  Id: string;
  Name: string;
  Target: string;
  Shortcut: string | null;
}

export interface SceneStep {
  Type: string;
  ResourceId: string | null;
  Value: number | null;
}

export interface SavedScene {
  Id: string;
  Name: string;
  Steps: SceneStep[];
}

export interface DeviceState {
  Audio: AudioSnapshot;
  Displays: DisplayItem[];
  Bluetooth: BluetoothItem[];
  BluetoothError: string | null;
  BluetoothStatus: string;
  Input: AudioSnapshot | null;
  ConnectedBluetoothId: string | null;
  Actions: SavedAction[];
  Scenes: SavedScene[];
  WorkflowError: string | null;
  CommsSync: CommsSyncState | null;
  Apps?: AppAudioItem[];
  Media?: MediaState | null;
  Power?: PowerState | null;
  KeepAwake?: boolean;
}

export interface StateEnvelope {
  Epoch: string;
  Sequence: number;
  ObservedAt: string;
  Devices: DeviceState;
}

export interface Command {
  Id: string;
  Type: string;
  ResourceId: string | null;
  Value: number | null;
  Version: number;
  Action?: SavedAction | null;
  Scene?: SavedScene | null;
}

export interface MetricsSnapshot {
  ObservedAt: string;
  CpuPercent: number | null;
  MemoryUsed: number;
  MemoryTotal: number;
  ReceiveBytesPerSecond: number | null;
  SendBytesPerSecond: number | null;
  Error: string | null;
}

export interface Reply {
  Id: string;
  Success: boolean;
  Code: string;
  Message: string;
  State: StateEnvelope | null;
  Value: number | null;
  Metrics: MetricsSnapshot | null;
}

export type DeckWidgetKind =
  | "output-volume"
  | "input-volume"
  | "audio-device"
  | "audio-cycle"
  | "output-picker"
  | "input-picker"
  | "app-volume"
  | "mixer"
  | "display-brightness"
  | "display-sdr"
  | "hdr"
  | "media"
  | "power-mode"
  | "keep-awake"
  | "bluetooth"
  | "lock"
  | "screen-off"
  | "action"
  | "scene"
  | "launch"
  | "preset"
  | "clock"
  | "performance"
  | "note";

export type DeckAccent = "auto" | "mint" | "blue" | "violet" | "amber";

export type ResolvedAccent = "blue" | "mint" | "amber" | "violet" | "neutral";

export type PresetCommand =
  | "audio.volume.set"
  | "audio.input.volume.set"
  | "display.brightness.set"
  | "display.sdrWhiteLevel.set"
  | "audio.app.volume.set";

export interface DeckWidget {
  Id: string;
  Kind: DeckWidgetKind | string;
  Title: string;
  X: number;
  Y: number;
  Width: number;
  Height: number;
  Target: string | null;
  Text: string | null;
  Accent: DeckAccent | string;
  Icon?: string | null;
  ShowLabel?: boolean | null;
  ShowValue?: boolean | null;
  Items?: string[] | null;
  Command?: PresetCommand | string | null;
  Value?: number | null;
}

export interface DeckPage {
  Id: string;
  Name: string;
  Position: number;
  Widgets: DeckWidget[];
  Columns: number | null;
}

export interface DeckProfile {
  Version: number;
  HomePageId: string;
  Columns: number;
  Pages: DeckPage[];
  FlyoutPageId?: string | null;
}

export type UiLanguageSetting = "zh-CN" | "en" | null;
export type UiLocale = "zh-CN" | "en";
export type UiThemeSetting = "dark" | "light" | null;

export interface UiSettings {
  Version: number;
  Language: UiLanguageSetting;
  Theme: UiThemeSetting;
}

export interface UiSettingsView extends UiSettings {
  EffectiveLanguage: UiLocale;
}

/** A GitHub release as cached in update-check.json. */
export interface UpdateRelease {
  Tag: string;
  Name: string;
  Url: string;
  Notes: string;
  Prerelease: boolean;
  PublishedAt: string | null;
  /** The setup program the app can download itself; null means link the page instead. */
  Installer: UpdateInstaller | null;
}

export interface UpdateInstaller {
  Name: string;
  Url: string;
  Size: number;
}

/** Download progress while the app fetches an installer. */
export interface UpdateProgress {
  Received: number;
  Total: number;
}

export interface UpdateView {
  Current: string;
  /** Automatic checks by the tray host. */
  Enabled: boolean;
  /** Beta programme: pre-releases are offered as well as stable builds. */
  Beta: boolean;
  /** Unix milliseconds of the last successful check. */
  CheckedAt: number | null;
  /** The newest release on the user's channel. */
  Latest: UpdateRelease | null;
  /** Latest is newer than Current. */
  Available: boolean;
}
