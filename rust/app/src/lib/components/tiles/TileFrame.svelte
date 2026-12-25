<script lang="ts">
  import type { Snippet } from "svelte";
  import type { DeckWidget } from "$lib/api/types";
  import { getKindMeta } from "$lib/deck/rules";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    widget: DeckWidget;
    editing: boolean;
    selected: boolean;
    interactive?: boolean;
    activeState?: boolean;
    mutedTile?: boolean;
    busy?: boolean;
    tooltip?: string;
    onAction?: () => void;
    onSelect?: (id: string, viaKeyboard: boolean) => void;
    onStartMove?: (widget: DeckWidget, e: PointerEvent) => void;
    onStartResize?: (widget: DeckWidget, e: PointerEvent) => void;
    headerMeta?: Snippet;
    children: Snippet;
  }

  let {
    widget,
    editing,
    selected,
    interactive = false,
    activeState = false,
    mutedTile = false,
    busy = false,
    tooltip = undefined,
    onAction,
    onSelect,
    onStartMove,
    onStartResize,
    headerMeta,
    children,
  }: Props = $props();

  const meta = $derived(getKindMeta(widget.Kind));
  const accent = $derived(widget.Accent || meta.accent);
  const archetypeClass = $derived(
    meta.archetype === "fader"
      ? "tile--fader"
      : meta.archetype === "button"
        ? "tile--button"
        : "tile--readout"
  );
  const smSpan = $derived(
    meta.archetype === "fader" || widget.Kind === "note" ? 2 : Math.min(2, widget.Width)
  );
  const gridStyle = $derived(
    `grid-column: ${widget.X + 1} / span ${widget.Width}; grid-row: ${widget.Y + 1} / span ${widget.Height}; --sm-span: ${smSpan};`
  );

  function handleEditClick(): void {
    onSelect?.(widget.Id, false);
  }

  function handleEditKeyDown(e: KeyboardEvent): void {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      onSelect?.(widget.Id, true);
    }
  }

  function handleHeaderPointerDown(e: PointerEvent): void {
    if (!editing || e.button !== 0) return;
    onSelect?.(widget.Id, false);
    onStartMove?.(widget, e);
  }

  function handleResizePointerDown(e: PointerEvent): void {
    if (!editing || e.button !== 0) return;
    e.stopPropagation();
    onSelect?.(widget.Id, false);
    onStartResize?.(widget, e);
  }
</script>

{#if editing}
  <div
    class={[
      "tile",
      archetypeClass,
      "is-editing",
      {
        "is-selected": selected,
        "is-active-state": activeState,
        "is-muted-tile": mutedTile,
      },
    ]}
    style={gridStyle}
    data-widget-id={widget.Id}
    data-accent={accent}
    role="button"
    tabindex="0"
    aria-pressed={selected}
    aria-label="选择模块：{widget.Title}"
    onclick={handleEditClick}
    onkeydown={handleEditKeyDown}
  >
    <div
      class="tile__header tile__header--draggable"
      role="presentation"
      title="拖动标题移动模块"
      onpointerdown={handleHeaderPointerDown}
    >
      <div class="tile__title-group">
        <span class="tile__grip" aria-hidden="true">
          <Icon name="grip" size="sm" />
        </span>
        <span class="tile__icon">
          <Icon name={widget.Kind} size="sm" />
        </span>
        <span class="tile__title">{widget.Title}</span>
      </div>
      {#if headerMeta}
        <div class="tile__title-group tile__meta-group">
          {@render headerMeta()}
        </div>
      {/if}
    </div>

    <div class="tile__body tile__body--inert">
      {@render children()}
    </div>

    <div
      class="tile__resize-zone"
      title="拖动调整模块大小"
      aria-hidden="true"
      onpointerdown={handleResizePointerDown}
    >
      <span class="tile__resize-handle"></span>
    </div>
  </div>
{:else if interactive}
  <button
    type="button"
    class={[
      "tile",
      archetypeClass,
      "tile--interactive",
      {
        "is-active-state": activeState,
        "is-muted-tile": mutedTile,
        "is-busy": busy,
      },
    ]}
    style={gridStyle}
    data-widget-id={widget.Id}
    data-accent={accent}
    title={tooltip}
    disabled={busy}
    onclick={() => onAction?.()}
  >
    <div class="tile__header">
      <div class="tile__title-group">
        <span class="tile__icon">
          <Icon name={widget.Kind} size="sm" />
        </span>
        <span class="tile__title">{widget.Title}</span>
      </div>
      {#if headerMeta}
        <div class="tile__title-group tile__meta-group">
          {@render headerMeta()}
        </div>
      {/if}
    </div>

    <div class="tile__body">
      {@render children()}
    </div>
  </button>
{:else}
  <article
    class={[
      "tile",
      archetypeClass,
      {
        "is-active-state": activeState,
        "is-muted-tile": mutedTile,
      },
    ]}
    style={gridStyle}
    data-widget-id={widget.Id}
    data-accent={accent}
    title={tooltip}
  >
    <div class="tile__header">
      <div class="tile__title-group">
        <span class="tile__icon">
          <Icon name={widget.Kind} size="sm" />
        </span>
        <span class="tile__title">{widget.Title}</span>
      </div>
      {#if headerMeta}
        <div class="tile__title-group tile__meta-group">
          {@render headerMeta()}
        </div>
      {/if}
    </div>

    <div class="tile__body">
      {@render children()}
    </div>
  </article>
{/if}

<style>
  .tile {
    --tile-accent: var(--tile-blue);
    --tile-tint: var(--tile-blue-tint);
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: var(--sp-2);
    padding: 12px 14px;
    border-radius: var(--radius-tile);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    min-width: 0;
    overflow: hidden;
    transition: border-color var(--dur-snap) var(--ease-snap),
                background-color var(--dur-snap) var(--ease-snap),
                box-shadow var(--dur-snap) var(--ease-snap),
                transform var(--dur-snap) var(--ease-snap);
  }

  .tile[data-accent="amber"] {
    --tile-accent: var(--tile-amber);
    --tile-tint: var(--tile-amber-tint);
  }

  .tile[data-accent="mint"] {
    --tile-accent: var(--tile-mint);
    --tile-tint: var(--tile-mint-tint);
  }

  .tile[data-accent="violet"] {
    --tile-accent: var(--tile-violet);
    --tile-tint: var(--tile-violet-tint);
  }

  /* Recessed anodized instrument bays for fader controls */
  .tile--fader {
    background: var(--bg-tile-fader);
    border-color: var(--border-subtle);
    box-shadow: inset 0 1px 2px var(--bay-shadow);
  }

  .tile--fader.is-muted-tile {
    border-color: rgba(240, 86, 105, 0.45);
  }

  :global([data-theme="light"]) .tile--fader.is-muted-tile {
    border-color: rgba(199, 46, 66, 0.45);
  }

  /* Raised tactile hardware keys for actions & toggles */
  .tile--button {
    background: var(--bg-tile-button);
    border-color: var(--border-strong);
    box-shadow: inset 0 1px 0 var(--key-highlight),
                inset 0 -2px 0 var(--key-lip),
                0 1px 2px rgba(0, 0, 0, 0.16);
  }

  .tile--button.is-active-state {
    border-color: color-mix(in srgb, var(--tile-accent) 52%, var(--border-strong));
  }

  /* Flush matte readout plates */
  .tile--readout {
    background: var(--bg-surface);
    border-color: var(--border-subtle);
    box-shadow: none;
  }

  .tile--interactive {
    cursor: pointer;
    text-align: left;
    width: 100%;
    height: 100%;
  }

  .tile--button.tile--interactive:hover:not(:disabled) {
    background: var(--bg-tile-button-hover);
    border-color: color-mix(in srgb, var(--tile-accent) 42%, var(--border-strong));
  }

  .tile--button.tile--interactive:active:not(:disabled) {
    background: var(--bg-tile-button-active);
    box-shadow: inset 0 1px 3px var(--bay-shadow);
    transform: translateY(1px);
  }

  .tile--interactive.is-busy {
    opacity: 0.72;
    cursor: wait;
  }

  /* Edit mode visuals */
  .tile.is-editing {
    cursor: pointer;
    user-select: none;
  }

  .tile.is-editing:hover {
    border-color: var(--border-strong);
  }

  .tile.is-editing.is-selected {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent), 0 0 0 5px var(--accent-tint);
    z-index: 2;
  }

  .tile__header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-width: 0;
  }

  .tile__header--draggable {
    cursor: grab;
    touch-action: none;
    margin: -4px -4px 0;
    padding: 4px;
    border-radius: var(--radius-tag);
  }

  .tile__header--draggable:active {
    cursor: grabbing;
  }

  .tile__title-group {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
  }

  .tile__meta-group {
    flex-shrink: 1;
    min-width: 0;
  }

  .tile__grip {
    display: inline-flex;
    color: var(--text-muted);
    margin-right: -3px;
    flex-shrink: 0;
  }

  .tile__icon {
    display: inline-flex;
    color: var(--tile-accent);
    flex-shrink: 0;
  }

  .tile__title {
    font-size: var(--type-caption);
    font-weight: 600;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .tile__body {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 6px;
    flex: 1;
    min-height: 0;
    min-width: 0;
  }

  .tile__body--inert {
    pointer-events: none;
  }

  .tile__resize-zone {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 24px;
    height: 24px;
    cursor: nwse-resize;
    touch-action: none;
    display: flex;
    align-items: flex-end;
    justify-content: flex-end;
    padding: 6px;
    z-index: 3;
  }

  .tile__resize-handle {
    width: 12px;
    height: 12px;
    border-right: 2.5px solid var(--accent);
    border-bottom: 2.5px solid var(--accent);
    border-radius: 0 0 3px 0;
    opacity: 0.25;
    transition: opacity var(--dur-snap) var(--ease-snap);
  }

  .tile.is-editing:hover .tile__resize-handle {
    opacity: 0.55;
  }

  .tile.is-editing.is-selected .tile__resize-handle {
    opacity: 1;
  }

  @media (max-width: 540px) {
    .tile {
      padding: 10px 11px;
      grid-column: auto / span var(--sm-span, 1) !important;
      grid-row: auto !important;
    }
  }

  @media (max-height: 360px) {
    .tile {
      padding: 8px 10px;
      gap: 6px;
    }
  }
</style>
