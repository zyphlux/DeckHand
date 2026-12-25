/**
 * Transport abstraction for DeckHand host IPC and deck profile persistence.
 * Uses MockClient when running outside Tauri or with ?mock; uses TauriClient inside Tauri.
 */
import { invoke } from "@tauri-apps/api/core";
import type {
  Command,
  DeckProfile,
  DeviceState,
  MetricsSnapshot,
  Reply,
  SavedAction,
  SavedScene,
  StateEnvelope,
} from "$lib/api/types";
import { cloneProfile, newUuid, validateDeck } from "$lib/deck/rules";

export interface SendExtra {
  action?: SavedAction;
  scene?: SavedScene;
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
  onState(cb: (state: StateEnvelope) => void): () => void;
}

function deepClone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function makeInitialDevices(): DeviceState {
  return {
    Audio: {
      Devices: [
        { Id: "out-dac", Name: "扬声器 (USB DAC)", IsDefault: true },
        { Id: "out-xm5", Name: "WH-1000XM5 耳机", IsDefault: false },
        { Id: "out-mon", Name: "Studio Display 音频", IsDefault: false },
      ],
      Volume: 0.68,
      Muted: false,
      Error: null,
    },
    Input: {
      Devices: [
        { Id: "in-mv7", Name: "Shure MV7 USB", IsDefault: true },
        { Id: "in-arr", Name: "阵列麦克风 (Realtek)", IsDefault: false },
      ],
      Volume: 0.82,
      Muted: false,
      Error: null,
    },
    Displays: [
      {
        Id: "disp-main",
        Name: "Studio Display 5K",
        Left: 0,
        Top: 0,
        Width: 5120,
        Height: 2880,
        BrightnessSupported: true,
        Minimum: 0,
        Current: 76,
        Maximum: 100,
        Error: null,
        Color: {
          Mode: "HDR",
          HdrSupported: true,
          SdrWhiteNits: 328,
          Error: null,
          DevicePath: "disp-main",
          FriendlyName: "Studio Display 5K",
          SdrPercent: 62,
        },
      },
      {
        Id: "disp-side",
        Name: "LG 27GN950",
        Left: 5120,
        Top: 0,
        Width: 3840,
        Height: 2160,
        BrightnessSupported: true,
        Minimum: 0,
        Current: 52,
        Maximum: 100,
        Error: null,
        Color: {
          Mode: "SDR",
          HdrSupported: true,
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
    BluetoothStatus: "已就绪",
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
          { Type: "audio.output.set", ResourceId: "out-xm5", Value: null },
          { Type: "audio.volume.set", ResourceId: null, Value: 36 },
          { Type: "display.brightness.set", ResourceId: "disp-main", Value: 38 },
          { Type: "display.brightness.set", ResourceId: "disp-side", Value: 30 },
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
      OutputDevice: "扬声器 (USB DAC)",
      InputDevice: "Shure MV7 USB",
      ExternalService: true,
      Error: null,
    },
  };
}

function makeInitialDeck(): DeckProfile {
  const homeId = "48a4a452-ea2b-426c-98ce-ffdae9373610";
  const workId = "59b5b563-fb3c-437d-89df-00ebf0484721";
  const nightId = "6ac6c674-0c4d-448e-9ae0-11fc01595832";

  return {
    Version: 1,
    HomePageId: homeId,
    Columns: 4,
    Pages: [
      {
        Id: homeId,
        Name: "主页",
        Position: 0,
        Columns: 4,
        Widgets: [
          {
            Id: "10000000-0000-4000-8000-000000000001",
            Kind: "output-volume",
            Title: "输出音量",
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "blue",
          },
          {
            Id: "10000000-0000-4000-8000-000000000002",
            Kind: "clock",
            Title: "此刻",
            X: 2,
            Y: 0,
            Width: 1,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "blue",
          },
          {
            Id: "10000000-0000-4000-8000-000000000003",
            Kind: "performance",
            Title: "系统负载",
            X: 3,
            Y: 0,
            Width: 1,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "mint",
          },
          {
            Id: "10000000-0000-4000-8000-000000000004",
            Kind: "display-brightness",
            Title: "主屏亮度",
            X: 0,
            Y: 1,
            Width: 2,
            Height: 1,
            Target: "disp-main",
            Text: null,
            Accent: "amber",
          },
          {
            Id: "10000000-0000-4000-8000-000000000005",
            Kind: "audio-cycle",
            Title: "循环输出",
            X: 2,
            Y: 1,
            Width: 1,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "blue",
          },
          {
            Id: "10000000-0000-4000-8000-000000000006",
            Kind: "input-volume",
            Title: "麦克风",
            X: 3,
            Y: 1,
            Width: 1,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "mint",
          },
          {
            Id: "10000000-0000-4000-8000-000000000007",
            Kind: "bluetooth",
            Title: "蓝牙音频",
            X: 0,
            Y: 2,
            Width: 1,
            Height: 1,
            Target: "bt-iphone",
            Text: null,
            Accent: "mint",
          },
          {
            Id: "10000000-0000-4000-8000-000000000008",
            Kind: "scene",
            Title: "场景",
            X: 1,
            Y: 2,
            Width: 1,
            Height: 1,
            Target: "b2222222-2222-4222-8222-222222222201",
            Text: null,
            Accent: "violet",
          },
          {
            Id: "10000000-0000-4000-8000-000000000009",
            Kind: "action",
            Title: "快捷操作",
            X: 2,
            Y: 2,
            Width: 1,
            Height: 1,
            Target: "a1111111-1111-4111-8111-111111111101",
            Text: null,
            Accent: "blue",
          },
          {
            Id: "10000000-0000-4000-8000-000000000010",
            Kind: "note",
            Title: "桌面临时备忘",
            X: 3,
            Y: 2,
            Width: 1,
            Height: 1,
            Target: null,
            Text: "晚间会议前切回耳机，并将主屏亮度降至 55%。",
            Accent: "amber",
          },
        ],
      },
      {
        Id: workId,
        Name: "工作",
        Position: 1,
        Columns: 3,
        Widgets: [
          {
            Id: "20000000-0000-4000-8000-000000000001",
            Kind: "display-sdr",
            Title: "HDR 下 SDR 亮度",
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
            Target: "disp-main",
            Text: null,
            Accent: "amber",
          },
          {
            Id: "20000000-0000-4000-8000-000000000002",
            Kind: "audio-device",
            Title: "切换输出",
            X: 2,
            Y: 0,
            Width: 1,
            Height: 1,
            Target: "out-xm5",
            Text: null,
            Accent: "blue",
          },
          {
            Id: "20000000-0000-4000-8000-000000000003",
            Kind: "display-brightness",
            Title: "副屏亮度",
            X: 0,
            Y: 1,
            Width: 2,
            Height: 1,
            Target: "disp-side",
            Text: null,
            Accent: "amber",
          },
          {
            Id: "20000000-0000-4000-8000-000000000004",
            Kind: "scene",
            Title: "场景",
            X: 2,
            Y: 1,
            Width: 1,
            Height: 1,
            Target: "b2222222-2222-4222-8222-222222222202",
            Text: null,
            Accent: "violet",
          },
        ],
      },
      {
        Id: nightId,
        Name: "夜间",
        Position: 2,
        Columns: 2,
        Widgets: [
          {
            Id: "30000000-0000-4000-8000-000000000001",
            Kind: "output-volume",
            Title: "夜间音量",
            X: 0,
            Y: 0,
            Width: 2,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "blue",
          },
          {
            Id: "30000000-0000-4000-8000-000000000002",
            Kind: "scene",
            Title: "场景",
            X: 0,
            Y: 1,
            Width: 1,
            Height: 1,
            Target: "b2222222-2222-4222-8222-222222222201",
            Text: null,
            Accent: "violet",
          },
          {
            Id: "30000000-0000-4000-8000-000000000003",
            Kind: "clock",
            Title: "此刻",
            X: 1,
            Y: 1,
            Width: 1,
            Height: 1,
            Target: null,
            Text: null,
            Accent: "blue",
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
  private metricsTick = 0;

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
    const err = validateDeck(profile);
    if (err) {
      throw new Error(err);
    }
    this.deck = cloneProfile(profile);
  }

  onState(cb: (state: StateEnvelope) => void): () => void {
    this.listeners.add(cb);
    return () => {
      this.listeners.delete(cb);
    };
  }

  async send(
    type: string,
    resourceId: string | null = null,
    value: number | null = null,
    extra?: SendExtra
  ): Promise<Reply> {
    const id = newUuid();
    await sleep(type === "scene.run" ? 260 : 95);

    if (type === "metrics.get") {
      const m = await this.metrics();
      return {
        Id: id,
        Success: true,
        Code: "OK",
        Message: "监控采样",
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
        Message: "已完成",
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
        Message: "已完成",
        State: env,
        Value: replyValue,
        Metrics: null,
      };
    } catch (err) {
      const message = err instanceof Error ? err.message : "命令执行失败";
      return {
        Id: id,
        Success: false,
        Code: "DEVICE_ERROR",
        Message: message,
        State: null,
        Value: null,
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
          throw new Error("数值必须为 0–100");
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
          throw new Error("静音值必须为 0 或 1");
        }
        this.devices.Audio.Muted = value === 1;
        return value;
      }

      case "audio.output.set": {
        const target = this.devices.Audio.Devices.find((d) => d.Id === resourceId);
        if (!target) throw new Error("未找到指定的音频输出设备");
        for (const d of this.devices.Audio.Devices) {
          d.IsDefault = d.Id === target.Id;
        }
        if (this.devices.CommsSync?.Output) {
          this.devices.CommsSync.OutputDevice = target.Name;
        }
        return null;
      }

      case "audio.input.volume.set": {
        if (!this.devices.Input) throw new Error("没有可用麦克风");
        if (value === null || !Number.isFinite(value) || value < 0 || value > 100) {
          throw new Error("数值必须为 0–100");
        }
        const pct = Math.round(value);
        this.devices.Input.Volume = pct / 100;
        if (this.devices.Input.Muted && pct > 0) {
          this.devices.Input.Muted = false;
        }
        return pct;
      }

      case "audio.input.mute.set": {
        if (!this.devices.Input) throw new Error("没有可用麦克风");
        if (value !== 0 && value !== 1) {
          throw new Error("静音值必须为 0 或 1");
        }
        this.devices.Input.Muted = value === 1;
        return value;
      }

      case "audio.input.set": {
        if (!this.devices.Input) throw new Error("没有可用麦克风");
        const target = this.devices.Input.Devices.find((d) => d.Id === resourceId);
        if (!target) throw new Error("未找到指定的麦克风设备");
        for (const d of this.devices.Input.Devices) {
          d.IsDefault = d.Id === target.Id;
        }
        if (this.devices.CommsSync?.Input) {
          this.devices.CommsSync.InputDevice = target.Name;
        }
        return null;
      }

      case "audio.commsync.set": {
        if (!this.devices.CommsSync) {
          throw new Error("当前实例未运行通信设备同步");
        }
        if (value !== 0 && value !== 1) {
          throw new Error("同步值必须为 0 或 1");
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
        throw new Error("同步方向必须为 output 或 input");
      }

      case "display.brightness.set": {
        const disp = this.devices.Displays.find((d) => d.Id === resourceId);
        if (!disp) throw new Error("显示器未找到或已离线");
        if (!disp.BrightnessSupported) throw new Error("此屏不支持硬件亮度控制");
        if (value === null || !Number.isFinite(value) || value < 0 || value > 100) {
          throw new Error("数值必须为 0–100");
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
        if (!disp) throw new Error("显示器未找到或已离线");
        if (disp.Color.Mode !== "HDR") throw new Error("此屏当前未开启 HDR");
        if (value === null || !Number.isFinite(value) || value < 0 || value > 100) {
          throw new Error("数值必须为 0–100");
        }
        // Windows SDR white level quantizes cleanly in 5% (20 nits) or 1% steps; keep integer %
        const pct = Math.round(value);
        disp.Color.SdrPercent = pct;
        disp.Color.SdrWhiteNits = 80 + pct * 4;
        return pct;
      }

      case "bluetooth.connect": {
        const phone = this.devices.Bluetooth.find((b) => b.Id === resourceId);
        if (!phone) throw new Error("未找到已配对的手机");
        this.devices.ConnectedBluetoothId = phone.Id;
        this.devices.BluetoothStatus = `已连接 ${phone.Name}`;
        return null;
      }

      case "bluetooth.disconnect": {
        this.devices.ConnectedBluetoothId = null;
        this.devices.BluetoothStatus = "未连接";
        return null;
      }

      case "action.save": {
        const act = extra?.action;
        if (!act || !act.Name.trim() || !act.Target.trim()) {
          throw new Error("请填写快捷操作名称与目标路径");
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
        if (!act) throw new Error("快捷操作未找到或已删除");
        return null;
      }

      case "action.delete": {
        const before = this.devices.Actions.length;
        this.devices.Actions = this.devices.Actions.filter((a) => a.Id !== resourceId);
        if (this.devices.Actions.length === before) {
          throw new Error("快捷操作不存在");
        }
        return null;
      }

      case "scene.save": {
        const sc = extra?.scene;
        if (!sc || !sc.Name.trim()) {
          throw new Error("请填写场景名称");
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
        if (!sc) throw new Error("场景未找到或已删除");
        let completed = 0;
        for (const step of sc.Steps) {
          this.applyCommand(step.Type, step.ResourceId, step.Value);
          completed += 1;
        }
        return completed;
      }

      case "scene.delete": {
        const before = this.devices.Scenes.length;
        this.devices.Scenes = this.devices.Scenes.filter((s) => s.Id !== resourceId);
        if (this.devices.Scenes.length === before) {
          throw new Error("场景不存在");
        }
        return null;
      }

      default:
        throw new Error(`不支持的动作：${type}`);
    }
  }
}

export class TauriClient implements DeckHandClient {
  private listeners = new Set<(state: StateEnvelope) => void>();

  private emit(env: StateEnvelope): void {
    for (const cb of this.listeners) {
      cb(env);
    }
  }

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
      throw new Error(reply.Message || "无法读取主机状态");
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
    // TODO(U3): wire Rust `host_call` command in src-tauri to the deckhand-host named pipe.
    const reply = await invoke<Reply>("host_call", { command });
    if (reply.Success && reply.State) {
      this.emit(reply.State);
    }
    return reply;
  }

  async metrics(): Promise<MetricsSnapshot> {
    const reply = await this.send("metrics.get");
    if (!reply.Success || !reply.Metrics) {
      throw new Error(reply.Message || "性能采样不可用");
    }
    return reply.Metrics;
  }

  async loadDeck(): Promise<DeckProfile> {
    // TODO(U3): wire Rust `deck_load` command in src-tauri to DeckStore::load.
    return invoke<DeckProfile>("deck_load");
  }

  async saveDeck(profile: DeckProfile): Promise<void> {
    // TODO(U3): wire Rust `deck_save` command in src-tauri to DeckStore::save.
    await invoke<void>("deck_save", { profile });
  }

  onState(cb: (state: StateEnvelope) => void): () => void {
    this.listeners.add(cb);
    // TODO(U3): subscribe to Tauri host push events (e.g. listen<StateEnvelope>('host:state', ...))
    // once src-tauri maintains a state.subscribe pipe connection.
    return () => {
      this.listeners.delete(cb);
    };
  }
}

let cachedClient: DeckHandClient | null = null;

function shouldUseMock(): boolean {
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
