<script lang="ts">
  import {
    DECK_KINDS,
    getKindMeta,
    PALETTE_GROUPS,
    type PaletteGroupKey,
  } from "$lib/deck/rules";
  import { t } from "$lib/i18n/index.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    onAddKind: (kind: string) => void;
  }

  let { onAddKind }: Props = $props();

  let activeGroup = $state<PaletteGroupKey>("audio");
  let collapsed = $state(false);

  const groupedItems = $derived(
    DECK_KINDS.map((kind) => ({
      kind,
      meta: getKindMeta(kind),
    })).filter((item) => item.meta.group === activeGroup)
  );

  function handleDragStart(kind: string, e: DragEvent): void {
    if (!e.dataTransfer) return;
    e.dataTransfer.setData("text/deckhand-kind", kind);
    e.dataTransfer.setData("text/plain", kind);
    e.dataTransfer.effectAllowed = "copy";
  }

  function selectGroup(key: PaletteGroupKey): void {
    activeGroup = key;
    if (collapsed) collapsed = false;
  }
</script>

<section class={["palette-sheet", { "is-collapsed": collapsed }]} aria-label={t("palette.aria")}>
  <div class="palette-sheet__bar">
    <div class="palette-tabs" role="tablist" aria-label={t("palette.tabsAria")}>
      {#each PALETTE_GROUPS as grp (grp.key)}
        <button
          type="button"
          role="tab"
          aria-selected={activeGroup === grp.key}
          class={["palette-tab", { "is-active": activeGroup === grp.key }]}
          onclick={() => selectGroup(grp.key)}
        >
          {t(grp.labelKey)}
        </button>
      {/each}
    </div>

    <button
      type="button"
      class="sheet-toggle"
      title={collapsed ? t("palette.expand") : t("palette.collapse")}
      aria-label={collapsed ? t("palette.expand") : t("palette.collapse")}
      aria-expanded={!collapsed}
      onclick={() => (collapsed = !collapsed)}
    >
      <Icon name={collapsed ? "chevron-up" : "chevron-down"} size="sm" />
    </button>
  </div>

  {#if !collapsed}
    <div class="palette-items" role="tabpanel">
      {#each groupedItems as item (item.kind)}
        <button
          type="button"
          class="palette-item"
          draggable="true"
          title={t("palette.itemTitle")}
          onclick={() => onAddKind(item.kind)}
          ondragstart={(e) => handleDragStart(item.kind, e)}
        >
          <span class="palette-item__icon" data-accent={item.meta.accent} aria-hidden="true">
            <Icon name={item.kind} size="md" />
          </span>
          <span class="palette-item__text">
            <span class="palette-item__name">{t(item.meta.labelKey)}</span>
            <span class="palette-item__desc">{t(item.meta.descriptionKey)}</span>
          </span>
        </button>
      {/each}
    </div>
  {/if}
</section>

<style>
  .palette-sheet {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px 12px 10px;
    background: var(--bg-surface);
    border-top: 1px solid var(--border-strong);
    border-radius: var(--radius-panel) var(--radius-panel) 0 0;
    box-shadow: 0 -8px 24px rgba(0, 0, 0, 0.22);
    flex-shrink: 0;
    z-index: 16;
    animation: sheetRise var(--dur-panel) var(--ease-panel);
  }

  @keyframes sheetRise {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .palette-sheet.is-collapsed {
    padding-bottom: 8px;
  }

  .palette-sheet__bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .palette-tabs {
    display: flex;
    align-items: center;
    gap: 4px;
    overflow-x: auto;
    scrollbar-width: none;
    min-width: 0;
  }

  .palette-tabs::-webkit-scrollbar {
    display: none;
  }

  .palette-tab {
    height: 28px;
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
      color var(--dur-state) var(--ease-snap);
  }

  .palette-tab:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .palette-tab.is-active {
    background: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  .sheet-toggle {
    width: 28px;
    height: 28px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .sheet-toggle:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .palette-items {
    display: flex;
    align-items: stretch;
    gap: 6px;
    overflow-x: auto;
    scrollbar-width: thin;
    padding-bottom: 2px;
  }

  .palette-item {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 172px;
    max-width: 224px;
    padding: 7px 10px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-canvas);
    color: var(--text-primary);
    text-align: left;
    flex-shrink: 0;
    transition:
      border-color var(--dur-state) var(--ease-snap),
      background-color var(--dur-state) var(--ease-snap);
  }

  .palette-item:hover {
    border-color: var(--accent);
    background: var(--bg-raised);
  }

  .palette-item__icon {
    width: 28px;
    height: 28px;
    border-radius: 6px;
    background: var(--bg-surface);
    color: var(--tile-blue);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .palette-item__icon[data-accent="mint"] {
    color: var(--tile-mint);
  }

  .palette-item__icon[data-accent="amber"] {
    color: var(--tile-amber);
  }

  .palette-item__icon[data-accent="violet"] {
    color: var(--tile-violet);
  }

  .palette-item__icon[data-accent="neutral"] {
    color: var(--text-muted);
  }

  .palette-item__text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .palette-item__name {
    font-size: var(--type-caption);
    font-weight: 600;
    line-height: 1.15;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .palette-item__desc {
    font-size: 11px;
    line-height: 1.2;
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
