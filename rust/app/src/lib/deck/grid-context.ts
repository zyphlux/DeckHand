/**
 * Shared reactive context between DeckGrid and ControlFrame.
 *
 * Uses Svelte context so stacked-mode reorder buttons and pin-highlight state
 * reach every control type (including ButtonControl) without threading extra
 * props through individual control renderers.
 */
export const DECK_GRID_CONTEXT_KEY = Symbol("deckhand.deck-grid");

export interface DeckGridContext {
  canMoveUp: (widgetId: string) => boolean;
  canMoveDown: (widgetId: string) => boolean;
  onMoveStacked: (widgetId: string, delta: -1 | 1) => void;
  hasStackedReorder: () => boolean;
  highlightedWidgetId: () => string | null;
}
