<script lang="ts">
  import { setContext } from "svelte";
  import type {
    DeckPage,
    DeckProfile,
    DeckWidget,
    DeviceState,
    MetricsSnapshot,
  } from "$lib/api/types";
  import {
    DECK_GRID_CONTEXT_KEY,
    type DeckGridContext,
  } from "$lib/deck/grid-context";
  import {
    computeStackedLayout,
    isDeckKind,
    MAX_ROWS,
    MAX_WIDGET_HEIGHT,
  } from "$lib/deck/rules";
  import { reflowMove, reflowResize } from "$lib/deck/reflow";
  import { t } from "$lib/i18n/index.svelte";
  import ControlRenderer from "./controls/ControlRenderer.svelte";

  interface Props {
    page: DeckPage;
    profile?: DeckProfile | null;
    columns: number;
    devices: DeviceState;
    metrics: MetricsSnapshot | null;
    metricsError: string | null;
    now: Date;
    editing: boolean;
    selectedWidgetId: string | null;
    highlightedWidgetId?: string | null;
    flipDir?: "next" | "prev" | null;
    flipSeq?: number;
    flyout?: boolean;
    onSelectWidget?: (id: string, viaKeyboard: boolean) => void;
    onOpenInspector?: (id: string) => void;
    onContextMenu?: (widget: DeckWidget, x: number, y: number) => void;
    onUpdateWidget?: (widget: DeckWidget) => void;
    /** Commit a drag that moved several widgets (swap or reflow). */
    onUpdateLayout?: (widgets: DeckWidget[], movedId: string) => void;
    onMoveStacked?: (widgetId: string, delta: -1 | 1) => void;
    onStackedChange?: (stacked: boolean) => void;
    onDropKind?: (kind: string, col: number, row: number) => void;
    onReject?: (message: string) => void;
  }

  let {
    page,
    profile = null,
    columns,
    devices,
    metrics,
    metricsError,
    now,
    editing,
    selectedWidgetId,
    highlightedWidgetId = null,
    flipDir = null,
    flipSeq = 0,
    flyout = false,
    onSelectWidget,
    onOpenInspector,
    onContextMenu,
    onUpdateWidget,
    onUpdateLayout,
    onMoveStacked,
    onStackedChange,
    onDropKind,
    onReject,
  }: Props = $props();

  const ROW_HEIGHT = 64;
  const GAP = 8;
  const MIN_COL_WIDTH = 84;

  interface DragPreview {
    mode: "move" | "resize";
    widget: DeckWidget;
    startX: number;
    startY: number;
    cellW: number;
    cellH: number;
    targetX: number;
    targetY: number;
    targetW: number;
    targetH: number;
    valid: boolean;
    moved: boolean;
    /** Page widgets as they would land if dropped now; null when invalid. */
    layout: DeckWidget[] | null;
  }

  let gridEl: HTMLDivElement | undefined = $state();
  let gridWidth = $state(0);
  let drag = $state<DragPreview | null>(null);
  let dragOverActive = $state(false);

  $effect(() => {
    const el = gridEl;
    if (!el) return;
    gridWidth = el.clientWidth;
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver((entries) => {
      const w = entries[0]?.contentRect.width ?? el.clientWidth;
      if (w > 0) gridWidth = w;
    });
    ro.observe(el);
    return () => ro.disconnect();
  });

  // Stacked single-column layout: always in flyout, and in any window whenever
  // a column would be narrower than 84 px (spec §7).
  const stacked = $derived(
    flyout ||
      (gridWidth > 0 &&
        (gridWidth - GAP * (columns - 1)) / Math.max(1, columns) < MIN_COL_WIDTH)
  );

  const stackedLayout = $derived(
    stacked ? computeStackedLayout(page.Widgets) : null
  );

  // While dragging, show the other widgets making room so the drop is never
  // a surprise.
  const renderedWidgets = $derived(
    stackedLayout
      ? stackedLayout.ordered
      : drag?.moved && drag.layout
        ? drag.layout
        : page.Widgets
  );

  const stackedIndexById = $derived.by(() => {
    const map = new Map<string, number>();
    const list = stackedLayout?.ordered ?? [];
    for (let i = 0; i < list.length; i++) {
      map.set(list[i].Id, i);
    }
    return map;
  });

  $effect(() => {
    onStackedChange?.(stacked);
  });

  $effect(() => {
    const targetId = highlightedWidgetId;
    if (!targetId || !gridEl) return;
    queueMicrotask(() => {
      const el = gridEl?.querySelector<HTMLElement>(`[data-widget-id="${targetId}"]`);
      el?.scrollIntoView({ behavior: "smooth", block: "nearest" });
    });
  });

  setContext<DeckGridContext>(DECK_GRID_CONTEXT_KEY, {
    canMoveUp: (widgetId) => (stackedIndexById.get(widgetId) ?? 0) > 0,
    canMoveDown: (widgetId) => {
      const idx = stackedIndexById.get(widgetId);
      const count = stackedLayout?.ordered.length ?? 0;
      return idx !== undefined && idx < count - 1;
    },
    onMoveStacked: (widgetId, delta) => {
      onMoveStacked?.(widgetId, delta);
    },
    hasStackedReorder: () => Boolean(onMoveStacked),
    highlightedWidgetId: () => highlightedWidgetId,
  });

  const editSlots = $derived.by(() => {
    if (!editing || stacked) return [] as Array<{ x: number; y: number }>;
    const maxRow = Math.max(5, ...page.Widgets.map((w) => w.Y + w.Height)) + 1;
    const occupied = new Set<string>();
    for (const w of page.Widgets) {
      for (let r = w.Y; r < w.Y + w.Height; r++) {
        for (let c = w.X; c < w.X + w.Width; c++) {
          occupied.add(`${c},${r}`);
        }
      }
    }
    const slots: Array<{ x: number; y: number }> = [];
    for (let r = 0; r < Math.min(maxRow, MAX_ROWS); r++) {
      for (let c = 0; c < columns; c++) {
        if (!occupied.has(`${c},${r}`)) {
          slots.push({ x: c, y: r });
        }
      }
    }
    return slots;
  });

  function measureCell(widget: DeckWidget): { cellW: number; cellH: number } {
    const fallbackW = gridEl
      ? (gridEl.getBoundingClientRect().width - GAP * (columns - 1)) / Math.max(1, columns) + GAP
      : 86;
    const defaultH = ROW_HEIGHT + GAP;

    if (gridEl) {
      const tileEl = gridEl.querySelector<HTMLElement>(`[data-widget-id="${widget.Id}"]`);
      if (tileEl) {
        const r = tileEl.getBoundingClientRect();
        if (r.width > 0 && r.height > 0) {
          return {
            cellW: (r.width + GAP) / Math.max(1, widget.Width),
            cellH: (r.height + GAP) / Math.max(1, widget.Height),
          };
        }
      }
    }
    return { cellW: Math.max(40, fallbackW), cellH: defaultH };
  }

  function beginDrag(mode: "move" | "resize", widget: DeckWidget, e: PointerEvent): void {
    if (!editing || stacked) return;

    const { cellW, cellH } = measureCell(widget);
    drag = {
      mode,
      widget,
      startX: e.clientX,
      startY: e.clientY,
      cellW,
      cellH,
      targetX: widget.X,
      targetY: widget.Y,
      targetW: widget.Width,
      targetH: widget.Height,
      valid: true,
      moved: false,
      layout: null,
    };

    const handleMove = (ev: PointerEvent) => {
      if (!drag) return;
      const dx = ev.clientX - drag.startX;
      const dy = ev.clientY - drag.startY;
      const moved = drag.moved || Math.abs(dx) + Math.abs(dy) >= 6;
      const colDelta = Math.round(dx / drag.cellW);
      const rowDelta = Math.round(dy / drag.cellH);

      if (drag.mode === "move") {
        const nx = Math.max(0, Math.min(columns - drag.widget.Width, drag.widget.X + colDelta));
        const ny = Math.max(0, Math.min(MAX_ROWS - drag.widget.Height, drag.widget.Y + rowDelta));
        if (nx === drag.targetX && ny === drag.targetY && moved === drag.moved) return;
        const res = reflowMove(page.Widgets, columns, drag.widget.Id, { X: nx, Y: ny });
        drag = {
          ...drag,
          targetX: nx,
          targetY: ny,
          valid: res.ok,
          layout: res.ok ? res.widgets : null,
          moved,
        };
      } else {
        const nw = Math.max(1, Math.min(columns - drag.widget.X, drag.widget.Width + colDelta));
        const nh = Math.max(
          1,
          Math.min(MAX_WIDGET_HEIGHT, Math.min(MAX_ROWS - drag.widget.Y, drag.widget.Height + rowDelta))
        );
        if (nw === drag.targetW && nh === drag.targetH && moved === drag.moved) return;
        const res = reflowResize(page.Widgets, columns, drag.widget.Id, {
          Width: nw,
          Height: nh,
        });
        drag = {
          ...drag,
          targetW: nw,
          targetH: nh,
          valid: res.ok,
          layout: res.ok ? res.widgets : null,
          moved,
        };
      }
    };

    const cleanup = () => {
      window.removeEventListener("pointermove", handleMove);
      window.removeEventListener("pointerup", handleUp);
      window.removeEventListener("pointercancel", handleCancel);
    };

    const handleUp = () => {
      const current = drag;
      drag = null;
      cleanup();
      if (!current || !current.moved) return;

      const changed =
        current.targetX !== current.widget.X ||
        current.targetY !== current.widget.Y ||
        current.targetW !== current.widget.Width ||
        current.targetH !== current.widget.Height;
      if (!changed) return;

      if (!current.valid || !current.layout) {
        onReject?.(
          current.mode === "move"
            ? t("deck.overlapMove")
            : t("deck.overlapResize")
        );
        return;
      }

      const others = current.layout.filter((w) => {
        if (w.Id === current.widget.Id) return false;
        const o = page.Widgets.find((p) => p.Id === w.Id);
        return !o || o.X !== w.X || o.Y !== w.Y;
      });
      if (others.length > 0 && onUpdateLayout) {
        onUpdateLayout(current.layout, current.widget.Id);
        return;
      }
      onUpdateWidget?.({
        ...current.widget,
        X: current.targetX,
        Y: current.targetY,
        Width: current.targetW,
        Height: current.targetH,
      });
    };

    const handleCancel = () => {
      drag = null;
      cleanup();
    };

    window.addEventListener("pointermove", handleMove);
    window.addEventListener("pointerup", handleUp);
    window.addEventListener("pointercancel", handleCancel);
  }

  function handleDragOver(e: DragEvent): void {
    if (!editing) return;
    if (
      e.dataTransfer?.types.includes("text/deckhand-kind") ||
      e.dataTransfer?.types.includes("text/plain")
    ) {
      e.preventDefault();
      if (e.dataTransfer) e.dataTransfer.dropEffect = "copy";
      dragOverActive = true;
    }
  }

  function handleDragLeave(): void {
    dragOverActive = false;
  }

  function handleDrop(e: DragEvent): void {
    dragOverActive = false;
    if (!editing || !gridEl) return;
    e.preventDefault();
    const kind =
      e.dataTransfer?.getData("text/deckhand-kind") ||
      e.dataTransfer?.getData("text/plain") ||
      "";
    if (!isDeckKind(kind)) return;

    if (stacked) {
      onDropKind?.(kind, 0, 0);
      return;
    }

    const rect = gridEl.getBoundingClientRect();
    const cellW = (rect.width + GAP) / Math.max(1, columns);
    const cellH = ROW_HEIGHT + GAP;
    const col = Math.max(0, Math.min(columns - 1, Math.floor((e.clientX - rect.left) / cellW)));
    const row = Math.max(0, Math.min(MAX_ROWS - 1, Math.floor((e.clientY - rect.top) / cellH)));
    onDropKind?.(kind, col, row);
  }

  function focusWidgetElement(id: string): void {
    if (!gridEl) return;
    const el = gridEl.querySelector<HTMLElement>(`[data-widget-id="${id}"]`);
    el?.focus();
  }

  function handleSelect(id: string, viaKeyboard: boolean): void {
    onSelectWidget?.(id, viaKeyboard);
    if (viaKeyboard) {
      queueMicrotask(() => focusWidgetElement(id));
    }
  }
</script>

{#key flipSeq}
  <div
    bind:this={gridEl}
    class={[
      "deck-grid",
      {
        "is-editing": editing,
        "is-flyout": flyout,
        "is-stacked": stacked,
        "is-drag-over": dragOverActive,
        "is-flipping-next": flipDir === "next",
        "is-flipping-prev": flipDir === "prev",
      },
    ]}
    style="--deck-cols: {stacked ? 4 : columns}"
    role="region"
    aria-label={t("header.panelAria")}
    ondragover={handleDragOver}
    ondragleave={handleDragLeave}
    ondrop={handleDrop}
  >
    {#each editSlots as slot (`${slot.x}-${slot.y}`)}
      <div
        class="edit-slot"
        style="grid-column: {slot.x + 1}; grid-row: {slot.y + 1};"
        aria-hidden="true"
      ></div>
    {/each}

    {#if drag && drag.moved}
      <div
        class={["drag-ghost", { "is-invalid": !drag.valid }]}
        style="grid-column: {drag.targetX + 1} / span {drag.targetW}; grid-row: {drag.targetY + 1} / span {drag.targetH};"
        aria-hidden="true"
      >
        <span class="drag-ghost__label">
          {drag.valid ? `${drag.targetW}×${drag.targetH}` : t("deck.overlapShort")}
        </span>
      </div>
    {/if}

    {#each renderedWidgets as widget (widget.Id)}
      <ControlRenderer
        {widget}
        {profile}
        stackedPlacement={stackedLayout?.placements.get(widget.Id) ?? null}
        {devices}
        {metrics}
        {metricsError}
        {now}
        {editing}
        selected={editing && widget.Id === selectedWidgetId}
        onSelect={handleSelect}
        {onOpenInspector}
        {onContextMenu}
        onStartMove={(w, e) => beginDrag("move", w, e)}
        onStartResize={(w, e) => beginDrag("resize", w, e)}
      />
    {/each}
  </div>
{/key}

{#if page.Widgets.length === 0}
  <div class="empty-page">
    <p class="empty-page__title">{editing ? t("deck.emptyEditTitle") : t("deck.emptyViewTitle")}</p>
    <p class="empty-page__desc">
      {editing ? t("deck.emptyEditDesc") : t("deck.emptyViewDesc")}
    </p>
  </div>
{/if}

<style>
  .deck-grid {
    --deck-cols: 4;
    display: grid;
    grid-template-columns: repeat(var(--deck-cols), minmax(0, 1fr));
    grid-auto-rows: 64px;
    gap: 8px;
    width: 100%;
    /* Columns stop growing at 200px so a wide window doesn't stretch every
       tile into a bar; the grid starts at the shared content column's left
       edge, matching the other views. */
    max-width: min(
      calc(var(--content-max) - 2 * var(--content-pad)),
      calc(var(--deck-cols) * 200px + (var(--deck-cols) - 1) * 8px)
    );
    margin: 0 0 0 max(0px, calc((100% - var(--content-max)) / 2 + var(--content-pad)));
    position: relative;
  }

  .deck-grid.is-flyout {
    max-width: 100%;
    margin: 0;
  }

  .deck-grid.is-editing {
    min-height: 280px;
  }

  .deck-grid.is-drag-over {
    outline: 2px dashed var(--accent);
    outline-offset: 4px;
    border-radius: var(--radius-tile);
  }

  .deck-grid.is-flipping-next {
    animation: deckFlipNext var(--dur-state) var(--ease-panel);
  }

  .deck-grid.is-flipping-prev {
    animation: deckFlipPrev var(--dur-state) var(--ease-panel);
  }

  @keyframes deckFlipNext {
    from {
      opacity: 0.35;
      transform: translateX(12px);
    }
    to {
      opacity: 1;
      transform: translateX(0);
    }
  }

  @keyframes deckFlipPrev {
    from {
      opacity: 0.35;
      transform: translateX(-12px);
    }
    to {
      opacity: 1;
      transform: translateX(0);
    }
  }

  .edit-slot {
    border-radius: var(--radius-tile);
    border: 1px dashed var(--slot-dash);
    background: var(--slot-fill);
    pointer-events: none;
    height: 64px;
  }

  .drag-ghost {
    border-radius: var(--radius-tile);
    border: 2px solid var(--accent);
    background: var(--accent-tint);
    z-index: 10;
    pointer-events: none;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .drag-ghost.is-invalid {
    border-color: var(--danger);
    border-style: dashed;
    background: var(--danger-tint);
  }

  .drag-ghost__label {
    padding: 2px 8px;
    border-radius: var(--radius-tag);
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-size: var(--type-micro);
    font-weight: 600;
    color: var(--text-primary);
  }

  .drag-ghost.is-invalid .drag-ghost__label {
    color: var(--danger);
    border-color: var(--danger);
  }

  .empty-page {
    max-width: 320px;
    margin: 28px auto 12px;
    text-align: center;
    padding: 18px;
    border-radius: var(--radius-tile);
    border: 1px dashed var(--border-subtle);
    background: var(--bg-surface);
  }

  .empty-page__title {
    margin: 0 0 4px;
    font-size: var(--type-heading);
    font-weight: 600;
    color: var(--text-primary);
  }

  .empty-page__desc {
    margin: 0;
    font-size: var(--type-caption);
    color: var(--text-muted);
    line-height: 1.45;
  }
</style>
