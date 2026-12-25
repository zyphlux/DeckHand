<script lang="ts">
  import { listApps, type InstalledApp } from "$lib/api/launcher";
  import { t } from "$lib/i18n/index.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import AppIcon from "./AppIcon.svelte";

  interface Props {
    /** Target currently on the tile, highlighted in the grid. */
    current?: string | null;
    onPick: (app: InstalledApp) => void;
    onClose: () => void;
  }

  let { current = null, onPick, onClose }: Props = $props();

  let apps = $state<InstalledApp[]>([]);
  let loading = $state(true);
  let error = $state("");
  let query = $state("");
  let searchEl = $state<HTMLInputElement | null>(null);
  let gridEl = $state<HTMLDivElement | null>(null);

  const collator = new Intl.Collator(undefined, { sensitivity: "base", numeric: true });

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const list = q
      ? apps.filter(
          (a) => a.Name.toLowerCase().includes(q) || a.Target.toLowerCase().includes(q)
        )
      : apps;
    if (!q) return list;
    // Prefix matches first so typing "ste" puts Steam ahead of "Paint by Stencil".
    return list
      .slice()
      .sort(
        (a, b) =>
          Number(!a.Name.toLowerCase().startsWith(q)) -
            Number(!b.Name.toLowerCase().startsWith(q)) || collator.compare(a.Name, b.Name)
      );
  });

  async function load(refresh: boolean): Promise<void> {
    loading = true;
    error = "";
    try {
      const list = await listApps(refresh);
      apps = list.slice().sort((a, b) => collator.compare(a.Name, b.Name));
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    void load(false);
    queueMicrotask(() => searchEl?.focus());
  });

  function onKeydown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      onClose();
    }
  }

  function onSearchKeydown(e: KeyboardEvent): void {
    if (e.key === "Enter" && filtered.length > 0) {
      e.preventDefault();
      onPick(filtered[0]);
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      gridEl?.querySelector<HTMLButtonElement>(".app-key")?.focus();
    }
  }

  /** Arrow keys move between keys by measuring the rendered grid columns. */
  function onGridKeydown(e: KeyboardEvent): void {
    if (!gridEl || !["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(e.key)) return;
    const keys = Array.from(gridEl.querySelectorAll<HTMLButtonElement>(".app-key"));
    const i = keys.indexOf(document.activeElement as HTMLButtonElement);
    if (i < 0) return;
    const top = keys[0].offsetTop;
    const cols = Math.max(1, keys.findIndex((k) => k.offsetTop !== top));
    const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -cols, ArrowDown: cols }[e.key] ?? 0;
    const next = i + step;
    e.preventDefault();
    if (next < 0 && e.key === "ArrowUp") {
      searchEl?.focus();
    } else if (keys[next]) {
      keys[next].focus();
      keys[next].scrollIntoView({ block: "nearest" });
    }
  }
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
    <button
      type="button"
      class="picker__icon-btn"
      title={t("launcher.refresh")}
      aria-label={t("launcher.refresh")}
      disabled={loading}
      onclick={() => void load(true)}
    >
      <Icon name="refresh" size="sm" />
    </button>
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

  <label class="picker__search">
    <Icon name="search" size="sm" />
    <input
      bind:this={searchEl}
      bind:value={query}
      type="search"
      maxlength="80"
      placeholder={t("launcher.searchPlaceholder")}
      aria-label={t("launcher.searchPlaceholder")}
      onkeydown={onSearchKeydown}
    />
    {#if !loading && !error}
      <span class="picker__count tabular">{filtered.length}</span>
    {/if}
  </label>

  <div class="picker__body">
    {#if loading}
      <p class="picker__status">{t("launcher.loading")}</p>
    {:else if error}
      <div class="picker__status picker__status--error" role="alert">
        <p>{t("launcher.loadFailed", { message: error })}</p>
        <button type="button" class="btn" onclick={() => void load(true)}>
          {t("launcher.retry")}
        </button>
      </div>
    {:else if filtered.length === 0}
      <p class="picker__status">
        {query.trim() ? t("launcher.noMatch", { query: query.trim() }) : t("launcher.empty")}
      </p>
    {:else}
      <!-- Arrow keys bubble up from the key buttons; the group only delegates. -->
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <div
        bind:this={gridEl}
        class="app-grid"
        role="group"
        aria-label={t("launcher.pickerTitle")}
        onkeydown={onGridKeydown}
      >
        {#each filtered as app (app.Target)}
          <button
            type="button"
            class={["app-key", { "is-current": app.Target === current }]}
            title={app.Name}
            onclick={() => onPick(app)}
          >
            <AppIcon target={app.Target} size={36} lazy fallback="launch" />
            <span class="app-key__name">{app.Name}</span>
          </button>
        {/each}
      </div>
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

  .picker__search {
    margin: 0 14px 12px;
    height: var(--touch-min);
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    background: var(--bg-inset);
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
