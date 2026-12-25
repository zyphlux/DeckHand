<script lang="ts">
  import type { DeckPage } from "$lib/api/types";
  import { t } from "$lib/i18n/index.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    pages: DeckPage[];
    activePageId: string;
    homePageId: string;
    editing: boolean;
    dotsOnly?: boolean;
    onSelectPage: (id: string, dir: "next" | "prev" | null) => void;
    onAddPage?: () => void;
    onOpenPageSettings?: () => void;
  }

  let {
    pages,
    activePageId,
    homePageId,
    editing,
    dotsOnly = false,
    onSelectPage,
    onAddPage,
    onOpenPageSettings,
  }: Props = $props();

  const currentIndex = $derived(pages.findIndex((p) => p.Id === activePageId));
  const pageItems = $derived(
    pages.map((page) => ({
      page,
      active: page.Id === activePageId,
      isHome: page.Id === homePageId,
    }))
  );

  function selectById(nextId: string): void {
    if (nextId === activePageId) return;
    const oldIdx = currentIndex;
    const newIdx = pages.findIndex((p) => p.Id === nextId);
    const dir = oldIdx >= 0 && newIdx >= 0 ? (newIdx > oldIdx ? "next" : "prev") : null;
    onSelectPage(nextId, dir);
  }
</script>

<div class={["page-strip", { "is-dots-only": dotsOnly }]}>
  <nav class="page-tabs" aria-label={t("header.pagesAria")}>
    {#each pageItems as { page, active, isHome } (page.Id)}
      <button
        type="button"
        class={["page-tab", { "is-active": active }]}
        aria-pressed={active}
        aria-label={isHome ? t("header.homeSuffix", { name: page.Name }) : page.Name}
        title={isHome ? t("header.homeSuffix", { name: page.Name }) : page.Name}
        onclick={() => selectById(page.Id)}
      >
        <span class="page-tab__dot" aria-hidden="true"></span>
        <span class="page-tab__name">{page.Name}</span>
      </button>
    {/each}
  </nav>

  {#if editing}
    <button
      type="button"
      class="header-icon-btn"
      title={t("header.newPage")}
      aria-label={t("header.newPage")}
      onclick={() => onAddPage?.()}
    >
      <Icon name="plus" size="sm" />
    </button>

    <button
      type="button"
      class="header-icon-btn"
      title={t("header.pageSettingsOrder")}
      aria-label={t("header.pageSettingsOrder")}
      onclick={() => onOpenPageSettings?.()}
    >
      <Icon name="settings" size="sm" />
    </button>
  {/if}
</div>

<style>
  .page-strip {
    display: flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
    flex: 1 1 auto;
  }

  .page-tabs {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    max-width: 100%;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .page-tabs::-webkit-scrollbar {
    display: none;
  }

  .page-tab {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 30px;
    padding: 0 10px;
    border-radius: 6px;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-muted);
    background: transparent;
    white-space: nowrap;
    flex-shrink: 0;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap),
      width var(--dur-state) var(--ease-snap);
  }

  .page-tab:hover {
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .page-tab.is-active {
    background: var(--bg-raised);
    color: var(--text-primary);
  }

  .page-tab__dot {
    display: none;
    width: 7px;
    height: 7px;
    border-radius: 999px;
    background: var(--text-muted);
    opacity: 0.55;
    transition:
      width var(--dur-state) var(--ease-snap),
      background-color var(--dur-state) var(--ease-snap),
      opacity var(--dur-state) var(--ease-snap);
  }

  .page-tab.is-active .page-tab__dot {
    width: 18px;
    background: var(--accent);
    opacity: 1;
  }

  .header-icon-btn {
    width: 30px;
    height: 30px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
    flex-shrink: 0;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .header-icon-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  /* Icon-only dots when explicitly requested (flyout) or narrow viewport */
  .page-strip.is-dots-only .page-tab {
    padding: 0 6px;
    min-width: 24px;
    background: transparent;
  }

  .page-strip.is-dots-only .page-tab:hover {
    background: var(--bg-hover);
  }

  .page-strip.is-dots-only .page-tab__dot {
    display: block;
  }

  .page-strip.is-dots-only .page-tab__name {
    display: none;
  }

  @media (max-width: 440px) {
    .page-tab {
      padding: 0 6px;
      min-width: 24px;
      background: transparent;
    }

    .page-tab.is-active {
      background: transparent;
    }

    .page-tab:hover {
      background: var(--bg-hover);
    }

    .page-tab__dot {
      display: block;
    }

    .page-tab__name {
      display: none;
    }
  }
</style>
