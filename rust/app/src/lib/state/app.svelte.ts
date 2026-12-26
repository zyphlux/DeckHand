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
  columnsOf,
  defaultSizeForKind,
  findSpace,
  getKindLabel,
  newUuid,
  updateWidget,
} from "$lib/deck/rules";
import { DeckSession } from "$lib/deck/session.svelte";
import {
  detectSystemLocale,
  displayPageName,
  formatTimeLong,
  hostError,
  setLocale,
  t,
} from "$lib/i18n/index.svelte";

export type ThemeMode = "dark" | "light";
export type MainView = "control" | "devices" | "automate" | "settings";

export interface ToastAction {
  label: string;
  onClick: () => void;
}

export interface ToastOptions {
  isError?: boolean;
  durationMs?: number;
  action?: ToastAction | null;
}

export const MAIN_VIEWS: readonly MainView[] = [
  "control",
  "devices",
  "automate",
  "settings",
] as const;

const LAST_VIEW_STORAGE_KEY = "deckhand.last-view";
const LAST_PAGE_STORAGE_KEY = "deckhand.last-page";

export function parseViewTarget(
  raw: string | null | undefined
): { view: MainView; section: string | null } | null {
  if (!raw) return null;
  const trimmed = raw.trim().toLowerCase();
  if (!trimmed) return null;
  const [head, ...rest] = trimmed.split("/");
  const section = rest.length > 0 && rest[0].length > 0 ? rest[0] : null;
  if (head === "control" || head === "devices" || head === "automate" || head === "settings") {
    return { view: head, section };
  }
  if (head === "studio") {
    if (section === "scenes" || section === "actions") {
      return { view: "automate", section };
    }
    if (section === "phones") {
      return { view: "devices", section: "bluetooth" };
    }
    return { view: "devices", section };
  }
  return null;
}

function readStorage(key: string): string | null {
  if (typeof window === "undefined") return null;
  try {
    return window.localStorage.getItem(key);
  } catch {
    return null;
  }
}

function writeStorage(key: string, value: string): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(key, value);
  } catch {
    // Ignore storage errors in restricted contexts.
  }
}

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
  activePageId = $state<string>("");
  activeView = $state<MainView>("control");
  activeSection = $state<string | null>(null);
  navigationSeq = $state<number>(0);
  pendingEditTarget = $state<string | null>(null);
  metrics = $state<MetricsSnapshot | null>(null);
  private metricsErrorRaw = $state<string | null>(null);
  loading = $state<boolean>(true);
  private hostErrorRaw = $state<{ code: string | null; message: string } | null>(null);
  toastMessage = $state<string>("");
  toastError = $state<boolean>(false);
  toastVisible = $state<boolean>(false);
  toastAction = $state<ToastAction | null>(null);

  readonly deckSession: DeckSession;

  private initialized = $state<boolean>(false);
  private unsubscribeState: Promise<() => void> | null = null;
  private unsubscribeUiSettings: Promise<() => void> | null = null;
  private unsubscribeNavigate: Promise<() => void> | null = null;
  private toastTimer: ReturnType<typeof setTimeout> | null = null;
  private samplingMetrics = false;
  private urlThemeOverride: ThemeMode | null = null;
  private urlLangOverride: UiLocale | null = null;

  constructor() {
    this.deckSession = new DeckSession(
      async (profile) => {
        const client = getClient();
        try {
          await client.saveDeck(profile);
        } catch (err) {
          throw new Error(
            err instanceof Error ? hostError(null, err.message) : t("deck.saveFailed")
          );
        }
      },
      {
        onProfileChange: (profile) => {
          if (this.activePageId && !profile.Pages.some((p) => p.Id === this.activePageId)) {
            this.setActivePage(profile.HomePageId);
          }
        },
        onSaveError: (message, retry) => {
          this.showToast(t("deck.unsavedError", { message }), {
            isError: true,
            durationMs: 6000,
            action: {
              label: t("common.retry"),
              onClick: retry,
            },
          });
        },
      }
    );
    this.applyUrlOverrides();
    this.initNavigationState();
  }

  get deck(): DeckProfile | null {
    return this.deckSession.shown;
  }

  get isInitialized(): boolean {
    return this.initialized;
  }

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
    this.initNavigationState();

    const client = getClient();
    this.unsubscribeUiSettings = client
      .onUiSettings((view) => this.applyUiSettings(view, false))
      .catch(() => () => {});
    void this.unsubscribeUiSettings.then(() => this.loadUiSettings());

    this.unsubscribeNavigate = client
      .onNavigate((rawView) => this.navigateBySpec(rawView))
      .catch(() => () => {});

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

  private initNavigationState(): void {
    if (typeof window === "undefined") return;
    const params = new URLSearchParams(window.location.search);
    const editParam = params.get("edit");
    if (params.has("edit") && editParam !== "0") {
      this.activeView = "control";
      this.activeSection = null;
      writeStorage(LAST_VIEW_STORAGE_KEY, "control");
      return;
    }
    const fromQuery = parseViewTarget(params.get("view"));
    if (fromQuery) {
      this.activeView = fromQuery.view;
      this.activeSection = fromQuery.section;
      writeStorage(LAST_VIEW_STORAGE_KEY, fromQuery.view);
      return;
    }
    const stored = parseViewTarget(readStorage(LAST_VIEW_STORAGE_KEY));
    if (stored) {
      this.activeView = stored.view;
      this.activeSection = null;
    }
  }

  navigate(view: MainView, section: string | null = null): void {
    this.activeView = view;
    this.activeSection = section;
    this.navigationSeq += 1;
    writeStorage(LAST_VIEW_STORAGE_KEY, view);
  }

  navigateBySpec(raw: string): void {
    const parsed = parseViewTarget(raw);
    if (!parsed) return;
    this.navigate(parsed.view, parsed.section);
  }

  openControlEdit(target: string): void {
    this.pendingEditTarget = target;
    this.navigate("control", null);
  }

  consumeInAppEditTarget(): string | null {
    const target = this.pendingEditTarget;
    this.pendingEditTarget = null;
    return target;
  }

  setActivePage(pageId: string): void {
    this.activePageId = pageId;
    if (pageId) {
      writeStorage(LAST_PAGE_STORAGE_KEY, pageId);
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

  showToast(message: string, optionsOrError: boolean | ToastOptions = false): void {
    const opts: ToastOptions =
      typeof optionsOrError === "boolean" ? { isError: optionsOrError } : optionsOrError;
    this.toastMessage = message;
    this.toastError = Boolean(opts.isError);
    this.toastAction = opts.action ?? null;
    this.toastVisible = true;
    if (this.toastTimer !== null) {
      clearTimeout(this.toastTimer);
    }
    const duration = opts.durationMs ?? (opts.action ? 6000 : 2400);
    this.toastTimer = setTimeout(() => {
      this.dismissToast();
    }, duration);
  }

  dismissToast(): void {
    if (this.toastTimer !== null) {
      clearTimeout(this.toastTimer);
      this.toastTimer = null;
    }
    this.toastVisible = false;
    this.toastAction = null;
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
      this.deckSession.load(profile);
      if (!this.activePageId || !profile.Pages.some((p) => p.Id === this.activePageId)) {
        const storedPage = readStorage(LAST_PAGE_STORAGE_KEY);
        if (storedPage && profile.Pages.some((p) => p.Id === storedPage)) {
          this.activePageId = storedPage;
        } else {
          this.activePageId = profile.HomePageId;
        }
      }
    } catch (err) {
      this.showToast(
        err instanceof Error ? hostError(null, err.message) : t("errors.loadDeckFailed"),
        true
      );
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
    if (reply.State) this.applyState(reply.State);
    if (!reply.Success) {
      throw Object.assign(new Error(hostError(reply.Code, reply.Message)), {
        code: reply.Code, value: reply.Value, detail: reply.Message,
      });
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

  /** Pin a control onto the currently visible deck page (or home page). */
  async pinToDeck(kind: string, target: string | null, displayTitle: string): Promise<void> {
    if (!this.deck) {
      await this.loadDeck();
    }
    const profile = this.deck;
    if (!profile) {
      this.showToast(t("deck.notLoaded"), true);
      return;
    }

    let pinnedPageName = "";
    const res = this.deckSession.apply(t("deck.opPin"), (base) => {
      const page =
        base.Pages.find((p) => p.Id === this.activePageId) ??
        base.Pages.find((p) => p.Id === base.HomePageId) ??
        base.Pages[0];
      if (!page) {
        throw new Error(t("validation.missingPage"));
      }
      const cols = columnsOf(base, page);
      const { width, height } = defaultSizeForKind(kind, cols);
      const spot = findSpace(page, cols, width, height);
      if (!spot) {
        throw new Error(t("deck.noSpacePin"));
      }

      const widget: DeckWidget = {
        Id: newUuid(),
        Kind: kind,
        Title: "",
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
        throw new Error(result.error ?? t("deck.pinFailed"));
      }
      pinnedPageName = page.Name;
      return result.profile;
    });

    if (!res.ok) {
      this.showToast(res.error || t("deck.pinFailed"), true);
      return;
    }

    this.showToast(
      t("deck.pinned", {
        title: displayTitle.trim() || getKindLabel(kind),
        page: displayPageName(pinnedPageName),
      })
    );
  }

  async destroy(): Promise<void> {
    this.initialized = false;
    const pendingState = this.unsubscribeState;
    const pendingSettings = this.unsubscribeUiSettings;
    const pendingNav = this.unsubscribeNavigate;
    this.unsubscribeState = null;
    this.unsubscribeUiSettings = null;
    this.unsubscribeNavigate = null;
    if (pendingState) await Promise.resolve((await pendingState)());
    if (pendingSettings) await Promise.resolve((await pendingSettings)());
    if (pendingNav) await Promise.resolve((await pendingNav)());
  }
}

export const appStore = new AppStore();
