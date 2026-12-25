import { getClient } from "$lib/api/client";
import type { SendExtra } from "$lib/api/client";
import type {
  DeckProfile,
  DeckWidget,
  MetricsSnapshot,
  Reply,
  StateEnvelope,
} from "$lib/api/types";
import {
  columnsOf,
  defaultSizeForKind,
  findSpace,
  getKindMeta,
  newUuid,
  updateWidget,
} from "$lib/deck/rules";

export type ThemeMode = "dark" | "light";

const THEME_STORAGE_KEY = "deckhand.theme";

function formatTime(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return "--:--:--";
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}`;
}

class AppStore {
  theme = $state<ThemeMode>("dark");
  envelope = $state<StateEnvelope | null>(null);
  deck = $state<DeckProfile | null>(null);
  activePageId = $state<string>("");
  metrics = $state<MetricsSnapshot | null>(null);
  metricsError = $state<string | null>(null);
  loading = $state<boolean>(true);
  hostError = $state<string | null>(null);
  toastMessage = $state<string>("");
  toastError = $state<boolean>(false);
  toastVisible = $state<boolean>(false);

  private initialized = false;
  private unsubscribeState: Promise<() => void> | null = null;
  private toastTimer: ReturnType<typeof setTimeout> | null = null;
  private samplingMetrics = false;

  devices = $derived(this.envelope?.Devices ?? null);
  connected = $derived(this.envelope !== null && this.hostError === null);
  observedText = $derived(
    this.envelope ? formatTime(this.envelope.ObservedAt) : "--:--:--"
  );

  init(): void {
    if (this.initialized) return;
    this.initialized = true;

    this.initTheme();

    const client = getClient();
    this.unsubscribeState = client.onState((next) => this.applyState(next)).catch(() => {
      this.showToast("无法订阅主机状态，请重新打开窗口", true);
      return () => {};
    });
    // Register before taking the initial snapshot so changes cannot fall in a gap.
    void this.unsubscribeState.then(() => this.bootstrap());
  }

  private applyState(next: StateEnvelope): void {
    if (!this.envelope || this.envelope.Epoch !== next.Epoch ||
        this.envelope.Sequence <= next.Sequence) {
      this.envelope = next;
      this.hostError = null;
    }
  }

  private initTheme(): void {
    if (typeof window === "undefined") return;
    const params = new URLSearchParams(window.location.search);
    const paramTheme = params.get("theme");
    let initial: ThemeMode = "dark";
    if (paramTheme === "light" || paramTheme === "dark") {
      initial = paramTheme;
    } else {
      try {
        const stored = window.localStorage.getItem(THEME_STORAGE_KEY);
        if (stored === "light" || stored === "dark") initial = stored;
      } catch {
        // Ignore storage errors in restricted webviews.
      }
    }
    this.setTheme(initial);
  }

  setTheme(mode: ThemeMode): void {
    this.theme = mode;
    if (typeof document !== "undefined") {
      if (mode === "light") {
        document.documentElement.dataset.theme = "light";
      } else {
        delete document.documentElement.dataset.theme;
      }
    }
    if (typeof window !== "undefined") {
      try {
        window.localStorage.setItem(THEME_STORAGE_KEY, mode);
      } catch {
        // Ignore storage errors.
      }
    }
  }

  toggleTheme(): void {
    this.setTheme(this.theme === "dark" ? "light" : "dark");
  }

  showToast(message: string, isError = false): void {
    this.toastMessage = message;
    this.toastError = isError;
    this.toastVisible = true;
    if (this.toastTimer !== null) {
      clearTimeout(this.toastTimer);
    }
    this.toastTimer = setTimeout(() => {
      this.toastVisible = false;
      this.toastTimer = null;
    }, 2400);
  }

  async bootstrap(): Promise<void> {
    this.loading = true;
    await Promise.all([this.refreshState(), this.loadDeck()]);
    this.loading = false;
  }

  async refreshState(): Promise<void> {
    const client = getClient();
    try {
      const next = await client.state();
      this.applyState(next);
    } catch (err) {
      this.hostError = err instanceof Error ? err.message : "无法连接到本地主机";
    }
  }

  async loadDeck(): Promise<void> {
    const client = getClient();
    try {
      const profile = await client.loadDeck();
      this.deck = profile;
      if (!this.activePageId || !profile.Pages.some((p) => p.Id === this.activePageId)) {
        this.activePageId = profile.HomePageId;
      }
    } catch (err) {
      this.showToast(err instanceof Error ? err.message : "无法读取布局配置", true);
    }
  }

  async saveDeck(profile: DeckProfile): Promise<void> {
    const client = getClient();
    await client.saveDeck(profile);
    this.deck = profile;
    if (!profile.Pages.some((p) => p.Id === this.activePageId)) {
      this.activePageId = profile.HomePageId;
    }
  }

  async sendCommand(
    type: string,
    resourceId: string | null = null,
    value: number | null = null,
    extra?: SendExtra
  ): Promise<Reply> {
    const client = getClient();
    const reply = await client.send(type, resourceId, value, extra);
    if (!reply.Success) {
      throw new Error(reply.Message || "操作失败");
    }
    if (reply.State) {
      this.applyState(reply.State);
    }
    return reply;
  }

  /** Write a 0-100 fader command and return the host-confirmed percentage. */
  async writeNumeric(
    type: string,
    resourceId: string | null,
    value: number
  ): Promise<number> {
    const reply = await this.sendCommand(type, resourceId, Math.round(value));
    return reply.Value !== null && Number.isFinite(reply.Value)
      ? Math.round(reply.Value)
      : Math.round(value);
  }

  async sampleMetrics(): Promise<void> {
    if (this.samplingMetrics) return;
    this.samplingMetrics = true;
    const client = getClient();
    try {
      const snap = await client.metrics();
      this.metrics = snap;
      this.metricsError = snap.Error;
    } catch (err) {
      this.metricsError = err instanceof Error ? err.message : "采样不可用";
    } finally {
      this.samplingMetrics = false;
    }
  }

  /** Pin a control from Studio onto the currently visible deck page (or home page). */
  async pinToDeck(kind: string, target: string | null, title: string): Promise<void> {
    if (!this.deck) {
      await this.loadDeck();
    }
    const profile = this.deck;
    if (!profile) {
      this.showToast("尚未加载控制面配置", true);
      return;
    }
    const page =
      profile.Pages.find((p) => p.Id === this.activePageId) ??
      profile.Pages.find((p) => p.Id === profile.HomePageId) ??
      profile.Pages[0];
    if (!page) return;

    const cols = columnsOf(profile, page);
    const meta = getKindMeta(kind);
    const { width, height } = defaultSizeForKind(kind, cols);
    const spot = findSpace(page, cols, width, height);
    if (!spot) {
      this.showToast("当前控制页没有足够空位，请先清理或新建一页。", true);
      return;
    }

    const widget: DeckWidget = {
      Id: newUuid(),
      Kind: kind,
      Title: title.trim() || meta.label,
      X: spot.X,
      Y: spot.Y,
      Width: width,
      Height: height,
      Target: target,
      Text: kind === "note" ? "" : null,
      Accent: meta.accent,
    };

    const result = updateWidget(profile, page.Id, widget);
    if (result.error || !result.profile) {
      this.showToast(result.error ?? "无法添加到控制面", true);
      return;
    }

    try {
      await this.saveDeck(result.profile);
      this.showToast(`已将「${widget.Title}」固定到「${page.Name}」`);
    } catch (err) {
      this.showToast(err instanceof Error ? err.message : "保存控制面失败", true);
    }
  }

  async destroy(): Promise<void> {
    this.initialized = false;
    const pending = this.unsubscribeState;
    this.unsubscribeState = null;
    if (pending) await (await pending)();
  }
}

export const appStore = new AppStore();
