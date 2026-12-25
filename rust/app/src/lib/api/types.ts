/**
 * Wire JSON types matching rust/crates/deckhand-core/src/model.rs
 * and contracts/local-ipc-v1.md. Field names are PascalCase.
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
  | "display-brightness"
  | "display-sdr"
  | "action"
  | "scene"
  | "bluetooth"
  | "clock"
  | "performance"
  | "note";

export type DeckAccent = "mint" | "blue" | "violet" | "amber";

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
}
