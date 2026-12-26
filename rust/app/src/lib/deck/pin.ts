/**
 * Pure Pin-to-Page helpers (docs/rust/03-workflow-redesign.md §3.3, finding F11).
 *
 * Evaluates every page in a DeckProfile for pinning a given control:
 * - Home page listed first, then remaining pages by Position
 * - Tray page flagged via `isFlyout`
 * - Duplicate detection by Kind + Target (and Items for device-scoped pickers)
 * - Capacity check (free space + 40-widget per-page limit)
 */
import type { DeckPage, DeckProfile, DeckWidget } from "$lib/api/types";
import {
  columnsOf,
  defaultSizeForKind,
  findSpace,
  newUuid,
  orderedPages,
  updateWidget,
} from "$lib/deck/rules";
import { t } from "$lib/i18n/index.svelte";

const MAX_WIDGETS_PER_PAGE = 40;

export type PinPageStatus = "available" | "present" | "full";

export interface PinPageOption {
  page: DeckPage;
  isHome: boolean;
  isFlyout: boolean;
  alreadyPresent: boolean;
  hasSpace: boolean;
  disabled: boolean;
  status: PinPageStatus;
}

export interface PinWidgetResult {
  profile: DeckProfile | null;
  widgetId: string | null;
  pageName: string | null;
  error: string | null;
}

function normalizedItems(items?: readonly string[] | null): string[] | null {
  if (!Array.isArray(items) || items.length === 0) return null;
  return [...items];
}

/**
 * True when an existing widget on a page represents the same pinned control.
 * - Matches Kind + Target for single-target controls.
 * - For item-scoped pickers (e.g. a single-microphone `input-picker` with
 *   `Items: [micId]`), matches the exact `Items` list so individual mics and
 *   the full microphone picker are distinct.
 */
export function widgetMatchesPin(
  widget: DeckWidget,
  kind: string,
  target: string | null,
  items?: readonly string[] | null
): boolean {
  if (widget.Kind !== kind) return false;
  const wantItems = normalizedItems(items);
  const existingItems = normalizedItems(widget.Items);

  if (wantItems !== null) {
    if (!existingItems || existingItems.length !== wantItems.length) {
      return false;
    }
    return wantItems.every((id, idx) => existingItems[idx] === id);
  }

  if (kind === "output-picker" || kind === "input-picker" || kind === "audio-cycle") {
    if (existingItems !== null) return false;
  }

  return (widget.Target ?? null) === (target ?? null);
}

/** Check whether a page already holds the same control. */
export function pageHasPinnedControl(
  page: DeckPage,
  kind: string,
  target: string | null,
  items?: readonly string[] | null
): boolean {
  return page.Widgets.some((w) => widgetMatchesPin(w, kind, target, items));
}

/**
 * Return pages ordered with Home first, then remaining pages by Position,
 * annotated with tray badge, duplicate status, and space availability.
 */
export function evaluatePinPages(
  profile: DeckProfile,
  kind: string,
  target: string | null,
  items?: readonly string[] | null
): PinPageOption[] {
  const ordered = orderedPages(profile);
  const home = ordered.find((p) => p.Id === profile.HomePageId) ?? null;
  const rest = home ? ordered.filter((p) => p.Id !== home.Id) : ordered;
  const list = home ? [home, ...rest] : rest;

  return list.map((page) => {
    const isHome = page.Id === profile.HomePageId;
    const isFlyout = Boolean(profile.FlyoutPageId && page.Id === profile.FlyoutPageId);
    const alreadyPresent = pageHasPinnedControl(page, kind, target, items);
    const cols = columnsOf(profile, page);
    const { width, height } = defaultSizeForKind(kind, cols);
    const hasSpace =
      page.Widgets.length < MAX_WIDGETS_PER_PAGE &&
      findSpace(page, cols, width, height) !== null;
    const status: PinPageStatus = alreadyPresent
      ? "present"
      : !hasSpace
        ? "full"
        : "available";

    return {
      page,
      isHome,
      isFlyout,
      alreadyPresent,
      hasSpace,
      disabled: status !== "available",
      status,
    };
  });
}

/**
 * Pure mutation helper that pins a control onto `pageId`, rejecting duplicates
 * and full pages without modifying the input profile.
 */
export function pinControlToPage(
  profile: DeckProfile,
  pageId: string,
  kind: string,
  target: string | null,
  items?: readonly string[] | null
): PinWidgetResult {
  const page = profile.Pages.find((p) => p.Id === pageId);
  if (!page) {
    return {
      profile: null,
      widgetId: null,
      pageName: null,
      error: t("validation.missingPage"),
    };
  }

  if (pageHasPinnedControl(page, kind, target, items)) {
    return {
      profile: null,
      widgetId: null,
      pageName: page.Name,
      error: t("addFlow.alreadyOnPage"),
    };
  }

  const cols = columnsOf(profile, page);
  const { width, height } = defaultSizeForKind(kind, cols);
  const spot =
    page.Widgets.length < MAX_WIDGETS_PER_PAGE
      ? findSpace(page, cols, width, height)
      : null;
  if (!spot) {
    return {
      profile: null,
      widgetId: null,
      pageName: page.Name,
      error: t("deck.noSpacePin"),
    };
  }

  const normItems = normalizedItems(items);
  const widget: DeckWidget = {
    Id: newUuid(),
    Kind: kind,
    Title: "",
    X: spot.X,
    Y: spot.Y,
    Width: width,
    Height: height,
    Target: target,
    Text: kind === "note" ? "" : null,
    Accent: "auto",
    ...(normItems ? { Items: normItems } : {}),
  };

  const updated = updateWidget(profile, page.Id, widget);
  if (updated.error || !updated.profile) {
    return {
      profile: null,
      widgetId: null,
      pageName: page.Name,
      error: updated.error ?? t("deck.pinFailed"),
    };
  }

  return {
    profile: updated.profile,
    widgetId: widget.Id,
    pageName: page.Name,
    error: null,
  };
}
