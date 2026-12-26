<script lang="ts">
  import { getContext, type Snippet } from "svelte";
  import type { DeckProfile, DeckWidget } from "$lib/api/types";
  import {
    DECK_GRID_CONTEXT_KEY,
    type DeckGridContext,
  } from "$lib/deck/grid-context";
  import { accentOf, getKindLabel, type StackedPlacement } from "$lib/deck/rules";
  import { isSystemWidgetTitle, t } from "$lib/i18n/index.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    widget: DeckWidget;
    profile?: DeckProfile | null;
    stackedPlacement?: StackedPlacement | null;
    editing: boolean;
    selected: boolean;
    /** Filled accent surface for "on" states (toggles). */
    active?: boolean;
    /** Subtle danger border for muted sliders. */
    muted?: boolean;
    /** Whole-cell button behavior (toggles & buttons). */
    interactive?: boolean;
    disabled?: boolean;
    busy?: boolean;
    pressed?: boolean;
    ariaLabel?: string;
    tooltip?: string;
    onAction?: () => void;
    onSelect?: (id: string, viaKeyboard: boolean) => void;
    onOpenInspector?: (id: string) => void;
    onContextMenu?: (widget: DeckWidget, x: number, y: number) => void;
    onStartMove?: (widget: DeckWidget, e: PointerEvent) => void;
    onStartResize?: (widget: DeckWidget, e: PointerEvent) => void;
    children: Snippet;
  }

  let {
    widget,
    profile = null,
    stackedPlacement = null,
    editing,
    selected,
    active = false,
    muted = false,
    interactive = false,
    disabled = false,
    busy = false,
    pressed = undefined,
    ariaLabel = undefined,
    tooltip = undefined,
    onAction,
    onSelect,
    onOpenInspector,
    onContextMenu,
    onStartMove,
    onStartResize,
    children,
  }: Props = $props();

  const LONG_PRESS_MS = 500;
  let longPressTimer: ReturnType<typeof setTimeout> | null = null;
  let longPressStart = { x: 0, y: 0 };
  let suppressNextClick = false;

  $effect(() => {
    return () => {
      if (longPressTimer !== null) {
        clearTimeout(longPressTimer);
        longPressTimer = null;
      }
    };
  });

  function cancelLongPress(): void {
    if (longPressTimer !== null) {
      clearTimeout(longPressTimer);
      longPressTimer = null;
    }
  }

  function handleContextMenu(e: MouseEvent): void {
    if (!onContextMenu) return;
    e.preventDefault();
    e.stopPropagation();
    cancelLongPress();
    onContextMenu(widget, e.clientX, e.clientY);
  }

  function handleViewPointerDown(e: PointerEvent): void {
    if (editing || !onContextMenu || e.button !== 0) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest('[role="slider"]')) return;
    cancelLongPress();
    longPressStart = { x: e.clientX, y: e.clientY };
    const cx = e.clientX;
    const cy = e.clientY;
    longPressTimer = setTimeout(() => {
      longPressTimer = null;
      suppressNextClick = true;
      onContextMenu(widget, cx, cy);
    }, LONG_PRESS_MS);
  }

  function handleViewPointerMove(e: PointerEvent): void {
    if (longPressTimer === null) return;
    if (
      Math.abs(e.clientX - longPressStart.x) > 8 ||
      Math.abs(e.clientY - longPressStart.y) > 8
    ) {
      cancelLongPress();
    }
  }

  function handleActionClick(): void {
    if (suppressNextClick) {
      suppressNextClick = false;
      return;
    }
    onAction?.();
  }

  const gridCtx = getContext<DeckGridContext | undefined>(DECK_GRID_CONTEXT_KEY);
  const isHighlighted = $derived(
    Boolean(!editing && gridCtx && gridCtx.highlightedWidgetId() === widget.Id)
  );
  const showStackedArrows = $derived(
    Boolean(editing && selected && stackedPlacement && gridCtx?.hasStackedReorder())
  );
  const canMoveUp = $derived(
    showStackedArrows && gridCtx ? gridCtx.canMoveUp(widget.Id) : false
  );
  const canMoveDown = $derived(
    showStackedArrows && gridCtx ? gridCtx.canMoveDown(widget.Id) : false
  );

  const accent = $derived(accentOf(widget, profile));
  const col = $derived(stackedPlacement ? stackedPlacement.x : widget.X);
  const row = $derived(stackedPlacement ? stackedPlacement.y : widget.Y);
  const width = $derived(stackedPlacement ? stackedPlacement.width : widget.Width);
  const height = $derived(stackedPlacement ? stackedPlacement.height : widget.Height);
  const gridStyle = $derived(
    `grid-column: ${col + 1} / span ${width}; grid-row: ${row + 1} / span ${height};`
  );

  /** Where the last move gesture began; null after a resize so its click is ignored. */
  let pressAt: { x: number; y: number } | null = null;
  const CLICK_SLOP_PX = 6;

  function handleEditClick(e: MouseEvent): void {
    onSelect?.(widget.Id, false);
    // A click that did not drag opens the editor; a hidden-until-double-click
    // editor made tiles look uneditable.
    const start = pressAt;
    pressAt = null;
    if (start && Math.hypot(e.clientX - start.x, e.clientY - start.y) <= CLICK_SLOP_PX) {
      onOpenInspector?.(widget.Id);
    }
  }

  function handleEditDblClick(): void {
    onSelect?.(widget.Id, false);
    onOpenInspector?.(widget.Id);
  }

  function handleEditKeyDown(e: KeyboardEvent): void {
    if (showStackedArrows && e.altKey && (e.key === "ArrowUp" || e.key === "ArrowDown")) {
      e.preventDefault();
      e.stopPropagation();
      const delta: -1 | 1 = e.key === "ArrowUp" ? -1 : 1;
      if ((delta === -1 && canMoveUp) || (delta === 1 && canMoveDown)) {
        gridCtx?.onMoveStacked(widget.Id, delta);
      }
      return;
    }
    if (e.key === "Enter") {
      e.preventDefault();
      onSelect?.(widget.Id, true);
      onOpenInspector?.(widget.Id);
    } else if (e.key === " ") {
      e.preventDefault();
      onSelect?.(widget.Id, true);
    }
  }

  function handleStackMoveClick(delta: -1 | 1, e: MouseEvent): void {
    e.stopPropagation();
    gridCtx?.onMoveStacked(widget.Id, delta);
  }

  function stopStackPointer(e: Event): void {
    e.stopPropagation();
  }

  const effectiveEditName = $derived(
    ariaLabel ||
      (!isSystemWidgetTitle(widget.Title) ? widget.Title.trim() : "") ||
      getKindLabel(widget.Kind)
  );

  function handleMovePointerDown(e: PointerEvent): void {
    if (!editing || e.button !== 0) return;
    pressAt = { x: e.clientX, y: e.clientY };
    onSelect?.(widget.Id, false);
    onStartMove?.(widget, e);
  }

  function handleResizePointerDown(e: PointerEvent): void {
    if (!editing || e.button !== 0) return;
    e.stopPropagation();
    pressAt = null;
    onSelect?.(widget.Id, false);
    onStartResize?.(widget, e);
  }
</script>

{#if editing}
  <div
    class={[
      "ctrl",
      "is-editing",
      {
        "is-selected": selected,
        "is-active": active,
        "is-muted": muted,
        "is-stacked": Boolean(stackedPlacement),
      },
    ]}
    style={gridStyle}
    data-widget-id={widget.Id}
    data-accent={accent}
    role="button"
    tabindex="0"
    aria-pressed={selected}
    aria-label={t("deck.selectControlAria", {
      name: effectiveEditName,
    })}
    onclick={handleEditClick}
    ondblclick={handleEditDblClick}
    onkeydown={handleEditKeyDown}
    onpointerdown={handleMovePointerDown}
    oncontextmenu={handleContextMenu}
  >
    <div class="ctrl__content ctrl__content--inert">
      {@render children()}
    </div>

    {#if !stackedPlacement}
      <div
        class="ctrl__resize-zone"
        title={t("deck.dragResizeTitle")}
        aria-hidden="true"
        onpointerdown={handleResizePointerDown}
      >
        <span class="ctrl__resize-handle"></span>
      </div>
    {:else if showStackedArrows}
      <div class="ctrl__stack-controls" role="group" aria-label={effectiveEditName}>
        <button
          type="button"
          class="ctrl__stack-btn"
          title={t("common.moveUp")}
          aria-label={t("addFlow.moveTileUp", { name: effectiveEditName })}
          disabled={!canMoveUp}
          onpointerdown={stopStackPointer}
          ondblclick={stopStackPointer}
          onclick={(e) => handleStackMoveClick(-1, e)}
        >
          <Icon name="arrow-up" size="sm" />
        </button>
        <button
          type="button"
          class="ctrl__stack-btn"
          title={t("common.moveDown")}
          aria-label={t("addFlow.moveTileDown", { name: effectiveEditName })}
          disabled={!canMoveDown}
          onpointerdown={stopStackPointer}
          ondblclick={stopStackPointer}
          onclick={(e) => handleStackMoveClick(1, e)}
        >
          <Icon name="arrow-down" size="sm" />
        </button>
      </div>
    {/if}
  </div>
{:else if interactive}
  <button
    type="button"
    class={[
      "ctrl",
      "ctrl--interactive",
      {
        "is-active": active,
        "is-muted": muted,
        "is-busy": busy,
        "is-disabled": disabled,
        "is-highlighted": isHighlighted,
      },
    ]}
    style={gridStyle}
    data-widget-id={widget.Id}
    data-accent={accent}
    title={tooltip}
    aria-label={ariaLabel}
    aria-pressed={pressed}
    disabled={disabled || busy}
    onclick={handleActionClick}
    oncontextmenu={handleContextMenu}
    onpointerdown={handleViewPointerDown}
    onpointermove={handleViewPointerMove}
    onpointerup={cancelLongPress}
    onpointercancel={cancelLongPress}
  >
    <div class="ctrl__content">
      {@render children()}
    </div>
  </button>
{:else}
  <div
    role="group"
    class={[
      "ctrl",
      {
        "is-active": active,
        "is-muted": muted,
        "is-disabled": disabled,
        "is-highlighted": isHighlighted,
      },
    ]}
    style={gridStyle}
    data-widget-id={widget.Id}
    data-accent={accent}
    title={tooltip}
    oncontextmenu={handleContextMenu}
    onpointerdown={handleViewPointerDown}
    onpointermove={handleViewPointerMove}
    onpointerup={cancelLongPress}
    onpointercancel={cancelLongPress}
  >
    <div class="ctrl__content">
      {@render children()}
    </div>
  </div>
{/if}

<style>
  .ctrl {
    --ctrl-accent: var(--tile-blue);
    --ctrl-tint: var(--tile-blue-tint);
    --ctrl-solid: var(--tile-blue-solid);
    --ctrl-on: var(--tile-blue-on);
    position: relative;
    display: flex;
    width: 100%;
    height: 100%;
    min-width: 0;
    min-height: 0;
    border-radius: var(--radius-tile);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    color: var(--text-primary);
    overflow: hidden;
    container-type: inline-size;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      border-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap),
      opacity var(--dur-state) var(--ease-snap);
  }

  .ctrl[data-accent="amber"] {
    --ctrl-accent: var(--tile-amber);
    --ctrl-tint: var(--tile-amber-tint);
    --ctrl-solid: var(--tile-amber-solid);
    --ctrl-on: var(--tile-amber-on);
  }

  .ctrl[data-accent="mint"] {
    --ctrl-accent: var(--tile-mint);
    --ctrl-tint: var(--tile-mint-tint);
    --ctrl-solid: var(--tile-mint-solid);
    --ctrl-on: var(--tile-mint-on);
  }

  .ctrl[data-accent="violet"] {
    --ctrl-accent: var(--tile-violet);
    --ctrl-tint: var(--tile-violet-tint);
    --ctrl-solid: var(--tile-violet-solid);
    --ctrl-on: var(--tile-violet-on);
  }

  .ctrl[data-accent="neutral"] {
    --ctrl-accent: var(--text-muted);
    --ctrl-tint: transparent;
    --ctrl-solid: var(--bg-raised);
    --ctrl-on: var(--text-primary);
  }

  /* One solid accent fill for "on" */
  .ctrl.is-active {
    background: var(--ctrl-solid);
    border-color: var(--ctrl-solid);
    color: var(--ctrl-on);
  }

  .ctrl.is-muted {
    border-color: color-mix(in srgb, var(--danger) 48%, var(--border-subtle));
  }

  .ctrl--interactive {
    cursor: pointer;
    text-align: center;
  }

  .ctrl--interactive:hover:not(:disabled) {
    background: var(--bg-raised);
    border-color: var(--border-strong);
  }

  .ctrl--interactive.is-active:hover:not(:disabled) {
    filter: brightness(1.06);
    border-color: var(--ctrl-solid);
  }

  .ctrl--interactive:active:not(:disabled) {
    opacity: 0.86;
  }

  .ctrl.is-disabled {
    opacity: 0.48;
    cursor: not-allowed;
  }

  .ctrl.is-busy {
    opacity: 0.72;
    cursor: wait;
  }

  .ctrl__content {
    display: flex;
    width: 100%;
    height: 100%;
    min-width: 0;
    min-height: 0;
  }

  .ctrl__content--inert {
    pointer-events: none;
  }

  /* Edit mode */
  .ctrl.is-editing {
    cursor: grab;
    user-select: none;
    touch-action: none;
  }

  .ctrl.is-editing:active {
    cursor: grabbing;
  }

  .ctrl.is-editing.is-stacked {
    cursor: pointer;
    touch-action: auto;
  }

  .ctrl.is-editing:hover {
    border-color: var(--border-strong);
  }

  .ctrl.is-editing.is-selected {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent);
    z-index: 2;
  }

  .ctrl__resize-zone {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 22px;
    height: 22px;
    cursor: nwse-resize;
    touch-action: none;
    display: flex;
    align-items: flex-end;
    justify-content: flex-end;
    padding: 4px;
    z-index: 3;
  }

  .ctrl__resize-handle {
    width: 10px;
    height: 10px;
    border-right: 2px solid var(--accent);
    border-bottom: 2px solid var(--accent);
    border-radius: 0 0 2px 0;
    opacity: 0.35;
    transition: opacity var(--dur-state) var(--ease-snap);
  }

  .ctrl.is-editing:hover .ctrl__resize-handle {
    opacity: 0.7;
  }

  .ctrl.is-editing.is-selected .ctrl__resize-handle {
    opacity: 1;
  }

  .ctrl__stack-controls {
    position: absolute;
    right: 4px;
    top: 50%;
    transform: translateY(-50%);
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 2px;
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--bg-raised) 94%, transparent);
    border: 1px solid var(--accent);
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.28);
    z-index: 4;
  }

  .ctrl__stack-btn {
    min-width: 36px;
    height: var(--touch-min);
    border-radius: 5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-primary);
    background: transparent;
    transition:
      background-color var(--dur-snap) var(--ease-snap),
      color var(--dur-snap) var(--ease-snap);
  }

  .ctrl__stack-btn:hover:not(:disabled) {
    background: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  .ctrl__stack-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }

  @container (max-width: 112px) {
    .ctrl__stack-controls {
      left: 2px;
      right: 2px;
      justify-content: space-between;
      gap: 2px;
      padding: 2px;
    }

    .ctrl__stack-btn {
      flex: 1 1 0%;
      min-width: 0;
    }
  }

  .ctrl.is-highlighted {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent), 0 0 0 6px var(--accent-tint);
    z-index: 3;
    animation: pinHighlight 1.6s var(--ease-panel) 1;
  }

  @keyframes pinHighlight {
    0% {
      box-shadow: 0 0 0 2px var(--accent), 0 0 0 10px var(--accent-tint);
    }
    100% {
      box-shadow: 0 0 0 2px var(--accent), 0 0 0 4px var(--accent-tint);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .ctrl.is-highlighted {
      animation: none;
    }
  }
</style>
