/**
 * Transport abstraction for DeckHand host IPC and deck profile persistence.
 * Uses MockClient when running outside Tauri or with ?mock; uses TauriClient inside Tauri.
 */
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import type {
  Command,
  DeckProfile,
  DeviceState,
  MediaState,
  MetricsSnapshot,
  Reply,
  SavedAction,
  SavedScene,
  StateEnvelope,
  UiLanguageSetting,
  UiLocale,
  UiSettings,
  UiSettingsView,
  UiThemeSetting,
  UpdateProgress,
  UpdateView,
} from "$lib/api/types";
import {
  cleanProfile,
  cloneProfile,
  isValidLaunchTarget,
  newUuid,
  validateDeck,
} from "$lib/deck/rules";
import { MOCK_HOST_ZH, SYSTEM_PAGE_KEYS } from "$lib/i18n/system-names";

export interface SendExtra {
  action?: SavedAction;
  scene?: SavedScene;
}

export interface NavigatePayload {
  View: string;
}

export interface DeckHandClient {
  state(): Promise<StateEnvelope>;
  send(
    type: string,
    resourceId?: string | null,
    value?: number | null,
    extra?: SendExtra
  ): Promise<Reply>;
  metrics(): Promise<MetricsSnapshot>;
  loadDeck(): Promise<DeckProfile>;
  saveDeck(profile: DeckProfile): Promise<void>;
  onState(cb: (state: StateEnvelope) => void): Promise<() => void>;
  onNavigate(cb: (view: string) => void): Promise<() => void>;
  loadUiSettings(): Promise<UiSettingsView>;
  saveUiSettings(settings: UiSettings): Promise<void>;
  onUiSettings(cb: (settings: UiSettingsView) => void): Promise<() => void>;
  /** Cached release check; never touches the network. */
  updateStatus(): Promise<UpdateView>;
  /** Asks GitHub now. */
  updateCheck(): Promise<UpdateView>;
  updateSetEnabled(enabled: boolean): Promise<UpdateView>;
  updateSetBeta(beta: boolean): Promise<UpdateView>;
  /** Downloads and starts the installer; the app then closes and reopens updated. */
  updateInstall(): Promise<void>;
  onUpdateProgress(cb: (progress: UpdateProgress) => void): Promise<() => void>;
  /** Opens the latest release page in the browser. */
  updateOpen(): Promise<void>;
}

const UI_SETTINGS_STORAGE_KEY = "deckhand.ui-settings";
const LEGACY_THEME_STORAGE_KEY = "deckhand.theme";

function resolveEffectiveLanguage(language: UiLanguageSetting): UiLocale {
  if (language === "zh-CN") return "zh-CN";
  if (language === "en") return "en";
  if (typeof navigator !== "undefined" && typeof navigator.language === "string") {
    if (navigator.language.toLowerCase().startsWith("zh")) {
      return "zh-CN";
    }
  }
  return "en";
}

function isValidLanguageSetting(value: unknown): value is UiLanguageSetting {
  return value === null || value === "zh-CN" || value === "en";
}

function isValidThemeSetting(value: unknown): value is UiThemeSetting {
  return value === null || value === "dark" || value === "light";
}

function readStoredUiSettings(): UiSettings {
  const defaults: UiSettings = { Version: 1, Language: null, Theme: null };
  if (typeof window === "undefined") return defaults;
  try {
    const raw = window.localStorage.getItem(UI_SETTINGS_STORAGE_KEY);
    if (raw) {
      const parsed: unknown = JSON.parse(raw);
      if (parsed && typeof parsed === "object") {
        const rec = parsed as Record<string, unknown>;
        const language = rec.Language === undefined ? null : rec.Language;
        const theme = rec.Theme === undefined ? null : rec.Theme;
        if (
          rec.Version === 1 &&
          isValidLanguageSetting(language) &&
          isValidThemeSetting(theme)
        ) {
          return { Version: 1, Language: language, Theme: theme };
        }
      }
      return defaults;
    }
    const legacyTheme = window.localStorage.getItem(LEGACY_THEME_STORAGE_KEY);
    if (legacyTheme === "dark" || legacyTheme === "light") {
      return { Version: 1, Language: null, Theme: legacyTheme };
    }
  } catch {
    // Broken or inaccessible storage falls back to defaults.
  }
  return defaults;
}

function deepClone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

const MOCK_PLAYLIST: readonly Omit<MediaState, "Playing">[] = [
  {
    Title: "Nightcall",
    Artist: "Kavinsky",
    App: "Apple Music",
    CanPrevious: true,
    CanNext: true,
  },
  {
    Title: "Resonance",
    Artist: "HOME",
    App: "Apple Music",
    CanPrevious: true,
    CanNext: true,
  },
  {
    Title: "Midnight City",
    Artist: "M83",
    App: "Apple Music",
    CanPrevious: true,
    CanNext: true,
  },
];

function makeInitialDevices(): DeviceState {
  return {
    Audio: {
      Devices: [
        { Id: "out-dac", Name: "Speakers (Realtek USB Audio)", IsDefault: true },
        { Id: "out-razer", Name: "Razer BlackShark V2 Pro (Razer BlackShark V2 Pro)", IsDefault: false },
        { Id: "out-mon", Name: "Odyssey G81SF (NVIDIA High Definition Audio)", IsDefault: false },
      ],
      Volume: 0.42,
      Muted: false,
      Error: null,
    },
    Input: {
      Devices: [
        { Id: "in-quadcast", Name: "Microphone (HyperX QuadCast S)", IsDefault: true },
        { Id: "in-razer", Name: "Razer BlackShark V2 Pro (Mic)", IsDefault: false },
      ],
      Volume: 0.72,
      Muted: false,
      Error: null,
    },
    Displays: [
      {
        Id: "disp-main",
        Name: "Odyssey G81SF",
        Left: 0,
        Top: 0,
        Width: 3840,
        Height: 2160,
        BrightnessSupported: true,
        Minimum: 0,
        Current: 58,
        Maximum: 100,
        Error: null,
        HdrSupported: true,
        Color: {
          Mode: "HDR",
          HdrSupported: true,
          SdrWhiteNits: 260,
          Error: null,
          DevicePath: "disp-main",
          FriendlyName: "Odyssey G81SF",
          SdrPercent: 45,
        },
      },
      {
        Id: "disp-side",
        Name: "LG 27GN950",
        Left: 3840,
        Top: 0,
        Width: 2560,
        Height: 1440,
        BrightnessSupported: true,
        Minimum: 0,
        Current: 44,
        Maximum: 100,
        Error: null,
        HdrSupported: false,
        Color: {
          Mode: "SDR",
          HdrSupported: false,
          SdrWhiteNits: null,
          Error: null,
          DevicePath: "disp-side",
          FriendlyName: "LG 27GN950",
          SdrPercent: null,
        },
      },
    ],
    Bluetooth: [
      { Id: "bt-iphone", Name: "iPhone 16 Pro" },
      { Id: "bt-ipad", Name: "iPad Pro" },
    ],
    BluetoothError: null,
    BluetoothStatus: MOCK_HOST_ZH.btReady,
    ConnectedBluetoothId: "bt-iphone",
    Actions: [
      {
        Id: "a1111111-1111-4111-8111-111111111101",
        Name: "区域截屏",
        Target: "C:\\Windows\\System32\\SnippingTool.exe",
        Shortcut: "Ctrl+Shift+S",
      },
      {
        Id: "a1111111-1111-4111-8111-111111111102",
        Name: "录屏开关",
        Target: "C:\\Program Files\\obs-studio\\bin\\64bit\\obs64.exe",
        Shortcut: "Ctrl+Alt+R",
      },
    ],
    Scenes: [
      {
        Id: "b2222222-2222-4222-8222-222222222201",
        Name: "夜间护眼",
        Steps: [
          { Type: "audio.output.set", ResourceId: "out-razer", Value: null },
          { Type: "audio.volume.set", ResourceId: null, Value: 32 },
          { Type: "display.brightness.set", ResourceId: "disp-main", Value: 36 },
          { Type: "display.brightness.set", ResourceId: "disp-side", Value: 28 },
        ],
      },
      {
        Id: "b2222222-2222-4222-8222-222222222202",
        Name: "专注会议",
        Steps: [
          { Type: "audio.output.set", ResourceId: "out-dac", Value: null },
          { Type: "audio.input.mute.set", ResourceId: null, Value: 0 },
          { Type: "display.brightness.set", ResourceId: "disp-main", Value: 72 },
        ],
      },
    ],
    WorkflowError: null,
    CommsSync: {
      Output: true,
      Input: true,
      OutputDevice: "Speakers (Realtek USB Audio)",
      InputDevice: "Microphone (HyperX QuadCast S)",
      ExternalService: false,
      Error: null,
    },
    Apps: [
      {
        Id: "Discord.exe",
        Name: "Discord",
        ProcessName: "Discord.exe",
        Volume: 82,
        Muted: false,
      },
      {
        Id: "AppleMusic.exe",
        Name: "Apple Music",
        ProcessName: "AppleMusic.exe",
        Volume: 64,
        Muted: false,
      },
      {
        Id: "chrome.exe",
        Name: "Chrome",
        ProcessName: "chrome.exe",
        Volume: 48,
        Muted: false,
      },
      {
        Id: "Cyberpunk2077.exe",
        Name: "Cyberpunk 2077",
        ProcessName: "Cyberpunk2077.exe",
        Volume: 90,
        Muted: false,
      },
    ],
    Media: {
      ...MOCK_PLAYLIST[0],
      Playing: true,
    },
    Power: {
      Mode: "balanced",
      OnBattery: false,
    },
    KeepAwake: false,
  };
}

function makeInitialDeck(): DeckProfile {
  const homeId = "48a4a452-ea2b-426c-98ce-ffdae9373610";
  const mixerId = "59b5b563-fb3c-437d-89df-00ebf0484721";
  const quickId = "6ac6c674-0c4d-448e-9ae0-11fc01595832";
  const trayId = "7bd7d785-1d5e-459f-ab01-220d126a6943";

  return {
    Version: 1,
    HomePageId: homeId,
    FlyoutPageId: trayId,
    Columns: 4,
    Pages: [
      {
        Id: homeId,
        Name: SYSTEM_PAGE_KEYS.home,
        Position: 0,
        Columns: 4,
        Widgets: [
          {
            Id: "10000000-0000-4000-8000-000000000001",
            Kind: "output-volume",
            Title: "",
            X: 0,
            Y: 0,
            Width: 4,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "10000000-0000-4000-8000-000000000002",
            Kind: "display-brightness",
            Title: "",
            X: 0,
            Y: 1,
            Width: 4,
            Height: 1,
            Target: "disp-main",
            Text: null,
            Accent: "auto",
          },
          {
            Id: "10000000-0000-4000-8000-000000000003",
            Kind: "output-picker",
            Title: "",
            X: 0,
            Y: 2,
            Width: 4,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "10000000-0000-4000-8000-000000000004",
            Kind: "media",
            Title: "",
            X: 0,
            Y: 3,
            Width: 4,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "10000000-0000-4000-8000-000000000005",
            Kind: "hdr",
            Title: "",
            X: 0,
            Y: 4,
            Width: 1,
            Height: 1,
            Target: "disp-main",
            Text: null,
            Accent: "auto",
          },
          {
            Id: "10000000-0000-4000-8000-000000000006",
            Kind: "keep-awake",
            Title: "",
            X: 1,
            Y: 4,
            Width: 1,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "10000000-0000-4000-8000-000000000007",
            Kind: "bluetooth",
            Title: "",
            X: 2,
            Y: 4,
            Width: 1,
            Height: 1,
            Target: "bt-iphone",
            Text: null,
            Accent: "auto",
          },
          {
            Id: "10000000-0000-4000-8000-000000000008",
            Kind: "scene",
            Title: "",
            X: 3,
            Y: 4,
            Width: 1,
            Height: 1,
            Target: "b2222222-2222-4222-8222-222222222201",
            Text: null,
            Accent: "auto",
          },
          {
            Id: "10000000-0000-4000-8000-000000000009",
            Kind: "power-mode",
            Title: "",
            X: 0,
            Y: 5,
            Width: 4,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
        ],
      },
      {
        Id: mixerId,
        Name: SYSTEM_PAGE_KEYS.mixer,
        Position: 1,
        Columns: 4,
        Widgets: [
          {
            Id: "20000000-0000-4000-8000-000000000001",
            Kind: "mixer",
            Title: "",
            X: 0,
            Y: 0,
            Width: 4,
            Height: 3,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "20000000-0000-4000-8000-000000000002",
            Kind: "input-volume",
            Title: "",
            X: 0,
            Y: 3,
            Width: 4,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "20000000-0000-4000-8000-000000000003",
            Kind: "input-picker",
            Title: "",
            X: 0,
            Y: 4,
            Width: 4,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
        ],
      },
      {
        Id: quickId,
        Name: SYSTEM_PAGE_KEYS.quick,
        Position: 2,
        Columns: 4,
        Widgets: [
          {
            Id: "30000000-0000-4000-8000-000000000001",
            Kind: "display-sdr",
            Title: "",
            X: 0,
            Y: 0,
            Width: 4,
            Height: 1,
            Target: "disp-main",
            Text: null,
            Accent: "auto",
          },
          {
            Id: "30000000-0000-4000-8000-000000000002",
            Kind: "preset",
            Title: "",
            X: 0,
            Y: 1,
            Width: 1,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
            Command: "audio.volume.set",
            Value: 30,
          },
          {
            Id: "30000000-0000-4000-8000-000000000003",
            Kind: "lock",
            Title: "",
            X: 1,
            Y: 1,
            Width: 1,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "30000000-0000-4000-8000-000000000004",
            Kind: "screen-off",
            Title: "",
            X: 2,
            Y: 1,
            Width: 1,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "30000000-0000-4000-8000-000000000005",
            Kind: "launch",
            Title: "",
            X: 3,
            Y: 1,
            Width: 1,
            Height: 1,
            Target: "ms-settings:sound",
            Text: null,
            // Explicit colour override (launch defaults to violet) for demonstration.
            Accent: "blue",
            Icon: "settings",
          },
          {
            Id: "30000000-0000-4000-8000-000000000006",
            Kind: "action",
            Title: "",
            X: 0,
            Y: 2,
            Width: 1,
            Height: 1,
            Target: "a1111111-1111-4111-8111-111111111101",
            Text: null,
            Accent: "auto",
          },
          {
            Id: "30000000-0000-4000-8000-000000000007",
            Kind: "audio-cycle",
            Title: "",
            X: 1,
            Y: 2,
            Width: 1,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "30000000-0000-4000-8000-000000000008",
            Kind: "performance",
            Title: "",
            X: 2,
            Y: 2,
            Width: 2,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
        ],
      },
      {
        Id: trayId,
        Name: SYSTEM_PAGE_KEYS.tray,
        Position: 3,
        Columns: 4,
        Widgets: [
          {
            Id: "40000000-0000-4000-8000-000000000001",
            Kind: "output-volume",
            Title: "",
            X: 0,
            Y: 0,
            Width: 4,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "40000000-0000-4000-8000-000000000002",
            Kind: "output-picker",
            Title: "",
            X: 0,
            Y: 1,
            Width: 4,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "40000000-0000-4000-8000-000000000003",
            Kind: "input-volume",
            Title: "",
            X: 0,
            Y: 2,
            Width: 4,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
          {
            Id: "40000000-0000-4000-8000-000000000004",
            Kind: "media",
            Title: "",
            X: 0,
            Y: 3,
            Width: 4,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "auto",
          },
        ],
      },
    ],
  };
}

export class MockClient implements DeckHandClient {
  private readonly epoch = newUuid().replace(/-/g, "");
  private sequence = 1;
  private devices: DeviceState = makeInitialDevices();
  private deck: DeckProfile = makeInitialDeck();
  private listeners = new Set<(state: StateEnvelope) => void>();
  private uiSettingsListeners = new Set<(settings: UiSettingsView) => void>();
  private metricsTick = 0;
  private mediaTrackIndex = 0;

  private envelope(): StateEnvelope {
    return {
      Epoch: this.epoch,
      Sequence: this.sequence,
      ObservedAt: new Date().toISOString(),
      Devices: deepClone(this.devices),
    };
  }

  private emit(env: StateEnvelope): void {
    for (const cb of this.listeners) {
      cb(deepClone(env));
    }
  }

  async state(): Promise<StateEnvelope> {
    await sleep(45);
    return this.envelope();
  }

  async metrics(): Promise<MetricsSnapshot> {
    await sleep(30);
    this.metricsTick += 1;
    const wave = Math.sin(this.metricsTick * 0.7);
    const cpu = Math.max(4, Math.min(96, Math.round((24 + wave * 6.5) * 10) / 10));
    const memTotal = 32 * 1024 * 1024 * 1024;
    const memUsed = Math.round((18.4 + Math.cos(this.metricsTick * 0.4) * 0.3) * 1024 * 1024 * 1024);
    return {
      ObservedAt: new Date().toISOString(),
      CpuPercent: cpu,
      MemoryUsed: memUsed,
      MemoryTotal: memTotal,
      ReceiveBytesPerSecond: Math.max(0, Math.round((142 + wave * 68) * 1024)),
      SendBytesPerSecond: Math.max(0, Math.round((38 + Math.cos(this.metricsTick) * 18) * 1024)),
      Error: null,
    };
  }

  async loadDeck(): Promise<DeckProfile> {
    await sleep(30);
    return cloneProfile(this.deck);
  }

  async saveDeck(profile: DeckProfile): Promise<void> {
    await sleep(60);
    const cleaned = cleanProfile(profile);
    const err = validateDeck(cleaned);
    if (err) {
      throw new Error(err);
    }
    this.deck = cleaned;
  }

  async onState(cb: (state: StateEnvelope) => void): Promise<() => void> {
    this.listeners.add(cb);
    return () => {
      this.listeners.delete(cb);
    };
  }

  async onNavigate(_cb: (view: string) => void): Promise<() => void> {
    return () => {};
  }

  async loadUiSettings(): Promise<UiSettingsView> {
    const stored = readStoredUiSettings();
    return {
      ...stored,
      EffectiveLanguage: resolveEffectiveLanguage(stored.Language),
    };
  }

  async saveUiSettings(settings: UiSettings): Promise<void> {
    if (
      settings.Version !== 1 ||
      !isValidLanguageSetting(settings.Language) ||
      !isValidThemeSetting(settings.Theme)
    ) {
      throw new Error(MOCK_HOST_ZH.invalidUiSettings);
    }
    const clean: UiSettings = {
      Version: 1,
      Language: settings.Language,
      Theme: settings.Theme,
    };
    if (typeof window !== "undefined") {
      try {
        window.localStorage.setItem(UI_SETTINGS_STORAGE_KEY, JSON.stringify(clean));
      } catch {
        // Ignore storage errors in restricted contexts.
      }
    }
    const view: UiSettingsView = {
      ...clean,
      EffectiveLanguage: resolveEffectiveLanguage(clean.Language),
    };
    for (const cb of this.uiSettingsListeners) {
      cb({ ...view });
    }
  }

  async onUiSettings(cb: (settings: UiSettingsView) => void): Promise<() => void> {
    this.uiSettingsListeners.add(cb);
    return () => {
      this.uiSettingsListeners.delete(cb);
    };
  }

  private update: UpdateView = {
    Current: "0.1.5",
    Enabled: true,
    Beta: false,
    CheckedAt: null,
    Latest: null,
    Available: false,
  };

  async updateStatus(): Promise<UpdateView> {
    return { ...this.update };
  }

  async updateCheck(): Promise<UpdateView> {
    await sleep(600);
    this.update = {
      ...this.update,
      CheckedAt: Date.now(),
      Latest: {
        Tag: "v0.2.0",
        Name: "DeckHand v0.2.0 (preview)",
        Url: "https://github.com/zyphlux/DeckHand/releases/tag/v0.2.0",
        Notes: "- 场景支持步骤列表\n- 托盘面板可自定义页面\n- 修复若干问题",
        Prerelease: true,
        PublishedAt: new Date().toISOString(),
        Installer: {
          Name: "DeckHand_0.2.0_x64-setup.exe",
          Url: "https://github.com/zyphlux/DeckHand/releases/download/v0.2.0/DeckHand_0.2.0_x64-setup.exe",
          Size: 1748001,
        },
      },
      Available: true,
    };
    return { ...this.update };
  }

  async updateSetEnabled(enabled: boolean): Promise<UpdateView> {
    this.update = { ...this.update, Enabled: enabled };
    return { ...this.update };
  }

  async updateSetBeta(beta: boolean): Promise<UpdateView> {
    this.update = { ...this.update, Beta: beta };
    return { ...this.update };
  }

  private updateProgressListeners = new Set<(progress: UpdateProgress) => void>();

  async updateInstall(): Promise<void> {
    const total = this.update.Latest?.Installer?.Size ?? 0;
    if (!this.update.Available || total <= 0) throw new Error("已是最新版本");
    for (let step = 0; step <= 10; step++) {
      await sleep(150);
      const progress = { Received: Math.round((total * step) / 10), Total: total };
      this.updateProgressListeners.forEach((cb) => cb(progress));
    }
  }

  async onUpdateProgress(cb: (progress: UpdateProgress) => void): Promise<() => void> {
    this.updateProgressListeners.add(cb);
    return () => {
      this.updateProgressListeners.delete(cb);
    };
  }

  async updateOpen(): Promise<void> {
    if (typeof window !== "undefined") {
      window.open(this.update.Latest?.Url ?? "https://github.com/zyphlux/DeckHand/releases");
    }
  }

  async send(
    type: string,
    resourceId: string | null = null,
    value: number | null = null,
    extra?: SendExtra
  ): Promise<Reply> {
    const id = newUuid();
    await sleep(type === "scene.run" ? 220 : 80);

    if (type === "metrics.get") {
      const m = await this.metrics();
      return {
        Id: id,
        Success: true,
        Code: "OK",
        Message: MOCK_HOST_ZH.metricsSample,
        State: null,
        Value: null,
        Metrics: m,
      };
    }

    if (type === "state.get") {
      const env = this.envelope();
      return {
        Id: id,
        Success: true,
        Code: "OK",
        Message: MOCK_HOST_ZH.ok,
        State: env,
        Value: null,
        Metrics: null,
      };
    }

    try {
      const replyValue = this.applyCommand(type, resourceId, value, extra);
      this.sequence += 1;
      const env = this.envelope();
      this.emit(env);
      return {
        Id: id,
        Success: true,
        Code: "OK",
        Message: MOCK_HOST_ZH.ok,
        State: env,
        Value: replyValue,
        Metrics: null,
      };
    } catch (err) {
      const message = err instanceof Error ? err.message : MOCK_HOST_ZH.commandFailed;
      return {
        Id: id,
        Success: false,
        Code: "DEVICE_ERROR",
        Message: message,
        State: type === "scene.run" ? this.envelope() : null,
        Value: err instanceof Error && "completed" in err ? Number(err.completed) : null,
        Metrics: null,
      };
    }
  }

  private applyCommand(
    type: string,
    resourceId: string | null,
    value: number | null,
    extra?: SendExtra
  ): number | null {
    switch (type) {
      case "audio.volume.set": {
        if (value === null || !Number.isFinite(value) || value < 0 || value > 100) {
          throw new Error(MOCK_HOST_ZH.valueRange);
        }
        const pct = Math.round(value);
        this.devices.Audio.Volume = pct / 100;
        if (this.devices.Audio.Muted && pct > 0) {
          this.devices.Audio.Muted = false;
        }
        return pct;
      }

      case "audio.mute.set": {
        if (value !== 0 && value !== 1) {
          throw new Error(MOCK_HOST_ZH.muteRange);
        }
        this.devices.Audio.Muted = value === 1;
        return value;
      }

      case "audio.output.set": {
        const target = this.devices.Audio.Devices.find((d) => d.Id === resourceId);
        if (!target) throw new Error(MOCK_HOST_ZH.outputNotFound);
        for (const d of this.devices.Audio.Devices) {
          d.IsDefault = d.Id === target.Id;
        }
        if (this.devices.CommsSync?.Output) {
          this.devices.CommsSync.OutputDevice = target.Name;
        }
        return null;
      }

      case "audio.input.volume.set": {
        if (!this.devices.Input) throw new Error(MOCK_HOST_ZH.noMic);
        if (value === null || !Number.isFinite(value) || value < 0 || value > 100) {
          throw new Error(MOCK_HOST_ZH.valueRange);
        }
        const pct = Math.round(value);
        this.devices.Input.Volume = pct / 100;
        if (this.devices.Input.Muted && pct > 0) {
          this.devices.Input.Muted = false;
        }
        return pct;
      }

      case "audio.input.mute.set": {
        if (!this.devices.Input) throw new Error(MOCK_HOST_ZH.noMic);
        if (value !== 0 && value !== 1) {
          throw new Error(MOCK_HOST_ZH.muteRange);
        }
        this.devices.Input.Muted = value === 1;
        return value;
      }

      case "audio.input.set": {
        if (!this.devices.Input) throw new Error(MOCK_HOST_ZH.noMic);
        const target = this.devices.Input.Devices.find((d) => d.Id === resourceId);
        if (!target) throw new Error(MOCK_HOST_ZH.micNotFound);
        for (const d of this.devices.Input.Devices) {
          d.IsDefault = d.Id === target.Id;
        }
        if (this.devices.CommsSync?.Input) {
          this.devices.CommsSync.InputDevice = target.Name;
        }
        return null;
      }

      case "audio.app.volume.set": {
        const app = (this.devices.Apps ?? []).find((a) => a.Id === resourceId);
        if (!app) throw new Error(MOCK_HOST_ZH.appSessionNotFound);
        if (value === null || !Number.isFinite(value) || value < 0 || value > 100) {
          throw new Error(MOCK_HOST_ZH.valueRange);
        }
        const pct = Math.round(value);
        app.Volume = pct;
        if (app.Muted && pct > 0) {
          app.Muted = false;
        }
        return pct;
      }

      case "audio.app.mute.set": {
        const app = (this.devices.Apps ?? []).find((a) => a.Id === resourceId);
        if (!app) throw new Error(MOCK_HOST_ZH.appSessionNotFound);
        if (value !== 0 && value !== 1) {
          throw new Error(MOCK_HOST_ZH.muteRange);
        }
        app.Muted = value === 1;
        return value;
      }

      case "audio.commsync.set": {
        if (!this.devices.CommsSync) {
          throw new Error(MOCK_HOST_ZH.commsNotRunning);
        }
        if (value !== 0 && value !== 1) {
          throw new Error(MOCK_HOST_ZH.syncValueRange);
        }
        if (resourceId === "output") {
          this.devices.CommsSync.Output = value === 1;
          if (value === 1) {
            const cur = this.devices.Audio.Devices.find((d) => d.IsDefault);
            if (cur) this.devices.CommsSync.OutputDevice = cur.Name;
          }
          return value;
        }
        if (resourceId === "input") {
          this.devices.CommsSync.Input = value === 1;
          if (value === 1) {
            const cur = this.devices.Input?.Devices.find((d) => d.IsDefault);
            if (cur) this.devices.CommsSync.InputDevice = cur.Name;
          }
          return value;
        }
        throw new Error(MOCK_HOST_ZH.syncDirRange);
      }

      case "display.brightness.set": {
        const disp = this.devices.Displays.find((d) => d.Id === resourceId);
        if (!disp) throw new Error(MOCK_HOST_ZH.displayNotFound);
        if (!disp.BrightnessSupported) throw new Error(MOCK_HOST_ZH.brightnessUnsupported);
        if (value === null || !Number.isFinite(value) || value < 0 || value > 100) {
          throw new Error(MOCK_HOST_ZH.valueRange);
        }
        const pct = Math.round(value);
        const span = Math.max(1, disp.Maximum - disp.Minimum);
        disp.Current = Math.round(disp.Minimum + (pct / 100) * span);
        return pct;
      }

      case "display.sdrWhiteLevel.set": {
        const disp = this.devices.Displays.find(
          (d) => d.Color.DevicePath === resourceId || d.Id === resourceId
        );
        if (!disp) throw new Error(MOCK_HOST_ZH.displayNotFound);
        if (disp.Color.Mode !== "HDR") throw new Error(MOCK_HOST_ZH.hdrOff);
        if (value === null || !Number.isFinite(value) || value < 0 || value > 100) {
          throw new Error(MOCK_HOST_ZH.valueRange);
        }
        const pct = Math.round(value);
        disp.Color.SdrPercent = pct;
        disp.Color.SdrWhiteNits = 80 + pct * 4;
        return pct;
      }

      case "display.hdr.set": {
        const disp = this.devices.Displays.find((d) => d.Id === resourceId);
        if (!disp) throw new Error(MOCK_HOST_ZH.displayNotFound);
        const supported =
          typeof disp.HdrSupported === "boolean"
            ? disp.HdrSupported
            : Boolean(disp.Color.HdrSupported);
        if (!supported) throw new Error(MOCK_HOST_ZH.hdrUnsupported);
        if (value !== 0 && value !== 1) {
          throw new Error(MOCK_HOST_ZH.hdrRange);
        }
        if (value === 1) {
          disp.Color.Mode = "HDR";
          if (disp.Color.SdrPercent === null) {
            disp.Color.SdrPercent = 45;
            disp.Color.SdrWhiteNits = 260;
          }
        } else {
          disp.Color.Mode = "SDR";
        }
        return value;
      }

      case "media.playpause": {
        if (!this.devices.Media) throw new Error(MOCK_HOST_ZH.noMedia);
        this.devices.Media.Playing = !this.devices.Media.Playing;
        return this.devices.Media.Playing ? 1 : 0;
      }

      case "media.next": {
        if (!this.devices.Media) throw new Error(MOCK_HOST_ZH.noMedia);
        this.mediaTrackIndex = (this.mediaTrackIndex + 1) % MOCK_PLAYLIST.length;
        this.devices.Media = {
          ...MOCK_PLAYLIST[this.mediaTrackIndex],
          Playing: true,
        };
        return null;
      }

      case "media.previous": {
        if (!this.devices.Media) throw new Error(MOCK_HOST_ZH.noMedia);
        this.mediaTrackIndex =
          (this.mediaTrackIndex - 1 + MOCK_PLAYLIST.length) % MOCK_PLAYLIST.length;
        this.devices.Media = {
          ...MOCK_PLAYLIST[this.mediaTrackIndex],
          Playing: true,
        };
        return null;
      }

      case "power.mode.set": {
        if (
          resourceId !== "efficiency" &&
          resourceId !== "balanced" &&
          resourceId !== "performance"
        ) {
          throw new Error(MOCK_HOST_ZH.powerModeFailed);
        }
        if (!this.devices.Power) {
          this.devices.Power = { Mode: resourceId, OnBattery: false };
        } else {
          this.devices.Power.Mode = resourceId;
        }
        return null;
      }

      case "system.awake.set": {
        if (value !== 0 && value !== 1) {
          throw new Error(MOCK_HOST_ZH.keepAwakeRange);
        }
        this.devices.KeepAwake = value === 1;
        return value;
      }

      case "system.lock": {
        return null;
      }

      case "system.display.off": {
        return null;
      }

      case "launch.run": {
        if (!isValidLaunchTarget(resourceId)) {
          throw new Error(MOCK_HOST_ZH.invalidLaunchTarget);
        }
        return null;
      }

      case "bluetooth.connect": {
        const phone = this.devices.Bluetooth.find((b) => b.Id === resourceId);
        if (!phone) throw new Error(MOCK_HOST_ZH.phoneNotFound);
        this.devices.ConnectedBluetoothId = phone.Id;
        this.devices.BluetoothStatus = `${MOCK_HOST_ZH.btConnectedPrefix}${phone.Name}`;
        return null;
      }

      case "bluetooth.disconnect": {
        this.devices.ConnectedBluetoothId = null;
        this.devices.BluetoothStatus = MOCK_HOST_ZH.btDisconnected;
        return null;
      }

      case "action.save": {
        const act = extra?.action;
        if (!act || !act.Name.trim() || !act.Target.trim()) {
          throw new Error(MOCK_HOST_ZH.actionRequired);
        }
        const idx = this.devices.Actions.findIndex((a) => a.Id === act.Id);
        const saved: SavedAction = {
          Id: act.Id || newUuid(),
          Name: act.Name.trim(),
          Target: act.Target.trim(),
          Shortcut: act.Shortcut?.trim() ? act.Shortcut.trim() : null,
        };
        if (idx >= 0) this.devices.Actions[idx] = saved;
        else this.devices.Actions.push(saved);
        return null;
      }

      case "action.run": {
        const act = this.devices.Actions.find((a) => a.Id === resourceId);
        if (!act) throw new Error(MOCK_HOST_ZH.actionNotFound);
        return null;
      }

      case "action.delete": {
        const before = this.devices.Actions.length;
        this.devices.Actions = this.devices.Actions.filter((a) => a.Id !== resourceId);
        if (this.devices.Actions.length === before) {
          throw new Error(MOCK_HOST_ZH.actionMissing);
        }
        return null;
      }

      case "scene.save": {
        const sc = extra?.scene;
        if (!sc || !sc.Name.trim()) {
          throw new Error(MOCK_HOST_ZH.sceneRequired);
        }
        const saved: SavedScene = {
          Id: sc.Id || newUuid(),
          Name: sc.Name.trim(),
          Steps: deepClone(sc.Steps),
        };
        const idx = this.devices.Scenes.findIndex((s) => s.Id === saved.Id);
        if (idx >= 0) this.devices.Scenes[idx] = saved;
        else this.devices.Scenes.push(saved);
        return null;
      }

      case "scene.run": {
        const sc = this.devices.Scenes.find((s) => s.Id === resourceId);
        if (!sc) throw new Error(MOCK_HOST_ZH.sceneNotFound);
        let completed = 0;
        for (const step of sc.Steps) {
          try {
            this.applyCommand(step.Type, step.ResourceId, step.Value);
          } catch (err) {
            this.sequence++;
            throw Object.assign(new Error(err instanceof Error ? err.message : MOCK_HOST_ZH.commandFailed), { completed });
          }
          completed += 1;
        }
        return completed;
      }

      case "scene.delete": {
        const before = this.devices.Scenes.length;
        this.devices.Scenes = this.devices.Scenes.filter((s) => s.Id !== resourceId);
        if (this.devices.Scenes.length === before) {
          throw new Error(MOCK_HOST_ZH.sceneMissing);
        }
        return null;
      }

      default:
        throw new Error(`${MOCK_HOST_ZH.unsupportedActionPrefix}${type}`);
    }
  }
}

export class TauriClient implements DeckHandClient {
  private buildCommand(
    type: string,
    resourceId: string | null = null,
    value: number | null = null,
    extra?: SendExtra
  ): Command {
    return {
      Id: newUuid(),
      Type: type,
      ResourceId: resourceId,
      Value: value,
      Version: 1,
      Action: extra?.action ?? null,
      Scene: extra?.scene ?? null,
    };
  }

  async state(): Promise<StateEnvelope> {
    const reply = await this.send("state.get");
    if (!reply.Success || !reply.State) {
      throw new Error(reply.Message || MOCK_HOST_ZH.cannotReadState);
    }
    return reply.State;
  }

  async send(
    type: string,
    resourceId: string | null = null,
    value: number | null = null,
    extra?: SendExtra
  ): Promise<Reply> {
    const command = this.buildCommand(type, resourceId, value, extra);

    return native<Reply>("host_call", { command });
  }

  async metrics(): Promise<MetricsSnapshot> {
    return native<MetricsSnapshot>("metrics");
  }

  async loadDeck(): Promise<DeckProfile> {
    return native<DeckProfile>("deck_load");
  }

  async saveDeck(profile: DeckProfile): Promise<void> {
    await native<void>("deck_save", { profile });
  }

  async onState(cb: (state: StateEnvelope) => void): Promise<() => void> {
    return await listen<StateEnvelope>("deckhand://state", ({ payload }) => cb(payload));
  }

  async onNavigate(cb: (view: string) => void): Promise<() => void> {
    return await listen<NavigatePayload | { view?: string } | string>(
      "deckhand://navigate",
      ({ payload }) => {
        const raw =
          typeof payload === "string"
            ? payload
            : typeof payload === "object" && payload !== null
              ? "View" in payload && typeof payload.View === "string"
                ? payload.View
                : "view" in payload && typeof payload.view === "string"
                  ? payload.view
                  : ""
              : "";
        if (raw) cb(raw);
      }
    );
  }

  async loadUiSettings(): Promise<UiSettingsView> {
    return native<UiSettingsView>("ui_settings_load");
  }

  async saveUiSettings(settings: UiSettings): Promise<void> {
    await native<void>("ui_settings_save", { settings });
  }

  async onUiSettings(cb: (settings: UiSettingsView) => void): Promise<() => void> {
    return await listen<UiSettingsView>("deckhand://ui-settings", ({ payload }) => cb(payload));
  }

  async updateStatus(): Promise<UpdateView> {
    return native<UpdateView>("update_status");
  }

  async updateCheck(): Promise<UpdateView> {
    return native<UpdateView>("update_check");
  }

  async updateSetEnabled(enabled: boolean): Promise<UpdateView> {
    return native<UpdateView>("update_set_enabled", { enabled });
  }

  async updateSetBeta(beta: boolean): Promise<UpdateView> {
    return native<UpdateView>("update_set_beta", { beta });
  }

  async updateInstall(): Promise<void> {
    await native<void>("update_install");
  }

  async onUpdateProgress(cb: (progress: UpdateProgress) => void): Promise<() => void> {
    return await listen<UpdateProgress>("deckhand://update-progress", ({ payload }) => cb(payload));
  }

  async updateOpen(): Promise<void> {
    await native<void>("update_open");
  }
}

async function native<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (err) {
    throw err instanceof Error ? err : new Error(String(err));
  }
}

export function openWindow(kind: "main" | "flyout", view?: string): Promise<void> {
  return native<void>("open_window", { kind, view });
}

/** Resizes the tray flyout to its content (logical px) and shows it. */
export function fitFlyout(height: number): Promise<void> {
  return native<void>("fit_flyout", { height });
}

export const PENDING_EDIT_STORAGE_KEY = "deckhand.pending-edit";
const PENDING_EDIT_TTL_MS = 15_000;

/**
 * Hand off an edit target (<pageId> or "flyout") from the tray flyout window to
 * the main window when opening via openWindow("main").
 */
export function setPendingEditTarget(target: string): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(
      PENDING_EDIT_STORAGE_KEY,
      JSON.stringify({ target, ts: Date.now() })
    );
  } catch {
    // Ignore storage errors in restricted contexts.
  }
}

export function consumePendingEditTarget(): string | null {
  if (typeof window === "undefined") return null;
  try {
    const raw = window.localStorage.getItem(PENDING_EDIT_STORAGE_KEY);
    if (!raw) return null;
    window.localStorage.removeItem(PENDING_EDIT_STORAGE_KEY);
    const parsed: unknown = JSON.parse(raw);
    if (
      parsed &&
      typeof parsed === "object" &&
      typeof (parsed as Record<string, unknown>).target === "string" &&
      typeof (parsed as Record<string, unknown>).ts === "number"
    ) {
      const rec = parsed as { target: string; ts: number };
      if (Date.now() - rec.ts <= PENDING_EDIT_TTL_MS && rec.target.length > 0) {
        return rec.target;
      }
    }
  } catch {
    // Ignore malformed storage entries.
  }
  return null;
}

let cachedClient: DeckHandClient | null = null;

export function shouldUseMock(): boolean {
  if (typeof window === "undefined") return true;
  const params = new URLSearchParams(window.location.search);
  if (params.has("mock")) return true;
  const win = window as Window & { __TAURI_INTERNALS__?: unknown };
  return typeof win.__TAURI_INTERNALS__ === "undefined";
}

export function getClient(): DeckHandClient {
  if (!cachedClient) {
    cachedClient = shouldUseMock() ? new MockClient() : new TauriClient();
  }
  return cachedClient;
}
