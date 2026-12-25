<script lang="ts">
  import type {
    DeckPage,
    DeckWidget,
    DeviceState,
    MetricsSnapshot,
  } from "$lib/api/types";
  import {
    canPlaceWidget,
    isDeckKind,
    MAX_ROWS,
    MAX_WIDGET_HEIGHT,
  } from "$lib/deck/rules";
  import Tile from "./tiles/Tile.svelte";

  interface Props {
    page: DeckPage;
    columns: number;
    devices: DeviceState;
    metrics: MetricsSnapshot | null;
    metricsError: string | null;
    now: Date;
    editing: boolean;
    selectedWidgetId: string | null;
    flipDir: "next" | "prev" | null;
    flipSeq: number;
    onSelectWidget: (id: string, viaKeyboard: boolean) => void;
    onUpdateWidget: (widget: DeckWidget) => void;
    onDropKind: (kind: string, col: number, row: number) => void;
    onReject: (message: string) => void;
  }

  let {
    page,
    columns,
    devices,
    metrics,
    metricsError,
    now,
    editing,
    selectedWidgetId,
    flipDir,
    flipSeq,
    onSelectWidget,
    onUpdateWidget,
    onDropKind,
    onReject,
  }: Props = $props();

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
  }

  let gridEl: HTMLDivElement | undefined = $state();
  let drag = $state<DragPreview | null>(null);
  let dragOverActive = $state(false);

  const editSlots = $derived.by(() => {
    if (!editing) return [] as Array<{ x: number; y: number }>;
    const maxRow =
      Math.max(3, ...page.Widgets.map((w) => w.Y + w.Height)) + 1;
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
    const gap = 8;
    const fallbackW = gridEl
      ? (gridEl.getBoundingClientRect().width - gap * (columns - 1)) / Math.max(1, columns) + gap
      : 160;
    let cellH = 108 + gap;

    if (gridEl) {
      const tileEl = gridEl.querySelector<HTMLElement>(`[data-widget-id="${widget.Id}"]`);
      if (tileEl) {
        const r = tileEl.getBoundingClientRect();
        if (r.width > 0 && r.height > 0) {
          return {
            cellW: (r.width + gap) / Math.max(1, widget.Width),
            cellH: (r.height + gap) / Math.max(1, widget.Height),
          };
        }
      }
    }
    return { cellW: Math.max(48, fallbackW), cellH };
  }

  function beginDrag(mode: "move" | "resize", widget: DeckWidget, e: PointerEvent): void {
    if (!editing) return;
    // On narrow <=540px dense-packed view, grid positions are auto-flowed, so rely on Inspector for coords/sizes.
    if (typeof window !== "undefined" && window.innerWidth <= 540) return;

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
        const valid = canPlaceWidget(
          page,
          columns,
          { X: nx, Y: ny, Width: drag.widget.Width, Height: drag.widget.Height },
          drag.widget.Id
        );
        drag = { ...drag, targetX: nx, targetY: ny, valid, moved };
      } else {
        const nw = Math.max(1, Math.min(columns - drag.widget.X, drag.widget.Width + colDelta));
        const nh = Math.max(
          1,
          Math.min(MAX_WIDGET_HEIGHT, Math.min(MAX_ROWS - drag.widget.Y, drag.widget.Height + rowDelta))
        );
        const valid = canPlaceWidget(
          page,
          columns,
          { X: drag.widget.X, Y: drag.widget.Y, Width: nw, Height: nh },
          drag.widget.Id
        );
        drag = { ...drag, targetW: nw, targetH: nh, valid, moved };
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

      if (!current.valid) {
        onReject(
          current.mode === "move"
            ? "模块位置重叠，请移动到空白位置。"
            : "模块位置重叠，无法调整到此尺寸。"
        );
        return;
      }

      onUpdateWidget({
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
    if (e.dataTransfer?.types.includes("text/deckhand-kind") || e.dataTransfer?.types.includes("text/plain")) {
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

    const rect = gridEl.getBoundingClientRect();
    const gap = 8;
    const cellW = (rect.width + gap) / Math.max(1, columns);
    const cellH = 108 + gap;
    const col = Math.max(0, Math.min(columns - 1, Math.floor((e.clientX - rect.left) / cellW)));
    const row = Math.max(0, Math.min(MAX_ROWS - 1, Math.floor((e.clientY - rect.top) / cellH)));
    onDropKind(kind, col, row);
  }

  function focusWidgetElement(id: string): void {
    if (!gridEl) return;
    const el = gridEl.querySelector<HTMLElement>(`[data-widget-id="${id}"]`);
    el?.focus();
  }

  function handleSelect(id: string, viaKeyboard: boolean): void {
    onSelectWidget(id, viaKeyboard);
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
        "is-drag-over": dragOverActive,
        "is-flipping-next": flipDir === "next",
        "is-flipping-prev": flipDir === "prev",
      },
    ]}
    style="--deck-cols: {columns}"
    role="region"
    aria-label="控制模块网格"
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
          {drag.valid ? `${drag.targetX}, ${drag.targetY} · ${drag.targetW}×${drag.targetH}` : "位置重叠"}
        </span>
      </div>
    {/if}

    {#each page.Widgets as widget (widget.Id)}
      <Tile
        {widget}
        {devices}
        {metrics}
        {metricsError}
        {now}
        {editing}
        selected={editing && widget.Id === selectedWidgetId}
        onSelect={handleSelect}
        onStartMove={(w, e) => beginDrag("move", w, e)}
        onStartResize={(w, e) => beginDrag("resize", w, e)}
      />
    {/each}
  </div>
{/key}

{#if page.Widgets.length === 0}
  <div class="empty-page">
    <p class="empty-page__title">{editing ? "空白控制页" : "这一页还是空的"}</p>
    <p class="empty-page__desc">
      {editing
        ? "从下方模块库点击添加，或拖入网格中的任意空位。"
        : "点右上角「编辑」按钮，把常用音频、亮度与快捷控制放进来。"}
    </p>
  </div>
{/if}

<style>
  .deck-grid {
    --deck-cols: 4;
    display: grid;
    grid-template-columns: repeat(var(--deck-cols), minmax(0, 1fr));
    grid-auto-rows: minmax(108px, auto);
    gap: var(--sp-2);
    width: 100%;
    max-width: 1360px;
    margin: 0 auto;
    position: relative;
  }

  .deck-grid.is-editing {
    min-height: 360px;
  }

  .deck-grid.is-drag-over {
    outline: 2px dashed var(--accent);
    outline-offset: 4px;
    border-radius: var(--radius-tile);
  }

  .deck-grid.is-flipping-next {
    animation: deckFlipNext var(--dur-panel) var(--ease-panel);
  }

  .deck-grid.is-flipping-prev {
    animation: deckFlipPrev var(--dur-panel) var(--ease-panel);
  }

  @keyframes deckFlipNext {
    from {
      opacity: 0.25;
      transform: translateX(18px);
    }
    to {
      opacity: 1;
      transform: translateX(0);
    }
  }

  @keyframes deckFlipPrev {
    from {
      opacity: 0.25;
      transform: translateX(-18px);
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
    min-height: 108px;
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
    padding: 3px 8px;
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
    max-width: 360px;
    margin: 36px auto 12px;
    text-align: center;
    padding: 20px;
    border-radius: var(--radius-panel);
    border: 1px dashed var(--border-subtle);
    background: var(--bg-surface);
  }

  .empty-page__title {
    margin: 0 0 6px;
    font-size: 15px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .empty-page__desc {
    margin: 0;
    font-size: var(--type-caption);
    color: var(--text-secondary);
    line-height: 1.5;
  }

  @media (max-width: 540px) {
    .deck-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr)) !important;
      grid-auto-flow: dense;
      grid-auto-rows: minmax(96px, auto);
      gap: 6px;
    }

    .edit-slot {
      display: none;
    }
  }

  @media (max-height: 360px) {
    .deck-grid {
      grid-auto-rows: minmax(92px, auto);
    }
  }
</style>
