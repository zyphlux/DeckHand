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
</script>

<footer class="palette-dock" aria-label={t("palette.aria")}>
  <div class="palette-tabs" role="tablist" aria-label={t("palette.tabsAria")}>
    {#each PALETTE_GROUPS as grp (grp.key)}
      <button
        type="button"
        role="tab"
        aria-selected={activeGroup === grp.key}
        class={["palette-tab", { "is-active": activeGroup === grp.key }]}
        onclick={() => (activeGroup = grp.key)}
      >
        {t(grp.labelKey)}
      </button>
    {/each}
  </div>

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
</footer>

<style>
  .palette-dock {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    background: var(--bg-surface);
    border-top: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }

  .palette-tabs {
    display: flex;
    align-items: center;
    gap: 4px;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .palette-tabs::-webkit-scrollbar {
    display: none;
  }

  .palette-tab {
    height: 26px;
    padding: 0 10px;
    border-radius: 5px;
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
