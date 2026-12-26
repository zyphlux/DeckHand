<script lang="ts">
  import type { DeckPage } from "$lib/api/types";
  import { displayPageName, t } from "$lib/i18n/index.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    pages: DeckPage[];
    activePageId: string;
    homePageId: string;
    flyoutPageId?: string | null;
    dotsOnly?: boolean;
    onSelectPage: (id: string, dir: "next" | "prev" | null) => void;
    onAddPage?: () => void;
    onPageContextMenu?: (page: DeckPage, x: number, y: number) => void;
  }

  let {
    pages,
    activePageId,
    homePageId,
    flyoutPageId = null,
    dotsOnly = false,
    onSelectPage,
    onAddPage,
    onPageContextMenu,
  }: Props = $props();

  const LONG_PRESS_MS = 500;
  let longPressTimer: ReturnType<typeof setTimeout> | null = null;
  let longPressStart = { x: 0, y: 0 };
  let suppressClick = false;

  $effect(() => {
    return () => {
      if (longPressTimer !== null) {
        clearTimeout(longPressTimer);
        longPressTimer = null;
      }
    };
  });

  const currentIndex = $derived(pages.findIndex((p) => p.Id === activePageId));
  const pageItems = $derived(
    pages.map((page) => {
      const label = displayPageName(page.Name);
      const isHome = page.Id === homePageId;
      const isFlyout = Boolean(flyoutPageId && page.Id === flyoutPageId);
      const accessibleLabel =
        isHome && isFlyout
          ? t("header.homeTraySuffix", { name: label })
          : isHome
            ? t("header.homeSuffix", { name: label })
            : isFlyout
              ? t("header.traySuffix", { name: label })
              : label;
      return {
        page,
        label,
        accessibleLabel,
        active: page.Id === activePageId,
        isHome,
        isFlyout,
      };
    })
  );

  function cancelLongPress(): void {
    if (longPressTimer !== null) {
      clearTimeout(longPressTimer);
      longPressTimer = null;
    }
  }

  function selectById(nextId: string): void {
    if (suppressClick) {
      suppressClick = false;
      return;
    }
    if (nextId === activePageId) return;
    const oldIdx = currentIndex;
    const newIdx = pages.findIndex((p) => p.Id === nextId);
    const dir = oldIdx >= 0 && newIdx >= 0 ? (newIdx > oldIdx ? "next" : "prev") : null;
    onSelectPage(nextId, dir);
  }

  function handleTabContextMenu(page: DeckPage, e: MouseEvent): void {
    if (!onPageContextMenu) return;
    e.preventDefault();
    e.stopPropagation();
    cancelLongPress();
    onPageContextMenu(page, e.clientX, e.clientY);
  }

  function handleTabPointerDown(page: DeckPage, e: PointerEvent): void {
    if (!onPageContextMenu || e.button !== 0) return;
    cancelLongPress();
    longPressStart = { x: e.clientX, y: e.clientY };
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const cx = rect.left;
    const cy = rect.bottom + 4;
    longPressTimer = setTimeout(() => {
      longPressTimer = null;
      suppressClick = true;
      onPageContextMenu(page, cx, cy);
    }, LONG_PRESS_MS);
  }

  function handleTabPointerMove(e: PointerEvent): void {
    if (longPressTimer === null) return;
    if (
      Math.abs(e.clientX - longPressStart.x) > 8 ||
      Math.abs(e.clientY - longPressStart.y) > 8
    ) {
      cancelLongPress();
    }
  }

  function handleOpenMenuButton(page: DeckPage, e: MouseEvent): void {
    if (!onPageContextMenu) return;
    e.stopPropagation();
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    onPageContextMenu(page, rect.left, rect.bottom + 4);
  }
</script>

<div class={["page-strip", { "is-dots-only": dotsOnly }]}>
  <nav class="page-tabs" aria-label={t("header.pagesAria")}>
    {#each pageItems as { page, label, accessibleLabel, active, isHome, isFlyout } (page.Id)}
      <div class={["page-tab-wrap", { "is-active": active }]}>
        <button
          type="button"
          class={["page-tab", { "is-active": active }]}
          aria-pressed={active}
          aria-label={accessibleLabel}
          title={accessibleLabel}
          onclick={() => selectById(page.Id)}
          oncontextmenu={(e) => handleTabContextMenu(page, e)}
          onpointerdown={(e) => handleTabPointerDown(page, e)}
          onpointermove={handleTabPointerMove}
          onpointerup={cancelLongPress}
          onpointercancel={cancelLongPress}
        >
          <span class="page-tab__dot" aria-hidden="true"></span>
          {#if isHome}
            <span class="page-tab__badge page-tab__badge--home" aria-hidden="true">
              <Icon name="home" size="xs" />
            </span>
          {/if}
          {#if isFlyout}
            <span class="page-tab__badge page-tab__badge--tray" aria-hidden="true">
              <Icon name="flyout" size="xs" />
            </span>
          {/if}
          <span class="page-tab__name">{label}</span>
        </button>

        {#if active && onPageContextMenu}
          <button
            type="button"
            class="page-tab__menu-btn"
            title={t("pageMenu.openMenu", { name: label })}
            aria-label={t("pageMenu.openMenu", { name: label })}
            aria-haspopup="menu"
            onclick={(e) => handleOpenMenuButton(page, e)}
          >
            <Icon name="more" size="xs" />
          </button>
        {/if}
      </div>
    {/each}
  </nav>

  {#if onAddPage}
    <button
      type="button"
      class="header-icon-btn"
      title={t("header.newPage")}
      aria-label={t("header.newPage")}
      disabled={pages.length >= 15}
      onclick={() => onAddPage()}
    >
      <Icon name="plus" size="sm" />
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

  .page-tab-wrap {
    display: inline-flex;
    align-items: center;
    border-radius: 6px;
    flex-shrink: 0;
    transition: background-color var(--dur-state) var(--ease-snap);
  }

  .page-tab-wrap.is-active {
    background: var(--bg-raised);
  }

  .page-tab {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    height: 30px;
    padding: 0 9px;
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

  .page-tab-wrap.is-active .page-tab {
    padding-right: 4px;
    color: var(--text-primary);
  }

  .page-tab:hover {
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .page-tab-wrap.is-active .page-tab:hover {
    background: transparent;
  }

  .page-tab__badge {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    opacity: 0.72;
    flex-shrink: 0;
  }

  .page-tab__badge--home {
    color: var(--accent);
  }

  .page-tab__badge--tray {
    color: var(--violet);
  }

  .page-tab.is-active .page-tab__badge {
    opacity: 1;
  }

  .page-tab__menu-btn {
    width: 24px;
    height: 24px;
    margin-right: 3px;
    border-radius: 4px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    flex-shrink: 0;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .page-tab__menu-btn:hover {
    background: var(--bg-hover);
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

  .header-icon-btn:hover:not(:disabled) {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .header-icon-btn:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }

  .page-strip.is-dots-only .page-tab-wrap.is-active {
    background: var(--bg-raised);
  }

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

  .page-strip.is-dots-only .page-tab__name,
  .page-strip.is-dots-only .page-tab__badge {
    display: none;
  }

  @media (max-width: 440px) {
    .page-tab-wrap.is-active {
      background: var(--bg-raised);
    }

    .page-tab {
      padding: 0 6px;
      min-width: 24px;
      background: transparent;
    }

    .page-tab:hover {
      background: var(--bg-hover);
    }

    .page-tab__dot {
      display: block;
    }

    .page-tab__name,
    .page-tab__badge {
      display: none;
    }
  }
</style>
