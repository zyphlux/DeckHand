import { getClient } from "$lib/api/client";
import type { SendExtra } from "$lib/api/client";
import type {
  DeckProfile,
  DeckWidget,
  MetricsSnapshot,
  Reply,
  StateEnvelope,
  UiLanguageSetting,
  UiLocale,
  UiSettingsView,
  UiThemeSetting,
} from "$lib/api/types";
import {
  cleanProfile,
  columnsOf,
  defaultSizeForKind,
  findSpace,
  getKindLabel,
  newUuid,
  normalizeLegacyAccents,
  updateWidget,
} from "$lib/deck/rules";
import {
  detectSystemLocale,
  formatTimeLong,
  hostError,
  setLocale,
  t,
} from "$lib/i18n/index.svelte";

export type ThemeMode = "dark" | "light";

function formatObserved(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return "--:--:--";
  return formatTimeLong(date);
}

class AppStore {
  theme = $state<ThemeMode>("dark");
  themePref = $state<UiThemeSetting>(null);
  languagePref = $state<UiLanguageSetting>(null);
  envelope = $state<StateEnvelope | null>(null);
  deck = $state<DeckProfile | null>(null);
  activePageId = $state<string>("");
  metrics = $state<MetricsSnapshot | null>(null);
  private metricsErrorRaw = $state<string | null>(null);
  loading = $state<boolean>(true);
  private hostErrorRaw = $state<{ code: string | null; message: string } | null>(null);
  toastMessage = $state<string>("");
  toastError = $state<boolean>(false);
  toastVisible = $state<boolean>(false);

  private initialized = false;
  private unsubscribeState: Promise<() => void> | null = null;
  private unsubscribeUiSettings: Promise<() => void> | null = null;
  private toastTimer: ReturnType<typeof setTimeout> | null = null;
  private samplingMetrics = false;
  private urlThemeOverride: ThemeMode | null = null;
  private urlLangOverride: UiLocale | null = null;

  devices = $derived(this.envelope?.Devices ?? null);
  hostError = $derived(
    this.hostErrorRaw ? hostError(this.hostErrorRaw.code, this.hostErrorRaw.message) : null
  );
  metricsError = $derived(
    this.metricsErrorRaw ? hostError(null, this.metricsErrorRaw) : null
  );
  connected = $derived(this.envelope !== null && this.hostErrorRaw === null);
  observedText = $derived(
    this.envelope ? formatObserved(this.envelope.ObservedAt) : "--:--:--"
  );

  init(): void {
    if (this.initialized) return;
    this.initialized = true;

    this.applyUrlOverrides();

    const client = getClient();
    this.unsubscribeUiSettings = client
      .onUiSettings((view) => this.applyUiSettings(view, false))
      .catch(() => () => {});
    void this.unsubscribeUiSettings.then(() => this.loadUiSettings());

    this.unsubscribeState = client.onState((next) => this.applyState(next)).catch(() => {
      this.showToast(t("errors.subscribeFailed"), true);
      return () => {};
    });
    // Register before taking the initial snapshot so changes cannot fall in a gap.
    void this.unsubscribeState.then(() => this.bootstrap());
  }

  private applyUrlOverrides(): void {
    if (typeof window === "undefined") return;
    const params = new URLSearchParams(window.location.search);
    const paramTheme = params.get("theme");
    if (paramTheme === "light" || paramTheme === "dark") {
      this.urlThemeOverride = paramTheme;
      this.applyThemeDom(paramTheme);
    }
    const paramLang = params.get("lang");
    if (paramLang === "en" || paramLang === "zh-CN") {
      this.urlLangOverride = paramLang;
      setLocale(paramLang);
    }
  }

  private applyThemeDom(mode: ThemeMode): void {
    this.theme = mode;
    if (typeof document !== "undefined") {
      if (mode === "light") {
        document.documentElement.dataset.theme = "light";
      } else {
        delete document.documentElement.dataset.theme;
      }
    }
  }

  private applyUiSettings(view: UiSettingsView, initial: boolean): void {
    this.languagePref = view.Language;
    this.themePref = view.Theme;

    if (!initial || !this.urlLangOverride) {
      setLocale(view.EffectiveLanguage);
    }
    if (!initial || !this.urlThemeOverride) {
      this.applyThemeDom(view.Theme === "light" ? "light" : "dark");
    }
  }

  async loadUiSettings(): Promise<void> {
    const client = getClient();
    try {
      const view = await client.loadUiSettings();
      this.applyUiSettings(view, true);
    } catch {
      // Missing or unreadable settings silently keep defaults.
    }
  }

  private applyState(next: StateEnvelope): void {
    if (
      !this.envelope ||
      this.envelope.Epoch !== next.Epoch ||
      this.envelope.Sequence <= next.Sequence
    ) {
      this.envelope = next;
      this.hostErrorRaw = null;
    }
  }

  async setTheme(mode: ThemeMode): Promise<void> {
    this.urlThemeOverride = null;
    this.themePref = mode;
    this.applyThemeDom(mode);
    const client = getClient();
    try {
      await client.saveUiSettings({
        Version: 1,
        Language: this.languagePref,
        Theme: mode,
      });
    } catch (err) {
      this.showToast(
        err instanceof Error ? hostError(null, err.message) : t("errors.saveUiSettingsFailed"),
        true
      );
    }
  }

  toggleTheme(): void {
    void this.setTheme(this.theme === "dark" ? "light" : "dark");
  }

  async setLanguage(pref: UiLanguageSetting): Promise<void> {
    this.urlLangOverride = null;
    this.languagePref = pref;
    const immediate: UiLocale =
      pref === "zh-CN" ? "zh-CN" : pref === "en" ? "en" : detectSystemLocale();
    setLocale(immediate);

    const client = getClient();
    try {
      await client.saveUiSettings({
        Version: 1,
        Language: pref,
        Theme: this.themePref,
      });
    } catch (err) {
      this.showToast(
        err instanceof Error ? hostError(null, err.message) : t("errors.saveUiSettingsFailed"),
        true
      );
    }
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
      this.hostErrorRaw = {
        code: null,
        message: err instanceof Error && err.message ? err.message : t("errors.connectFailed"),
      };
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
      this.showToast(
        err instanceof Error ? hostError(null, err.message) : t("errors.loadDeckFailed"),
        true
      );
    }
  }

  async saveDeck(profile: DeckProfile): Promise<void> {
    const client = getClient();
    const prepared = cleanProfile(normalizeLegacyAccents(profile));
    try {
      await client.saveDeck(prepared);
    } catch (err) {
      throw new Error(
        err instanceof Error ? hostError(null, err.message) : t("deck.saveFailed")
      );
    }
    this.deck = prepared;
    if (!prepared.Pages.some((p) => p.Id === this.activePageId)) {
      this.activePageId = prepared.HomePageId;
    }
  }

  async sendCommand(
    type: string,
    resourceId: string | null = null,
    value: number | null = null,
    extra?: SendExtra
  ): Promise<Reply> {
    const client = getClient();
    let reply: Reply;
    try {
      reply = await client.send(type, resourceId, value, extra);
    } catch (err) {
      throw new Error(
        err instanceof Error ? hostError(null, err.message) : t("errors.operationFailed")
      );
    }
    if (!reply.Success) {
      throw new Error(hostError(reply.Code, reply.Message));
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
      this.metricsErrorRaw = snap.Error;
    } catch (err) {
      this.metricsErrorRaw =
        err instanceof Error && err.message ? err.message : t("errors.metricsUnavailable");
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
      this.showToast(t("deck.notLoaded"), true);
      return;
    }
    const base = normalizeLegacyAccents(profile);
    const page =
      base.Pages.find((p) => p.Id === this.activePageId) ??
      base.Pages.find((p) => p.Id === base.HomePageId) ??
      base.Pages[0];
    if (!page) return;

    const cols = columnsOf(base, page);
    const { width, height } = defaultSizeForKind(kind, cols);
    const spot = findSpace(page, cols, width, height);
    if (!spot) {
      this.showToast(t("deck.noSpacePin"), true);
      return;
    }

    const widget: DeckWidget = {
      Id: newUuid(),
      Kind: kind,
      Title: title.trim() || getKindLabel(kind),
      X: spot.X,
      Y: spot.Y,
      Width: width,
      Height: height,
      Target: target,
      Text: kind === "note" ? "" : null,
      Accent: "auto",
    };

    const result = updateWidget(base, page.Id, widget);
    if (result.error || !result.profile) {
      this.showToast(result.error ?? t("deck.pinFailed"), true);
      return;
    }

    try {
      await this.saveDeck(result.profile);
      this.showToast(t("deck.pinned", { title: widget.Title, page: page.Name }));
    } catch (err) {
      this.showToast(
        err instanceof Error ? hostError(null, err.message) : t("deck.pinSaveFailed"),
        true
      );
    }
  }

  async destroy(): Promise<void> {
    this.initialized = false;
    const pendingState = this.unsubscribeState;
    const pendingSettings = this.unsubscribeUiSettings;
    this.unsubscribeState = null;
    this.unsubscribeUiSettings = null;
    if (pendingState) await Promise.resolve((await pendingState)());
    if (pendingSettings) await Promise.resolve((await pendingSettings)());
  }
}

export const appStore = new AppStore();
