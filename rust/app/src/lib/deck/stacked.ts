/**
 * Pure stacked-mode reordering for narrow windows (finding F13).
 *
 * Stacked layout orders widgets by (Y, X). Moving a widget up or down in the
 * stack rewrites X/Y coordinates so the stacked order changes by one position
 * while preserving widget sizes and keeping the wide-grid layout valid with
 * zero overlap.
 */
import type { DeckPage, DeckWidget } from "$lib/api/types";
import {
  canPlaceWidget,
  cleanWidget,
  intersects,
  MAX_COLUMNS,
  MAX_ROWS,
  MAX_WIDGET_HEIGHT,
  MIN_COLUMNS,
} from "$lib/deck/rules";
import { t } from "$lib/i18n/index.svelte";

export type StackedReorderResult =
  | { page: DeckPage; changed: boolean; error: null }
  | { page: null; changed: false; error: string };

/** Sort widgets in the canonical stacked order: row-major (Y, X). */
export function stackedOrder(widgets: readonly DeckWidget[]): DeckWidget[] {
  return [...widgets].sort((a, b) => a.Y - b.Y || a.X - b.X);
}

function idsEqual(a: readonly DeckWidget[], b: readonly DeckWidget[]): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    if (a[i].Id !== b[i].Id) return false;
  }
  return true;
}

/**
 * Fast path: if the two adjacent widgets can swap (X, Y) directly without
 * colliding or escaping grid bounds, and the resulting (Y, X) order matches
 * `desiredOrder`, leave every other widget's wide-grid coordinates untouched.
 */
function trySwapCoords(
  page: DeckPage,
  columns: number,
  a: DeckWidget,
  b: DeckWidget,
  desiredOrder: readonly DeckWidget[]
): DeckPage | null {
  const swappedA: DeckWidget = cleanWidget({ ...a, X: b.X, Y: b.Y });
  const swappedB: DeckWidget = cleanWidget({ ...b, X: a.X, Y: a.Y });

  const others = page.Widgets.filter((w) => w.Id !== a.Id && w.Id !== b.Id);
  const scratch: DeckPage = { ...page, Widgets: others };

  if (!canPlaceWidget(scratch, columns, swappedA)) return null;
  scratch.Widgets = [...others, swappedA];
  if (!canPlaceWidget(scratch, columns, swappedB)) return null;

  const candidateWidgets = page.Widgets.map((w) => {
    if (w.Id === a.Id) return swappedA;
    if (w.Id === b.Id) return swappedB;
    return cleanWidget(w);
  });

  if (!idsEqual(stackedOrder(candidateWidgets), desiredOrder)) {
    return null;
  }

  return {
    ...page,
    Widgets: candidateWidgets,
  };
}

/**
 * Monotonic order-preserving packer: places widgets in `desiredOrder` so that
 * each widget's (Y, X) is strictly greater than the previous widget's (Y, X),
 * guaranteeing the resulting (Y, X) sort equals `desiredOrder` with zero overlap.
 */
function packPreservingOrder(
  page: DeckPage,
  columns: number,
  desiredOrder: readonly DeckWidget[]
): DeckPage | null {
  const placed: DeckWidget[] = [];
  let minY = 0;
  let minX = 0;

  for (const w of desiredOrder) {
    const width = Math.max(1, Math.min(columns, w.Width));
    const height = Math.max(1, Math.min(MAX_WIDGET_HEIGHT, w.Height));
    let found: { x: number; y: number } | null = null;

    for (let y = minY; y <= MAX_ROWS - height && !found; y++) {
      const startX = y === minY ? minX : 0;
      for (let x = startX; x <= columns - width; x++) {
        if (!placed.some((other) => intersects(other, x, y, width, height))) {
          found = { x, y };
          break;
        }
      }
    }

    if (!found) {
      return null;
    }

    placed.push(
      cleanWidget({
        ...w,
        X: found.x,
        Y: found.y,
        Width: width,
        Height: height,
      })
    );

    if (found.x + 1 < columns) {
      minY = found.y;
      minX = found.x + 1;
    } else {
      minY = found.y + 1;
      minX = 0;
    }
  }

  return {
    ...page,
    Widgets: placed,
  };
}

/**
 * Move `widgetId` up (`delta = -1`) or down (`delta = 1`) by one slot in
 * stacked order, rewriting X/Y coordinates so the wide layout stays valid.
 */
export function reorderStackedWidget(
  page: DeckPage,
  columns: number,
  widgetId: string,
  delta: -1 | 1
): StackedReorderResult {
  const cols = Math.max(MIN_COLUMNS, Math.min(MAX_COLUMNS, columns));
  const ordered = stackedOrder(page.Widgets);
  const idx = ordered.findIndex((w) => w.Id === widgetId);
  const targetIdx = idx + delta;

  if (idx < 0 || targetIdx < 0 || targetIdx >= ordered.length) {
    return { page, changed: false, error: null };
  }

  const desired = [...ordered];
  const [moved] = desired.splice(idx, 1);
  desired.splice(targetIdx, 0, moved);

  const neighbor = ordered[targetIdx];
  const swapped = trySwapCoords(page, cols, moved, neighbor, desired);
  if (swapped) {
    return { page: swapped, changed: true, error: null };
  }

  const packed = packPreservingOrder(page, cols, desired);
  if (!packed) {
    return { page: null, changed: false, error: t("validation.compactOverflow") };
  }

  return { page: packed, changed: true, error: null };
}
