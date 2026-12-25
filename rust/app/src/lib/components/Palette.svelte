<script lang="ts">
  import { DECK_KINDS, getKindMeta } from "$lib/deck/rules";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    onAddKind: (kind: string) => void;
  }

  let { onAddKind }: Props = $props();

  const paletteItems = DECK_KINDS.map((kind) => ({
    kind,
    label: getKindMeta(kind).label,
  }));

  function handleDragStart(kind: string, e: DragEvent): void {
    if (!e.dataTransfer) return;
    e.dataTransfer.setData("text/deckhand-kind", kind);
    e.dataTransfer.setData("text/plain", kind);
    e.dataTransfer.effectAllowed = "copy";
  }
</script>

<footer class="palette-bar" aria-label="添加模块">
  <span class="palette-bar__label">添加模块</span>
  <div class="palette-list">
    {#each paletteItems as item (item.kind)}
      <button
        type="button"
        class="palette-chip"
        draggable="true"
        title="点击添加，或拖到网格空位"
        onclick={() => onAddKind(item.kind)}
        ondragstart={(e) => handleDragStart(item.kind, e)}
      >
        <Icon name={item.kind} size="sm" />
        <span>{item.label}</span>
      </button>
    {/each}
  </div>
</footer>

<style>
  .palette-bar {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: var(--sp-2) var(--sp-3);
    background: var(--bg-surface);
    border-top: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }

  .palette-bar__label {
    font-size: var(--type-caption);
    font-weight: 600;
    color: var(--text-secondary);
    white-space: nowrap;
    flex-shrink: 0;
  }

  .palette-list {
    display: flex;
    align-items: center;
    gap: 6px;
    overflow-x: auto;
    scrollbar-width: thin;
    padding-bottom: 2px;
  }

  .palette-chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: var(--touch-min);
    padding: 0 11px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-raised);
    color: var(--text-primary);
    font-size: var(--type-caption);
    font-weight: 500;
    white-space: nowrap;
    flex-shrink: 0;
    transition: border-color var(--dur-snap) var(--ease-snap),
                background-color var(--dur-snap) var(--ease-snap);
  }

  .palette-chip:hover {
    border-color: var(--accent);
    background: var(--bg-hover);
  }

  @media (max-width: 540px) {
    .palette-bar {
      padding: 6px var(--sp-2);
      gap: var(--sp-2);
    }

    .palette-bar__label {
      display: none;
    }
  }
</style>
