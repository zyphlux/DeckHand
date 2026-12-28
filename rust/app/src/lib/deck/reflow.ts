/**
 * Drag-time reflow for the free-form deck grid.
 *
 * Dropping a widget onto occupied cells used to be rejected. Instead we make
 * room, in this order of preference:
 *   1. Free target: place it, nothing else moves.
 *   2. Exactly one widget is hit and it fits where the dragged one came from:
 *      swap the two.
 *   3. Otherwise, when dragging down, widgets below the old spot rise into
 *      it first; then anything still in the way is pushed down (cascading),
 *      and widgets slide up into cells this operation emptied, so the old
 *      spot does not leave a hole.
 *
 * Gaps the user left on purpose are never closed: only cells vacated by this
 * operation are eligible for widgets to slide into.
 */
import type { DeckProfile, DeckWidget } from "$lib/api/types";
import { t } from "$lib/i18n/index.svelte";
import {
  cloneProfile,
  intersects,
  MAX_ROWS,
  MAX_WIDGET_HEIGHT,
  validateDeck,
} from "./rules";

export interface Rect {
  X: number;
  Y: number;
  Width: number;
  Height: number;
}

export type ReflowResult =
  | { ok: true; widgets: DeckWidget[]; changed: boolean }
  | { ok: false };

function overlaps(a: Rect, b: Rect): boolean {
  return intersects(a, b.X, b.Y, b.Width, b.Height);
}

function inBounds(r: Rect, columns: number): boolean {
  return (
    Number.isInteger(r.X) &&
    Number.isInteger(r.Y) &&
    Number.isInteger(r.Width) &&
    Number.isInteger(r.Height) &&
    r.Width >= 1 &&
    r.Width <= columns &&
    r.Height >= 1 &&
    r.Height <= MAX_WIDGET_HEIGHT &&
    r.X >= 0 &&
    r.X + r.Width <= columns &&
    r.Y >= 0 &&
    r.Y + r.Height <= MAX_ROWS
  );
}

function cellKey(x: number, y: number): string {
  return `${x},${y}`;
}

function cellsOf(r: Rect): string[] {
  const out: string[] = [];
  for (let y = r.Y; y < r.Y + r.Height; y++) {
    for (let x = r.X; x < r.X + r.Width; x++) out.push(cellKey(x, y));
  }
  return out;
}

function byPosition(a: Rect, b: Rect): number {
  return a.Y - b.Y || a.X - b.X;
}

/** Keep the caller's widget order so diffs and stacked order stay stable. */
function finish(original: DeckWidget[], next: Map<string, DeckWidget>): ReflowResult {
  const widgets = original.map((w) => next.get(w.Id) ?? w);
  const changed = widgets.some((w, i) => {
    const o = original[i];
    return w.X !== o.X || w.Y !== o.Y || w.Width !== o.Width || w.Height !== o.Height;
  });
  return { ok: true, widgets, changed };
}

/**
 * Place `rect` for the moved widget, pushing others down until nothing
 * overlaps. Returns null when the cascade runs past the last row.
 */
function pushDown(
  others: DeckWidget[],
  fixed: DeckWidget
): DeckWidget[] | null {
  const placed: DeckWidget[] = [fixed];
  const out: DeckWidget[] = [];
  for (const w of [...others].sort(byPosition)) {
    let y = w.Y;
    for (;;) {
      const hits = placed.filter((p) => intersects(p, w.X, y, w.Width, w.Height));
      if (hits.length === 0) break;
      y = Math.max(...hits.map((p) => p.Y + p.Height));
    }
    if (y + w.Height > MAX_ROWS) return null;
    const moved = y === w.Y ? w : { ...w, Y: y };
    placed.push(moved);
    out.push(moved);
  }
  return out;
}

/**
 * Slide widgets up through cells this operation emptied. A widget rises one
 * row at a time while every cell directly above it is in `vacated`.
 */
function floatIntoVacated(widgets: DeckWidget[], vacated: Set<string>): DeckWidget[] {
  const list = widgets.map((w) => ({ ...w }));
  // Each successful step moves a widget up one row, so this terminates; the
  // cap is a belt-and-braces guard against a logic slip.
  for (let guard = 0; guard < MAX_ROWS * list.length + 1; guard++) {
    let movedAny = false;
    list.sort(byPosition);
    for (const w of list) {
      if (w.Y === 0) continue;
      let free = true;
      for (let x = w.X; x < w.X + w.Width; x++) {
        if (!vacated.has(cellKey(x, w.Y - 1))) {
          free = false;
          break;
        }
      }
      if (!free) continue;
      for (let x = w.X; x < w.X + w.Width; x++) {
        vacated.delete(cellKey(x, w.Y - 1));
        vacated.add(cellKey(x, w.Y + w.Height - 1));
      }
      w.Y -= 1;
      movedAny = true;
    }
    if (!movedAny) break;
  }
  return list;
}

/** Move a widget to `target` (same size), making room for it if needed. */
export function reflowMove(
  widgets: DeckWidget[],
  columns: number,
  widgetId: string,
  target: { X: number; Y: number }
): ReflowResult {
  const mover = widgets.find((w) => w.Id === widgetId);
  if (!mover) return { ok: false };
  const rect: Rect = { X: target.X, Y: target.Y, Width: mover.Width, Height: mover.Height };
  if (!inBounds(rect, columns)) return { ok: false };

  const moved: DeckWidget = { ...mover, X: rect.X, Y: rect.Y };
  const others = widgets.filter((w) => w.Id !== widgetId);
  const hit = others.filter((w) => overlaps(w, rect));

  if (hit.length === 0) {
    return finish(widgets, new Map([[moved.Id, moved]]));
  }

  if (hit.length === 1) {
    const other = hit[0];
    const swapped: DeckWidget = { ...other, X: mover.X, Y: mover.Y };
    if (
      inBounds(swapped, columns) &&
      !overlaps(swapped, rect) &&
      !others.some((w) => w.Id !== other.Id && overlaps(w, swapped))
    ) {
      return finish(
        widgets,
        new Map([
          [moved.Id, moved],
          [swapped.Id, swapped],
        ])
      );
    }
  }

  // Dragging down: let the widgets under the old spot rise into it first, so
  // the dragged widget lands after them instead of shoving them further down.
  // Dragging up or sideways: the widgets in the way move down.
  const base =
    rect.Y > mover.Y ? floatIntoVacated(others, new Set(cellsOf(mover))) : others;

  const pushed = pushDown(base, moved);
  if (!pushed) return { ok: false };

  // Close any hole this operation left behind, but never gaps that were
  // already there. The dragged widget stays where it was dropped.
  const before = new Set(widgets.flatMap(cellsOf));
  const after = new Set([moved, ...pushed].flatMap(cellsOf));
  const vacated = new Set([...before].filter((k) => !after.has(k)));
  const settled = floatIntoVacated(pushed, vacated);
  return finish(widgets, new Map([moved, ...settled].map((w) => [w.Id, w])));
}

/** Resize a widget in place, pushing anything it now covers downward. */
export function reflowResize(
  widgets: DeckWidget[],
  columns: number,
  widgetId: string,
  size: { Width: number; Height: number }
): ReflowResult {
  const target = widgets.find((w) => w.Id === widgetId);
  if (!target) return { ok: false };
  return reflowPlace(widgets, columns, widgetId, { ...target, ...size });
}

/**
 * Give a widget an explicit rectangle (Inspector size presets, typed
 * coordinates) and push anything it now covers downward. No swapping: the
 * user asked for this exact spot and size.
 */
export function reflowPlace(
  widgets: DeckWidget[],
  columns: number,
  widgetId: string,
  rect: Rect
): ReflowResult {
  const target = widgets.find((w) => w.Id === widgetId);
  if (!target) return { ok: false };
  const placed: DeckWidget = {
    ...target,
    X: rect.X,
    Y: rect.Y,
    Width: rect.Width,
    Height: rect.Height,
  };
  if (!inBounds(placed, columns)) return { ok: false };

  const others = widgets.filter((w) => w.Id !== widgetId);
  if (!others.some((w) => overlaps(w, placed))) {
    return finish(widgets, new Map([[placed.Id, placed]]));
  }
  const pushed = pushDown(others, placed);
  if (!pushed) return { ok: false };
  return finish(widgets, new Map([placed, ...pushed].map((w) => [w.Id, w])));
}

/**
 * Take a widget off the page and let the widgets below rise into the cells it
 * freed. Like a drag, only those cells count: gaps that were already on the
 * page stay, so a layout with deliberate spacing is not repacked.
 */
export function reflowRemove(widgets: DeckWidget[], widgetId: string): ReflowResult {
  const removed = widgets.find((w) => w.Id === widgetId);
  if (!removed) return { ok: false };
  const others = widgets.filter((w) => w.Id !== widgetId);
  const settled = floatIntoVacated(others, new Set(cellsOf(removed)));
  return finish(others, new Map(settled.map((w) => [w.Id, w])));
}

/**
 * Write reflowed positions onto a page of `profile`, keeping every other field
 * from the profile so a concurrent edit to titles or targets is not lost.
 */
export function applyLayout(
  profile: DeckProfile,
  pageId: string,
  layout: Pick<DeckWidget, "Id" | "X" | "Y" | "Width" | "Height">[]
): { profile: DeckProfile; error: null } | { profile: null; error: string } {
  const next = cloneProfile(profile);
  const page = next.Pages.find((p) => p.Id === pageId);
  if (!page) return { profile: null, error: t("validation.missingPage") };
  const byId = new Map(layout.map((w) => [w.Id, w]));
  page.Widgets = page.Widgets.map((w) => {
    const l = byId.get(w.Id);
    return l ? { ...w, X: l.X, Y: l.Y, Width: l.Width, Height: l.Height } : w;
  });
  const err = validateDeck(next);
  if (err) return { profile: null, error: err };
  return { profile: next, error: null };
}
