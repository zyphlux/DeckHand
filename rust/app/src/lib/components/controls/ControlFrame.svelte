<script lang="ts">
  import type { Snippet } from "svelte";
  import type { DeckProfile, DeckWidget } from "$lib/api/types";
  import { accentOf, getKindLabel, type StackedPlacement } from "$lib/deck/rules";
  import { isSystemWidgetTitle, t } from "$lib/i18n/index.svelte";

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
    if (e.key === "Enter") {
      e.preventDefault();
      onSelect?.(widget.Id, true);
      onOpenInspector?.(widget.Id);
    } else if (e.key === " ") {
      e.preventDefault();
      onSelect?.(widget.Id, true);
    }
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
</style>
