<script lang="ts">
  import {
    listApps,
    listSystemTools,
    type InstalledApp,
    type PickerTab,
  } from "$lib/api/launcher";
  import { t, type MessageKey } from "$lib/i18n/index.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import {
    SETTINGS_GROUPS,
    TOOL_META,
    localName,
    settingsPageFor,
    toolFor,
  } from "$lib/launcher/system-targets";
  import AppIcon from "./AppIcon.svelte";

  interface Props {
    /** Target currently on the tile, highlighted and used to pick the first tab. */
    current?: string | null;
    initialTab?: PickerTab | null;
    onPick: (choice: InstalledApp) => void;
    onClose: () => void;
  }

  let { current = null, initialTab = null, onPick, onClose }: Props = $props();

  interface Entry {
    name: string;
    target: string;
    /** Glyph shown when there is no shell icon (or always, for settings pages). */
    glyph: string;
    shellIcon: boolean;
    /** Extra search text, e.g. the other locale's name. */
    keywords: string;
  }
  interface Section {
    title: string | null;
    entries: Entry[];
  }

  const TABS: { key: PickerTab; labelKey: MessageKey; icon: string }[] = [
    { key: "apps", labelKey: "launcher.tabApps", icon: "gamepad" },
    { key: "settings", labelKey: "launcher.tabSettings", icon: "settings" },
    { key: "tools", labelKey: "launcher.tabTools", icon: "terminal" },
  ];

  function tabFor(target: string | null): PickerTab {
    if (target && settingsPageFor(target)) return "settings";
    if (target && toolFor(target)) return "tools";
    return "apps";
  }

  // svelte-ignore state_referenced_locally
  let tab = $state<PickerTab>(initialTab ?? tabFor(current));
  let apps = $state<Entry[]>([]);
  let tools = $state<Entry[]>([]);
  let loading = $state(false);
  let error = $state("");
  let query = $state("");
  let searchEl = $state<HTMLInputElement | null>(null);
  let bodyEl = $state<HTMLDivElement | null>(null);

  const collator = new Intl.Collator(undefined, { sensitivity: "base", numeric: true });

  const settingsSections = $derived<Section[]>(
    SETTINGS_GROUPS.map((g) => ({
      title: localName(g.names),
      entries: g.pages.map((page) => ({
        name: localName(page.names),
        target: page.uri,
        glyph: page.icon,
        shellIcon: false,
        keywords: `${page.names.zh} ${page.names.en} ${page.uri} ${g.names.zh} ${g.names.en}`,
      })),
    }))
  );

  function matches(e: Entry, q: string): boolean {
    return (
      e.name.toLowerCase().includes(q) ||
      e.target.toLowerCase().includes(q) ||
      e.keywords.toLowerCase().includes(q)
    );
  }

  /** Prefix matches first so typing "ste" puts Steam ahead of "Paint by Stencil". */
  function rank(list: Entry[], q: string): Entry[] {
    return list
      .filter((e) => matches(e, q))
      .sort(
        (a, b) =>
          Number(!a.name.toLowerCase().startsWith(q)) -
            Number(!b.name.toLowerCase().startsWith(q)) || collator.compare(a.name, b.name)
      );
  }

  const sections = $derived.by<Section[]>(() => {
    const q = query.trim().toLowerCase();
    if (tab === "settings") {
      if (!q) return settingsSections;
      // A search flattens the groups: one ranked list reads better than many tiny ones.
      return [{ title: null, entries: rank(settingsSections.flatMap((s) => s.entries), q) }];
    }
    const list = tab === "apps" ? apps : tools;
    return [{ title: null, entries: q ? rank(list, q) : list }];
  });
  const flat = $derived(sections.flatMap((s) => s.entries));

  async function loadApps(refresh: boolean): Promise<void> {
    loading = true;
    error = "";
    try {
      const list = await listApps(refresh);
      apps = list
        .map((a) => ({ name: a.Name, target: a.Target, glyph: "launch", shellIcon: true, keywords: "" }))
        .sort((a, b) => collator.compare(a.name, b.name));
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    } finally {
      loading = false;
    }
  }

  async function loadTools(): Promise<void> {
    loading = true;
    error = "";
    try {
      const list = await listSystemTools();
      tools = list.flatMap((tool) => {
        const meta = TOOL_META[tool.Key];
        return meta
          ? [
              {
                name: localName(meta.names),
                target: tool.Target,
                glyph: meta.icon,
                shellIcon: true,
                keywords: `${meta.names.zh} ${meta.names.en} ${tool.Key}`,
              },
            ]
          : [];
      });
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    if (tab === "apps" && apps.length === 0) void loadApps(false);
    else if (tab === "tools" && tools.length === 0) void loadTools();
    else error = "";
  });

  $effect(() => {
    queueMicrotask(() => searchEl?.focus());
  });

  function selectTab(next: PickerTab): void {
    tab = next;
    query = "";
    bodyEl?.scrollTo({ top: 0 });
    searchEl?.focus();
  }

  function pick(e: Entry): void {
    onPick({ Name: e.name, Target: e.target });
  }

  function retry(): void {
    if (tab === "apps") void loadApps(true);
    else void loadTools();
  }

  function onKeydown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      onClose();
    }
  }

  function onSearchKeydown(e: KeyboardEvent): void {
    if (e.key === "Enter" && flat.length > 0) {
      e.preventDefault();
      pick(flat[0]);
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      bodyEl?.querySelector<HTMLButtonElement>(".app-key")?.focus();
    }
  }

  function onTabKeydown(e: KeyboardEvent): void {
    if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
    e.preventDefault();
    const i = TABS.findIndex((x) => x.key === tab);
    const next = TABS[(i + (e.key === "ArrowRight" ? 1 : TABS.length - 1)) % TABS.length];
    selectTab(next.key);
  }

  /**
   * Arrow keys move between keys. Up/Down step by the rendered column count inside a
   * section and fall through to the neighbouring section at its edges.
   */
  function onBodyKeydown(e: KeyboardEvent): void {
    if (!bodyEl || !["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(e.key)) return;
    const keys = Array.from(bodyEl.querySelectorAll<HTMLButtonElement>(".app-key"));
    const current = document.activeElement as HTMLButtonElement;
    const i = keys.indexOf(current);
    if (i < 0) return;
    e.preventDefault();
    let next = i;
    if (e.key === "ArrowLeft") next = i - 1;
    else if (e.key === "ArrowRight") next = i + 1;
    else {
      const grid = current.parentElement;
      const peers = Array.from(grid?.querySelectorAll<HTMLButtonElement>(".app-key") ?? []);
      const top = peers[0]?.offsetTop ?? 0;
      const found = peers.findIndex((k) => k.offsetTop !== top);
      const cols = found > 0 ? found : peers.length;
      const j = peers.indexOf(current) + (e.key === "ArrowDown" ? cols : -cols);
      if (peers[j]) next = keys.indexOf(peers[j]);
      else if (e.key === "ArrowDown") next = keys.indexOf(peers[peers.length - 1]) + 1;
      else next = keys.indexOf(peers[0]) - 1;
    }
    if (next < 0) {
      searchEl?.focus();
    } else if (keys[next]) {
      keys[next].focus();
      keys[next].scrollIntoView({ block: "nearest" });
    }
  }

  const searchKey = $derived<MessageKey>(
    tab === "apps"
      ? "launcher.searchPlaceholder"
      : tab === "settings"
        ? "launcher.searchSettings"
        : "launcher.searchTools"
  );
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="picker-backdrop" onclick={onClose} onkeydown={onKeydown}></div>
<div
  class="picker"
  role="dialog"
  aria-modal="true"
  aria-label={t("launcher.pickerTitle")}
  tabindex="-1"
  onkeydown={onKeydown}
>
  <header class="picker__head">
    <h2 class="picker__title">{t("launcher.pickerTitle")}</h2>
    {#if tab === "apps"}
      <button
        type="button"
        class="picker__icon-btn"
        title={t("launcher.refresh")}
        aria-label={t("launcher.refresh")}
        disabled={loading}
        onclick={() => void loadApps(true)}
      >
        <Icon name="refresh" size="sm" />
      </button>
    {/if}
    <button
      type="button"
      class="picker__icon-btn"
      title={t("common.close")}
      aria-label={t("common.close")}
      onclick={onClose}
    >
      <Icon name="close" size="sm" />
    </button>
  </header>

  <div class="picker__tabs" role="tablist" aria-label={t("launcher.pickerTitle")}>
    {#each TABS as item (item.key)}
      <button
        type="button"
        role="tab"
        class={["picker__tab", { "is-active": tab === item.key }]}
        aria-selected={tab === item.key}
        tabindex={tab === item.key ? 0 : -1}
        onclick={() => selectTab(item.key)}
        onkeydown={onTabKeydown}
      >
        <Icon name={item.icon} size="sm" />
        <span>{t(item.labelKey)}</span>
      </button>
    {/each}
  </div>

  <label class="picker__search">
    <Icon name="search" size="sm" />
    <input
      bind:this={searchEl}
      bind:value={query}
      type="search"
      maxlength="80"
      placeholder={t(searchKey)}
      aria-label={t(searchKey)}
      onkeydown={onSearchKeydown}
    />
    {#if !loading && !error}
      <span class="picker__count tabular">{flat.length}</span>
    {/if}
  </label>

  <!-- Arrow keys bubble up from the key buttons; the body only delegates. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div bind:this={bodyEl} class="picker__body" role="tabpanel" tabindex="-1" onkeydown={onBodyKeydown}>
    {#if loading}
      <p class="picker__status">{tab === "apps" ? t("launcher.loading") : t("launcher.loadingTools")}</p>
    {:else if error}
      <div class="picker__status picker__status--error" role="alert">
        <p>{t("launcher.loadFailed", { message: error })}</p>
        <button type="button" class="btn" onclick={retry}>{t("launcher.retry")}</button>
      </div>
    {:else if flat.length === 0}
      <p class="picker__status">
        {query.trim() ? t("launcher.noMatch", { query: query.trim() }) : t("launcher.empty")}
      </p>
    {:else}
      {#each sections as section, si (section.title ?? si)}
        {#if section.title}
          <h3 class="picker__section">{section.title}</h3>
        {/if}
        <div class={["app-grid", { "app-grid--compact": tab === "settings" }]}>
          {#each section.entries as entry (entry.target)}
            <button
              type="button"
              class={[
                "app-key",
                { "app-key--row": tab === "settings", "is-current": entry.target === current },
              ]}
              title={entry.shellIcon ? entry.name : `${entry.name}\n${entry.target}`}
              onclick={() => pick(entry)}
            >
              {#if entry.shellIcon}
                <AppIcon target={entry.target} size={36} lazy fallback={entry.glyph} />
              {:else}
                <span class="app-key__glyph"><Icon name={entry.glyph} size="md" /></span>
              {/if}
              <span class="app-key__name">{entry.name}</span>
            </button>
          {/each}
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .picker-backdrop {
    position: fixed;
    inset: 0;
    z-index: 60;
    background: rgba(6, 8, 10, 0.55);
  }

  .picker {
    position: fixed;
    z-index: 61;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: min(760px, calc(100vw - 32px));
    height: min(620px, calc(100vh - 48px));
    display: flex;
    flex-direction: column;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-panel);
    box-shadow:
      inset 0 1px 0 var(--edge-highlight),
      0 24px 64px rgba(0, 0, 0, 0.45);
    outline: none;
    overflow: hidden;
  }

  .picker__head {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 14px 14px 10px 18px;
  }

  .picker__title {
    flex: 1;
    margin: 0;
    font-size: var(--type-heading);
    font-weight: 600;
    color: var(--text-primary);
  }

  .picker__icon-btn {
    width: 32px;
    height: 32px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
  }

  .picker__icon-btn:hover:not(:disabled) {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .picker__icon-btn:disabled {
    opacity: 0.45;
  }

  .picker__tabs {
    display: flex;
    gap: 4px;
    padding: 0 14px 10px;
  }

  .picker__tab {
    height: 34px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 0 12px;
    border-radius: 8px;
    font-size: var(--type-body);
    font-weight: 500;
    color: var(--text-secondary);
  }

  .picker__tab:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .picker__tab.is-active {
    background: var(--bg-raised);
    color: var(--text-primary);
    box-shadow:
      inset 0 1px 0 var(--key-highlight),
      inset 0 -2px 0 var(--accent);
  }

  .picker__tab:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .picker__body:focus {
    outline: none;
  }

  .picker__section {
    margin: 16px 2px 0;
    font-size: var(--type-caption);
    font-weight: 600;
    color: var(--text-secondary);
  }

  .app-grid--compact {
    grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
  }

  /* Settings pages are words, not logos: a short horizontal key reads faster. */
  .app-key--row {
    min-height: 48px;
    flex-direction: row;
    justify-content: flex-start;
    gap: 10px;
    padding: 8px 12px;
    text-align: left;
  }

  .app-key__glyph {
    width: 28px;
    height: 28px;
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 6px;
    background: var(--bg-inset);
    color: var(--accent);
  }

  .picker__search {
    margin: 0 14px 12px;
    height: var(--touch-min);
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    background: var(--bg-nested);
    border: 1px solid var(--border-subtle);
    border-radius: 8px;
    color: var(--text-muted);
    box-shadow: var(--fader-well-shadow);
  }

  .picker__search:focus-within {
    border-color: var(--accent);
  }

  .picker__search input {
    flex: 1;
    min-width: 0;
    height: 100%;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--text-primary);
    font: inherit;
    font-size: var(--type-body);
  }

  .picker__count {
    font-family: var(--font-display);
    font-size: var(--type-caption);
    color: var(--text-muted);
  }

  .picker__body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 2px 14px 14px;
    border-top: 1px solid var(--border-subtle);
    background: var(--bg-canvas);
  }

  .picker__status {
    margin: 48px auto;
    max-width: 44ch;
    text-align: center;
    font-size: var(--type-body);
    color: var(--text-muted);
    line-height: 1.5;
  }

  .picker__status--error {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    color: var(--danger);
  }

  .picker__status--error p {
    margin: 0;
  }

  .app-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
    gap: 8px;
    padding-top: 12px;
  }

  /* Each app is a console key: raised cap, machined top edge, darker lip. */
  .app-key {
    min-height: 96px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 12px 8px 10px;
    background: var(--bg-tile-button);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-tile);
    box-shadow:
      inset 0 1px 0 var(--key-highlight),
      0 2px 0 var(--key-lip);
    color: var(--text-secondary);
    text-align: center;
  }

  .app-key:hover {
    background: var(--bg-tile-button-hover);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .app-key:active {
    transform: translateY(1px);
    box-shadow:
      inset 0 1px 0 var(--key-highlight),
      0 1px 0 var(--key-lip);
  }

  .app-key:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .app-key.is-current {
    border-color: var(--accent);
    background: var(--accent-tint);
    color: var(--text-primary);
  }

  .app-key__name {
    width: 100%;
    font-size: var(--type-caption);
    line-height: 1.3;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    overflow-wrap: anywhere;
  }

  @media (max-width: 559px) {
    .picker {
      top: auto;
      bottom: 0;
      transform: translateX(-50%);
      width: 100vw;
      height: calc(100vh - 32px);
      border-radius: var(--radius-panel) var(--radius-panel) 0 0;
    }

    .app-grid {
      grid-template-columns: repeat(auto-fill, minmax(88px, 1fr));
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .app-key:active {
      transform: none;
    }
  }
</style>
