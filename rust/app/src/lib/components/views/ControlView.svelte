<script lang="ts">
  import { onDestroy } from "svelte";
  import {
    consumePendingEditTarget,
    PENDING_EDIT_STORAGE_KEY,
  } from "$lib/api/client";
  import type { DeckPage, DeckProfile, DeckWidget, PresetCommand } from "$lib/api/types";
  import type { InstalledApp } from "$lib/api/launcher";
  import {
    canPlaceWidget,
    columnsOf,
    compactRepackPage,
    createFlyoutDraftPage,
    defaultSizeForKind,
    findSpace,
    getKindLabel,
    moveWidgetToPage,
    newUuid,
    orderedPages,
    removeWidget,
    resizePageColumns,
    updateWidget,
  } from "$lib/deck/rules";
  import { applyLayout, reflowPlace, reflowRemove } from "$lib/deck/reflow";
  import { reorderStackedWidget } from "$lib/deck/stacked";
  import {
    resolveAddStep,
    type TargetCandidate,
    type TargetEmptyLink,
  } from "$lib/deck/targets";
  import type { ApplyOptions } from "$lib/deck/session.svelte";
  import { displayPageName, formatTimeShort, t } from "$lib/i18n/index.svelte";
  import { systemTargetInfo } from "$lib/launcher/system-targets";
  import { appStore } from "$lib/state/app.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import ViewTopBar from "$lib/components/shell/ViewTopBar.svelte";
  import PageTabs from "$lib/components/PageTabs.svelte";
  import DeckGrid from "$lib/components/DeckGrid.svelte";
  import Inspector from "$lib/components/Inspector.svelte";
  import Palette from "$lib/components/Palette.svelte";
  import ControlContextMenu from "$lib/components/ControlContextMenu.svelte";
  import PageContextMenu from "$lib/components/PageContextMenu.svelte";
  import TargetChooserSheet, {
    type PresetChoice,
  } from "$lib/components/TargetChooserSheet.svelte";
  import LaunchPicker from "$lib/components/launcher/LaunchPicker.svelte";

  const session = appStore.deckSession;

  let windowWidth = $state(typeof window !== "undefined" ? window.innerWidth : 1200);
  let editing = $state(false);
  let isStacked = $state(false);
  let selectedWidgetId = $state<string | null>(null);
  let quickEditWidgetId = $state<string | null>(null);
  let sheetOpen = $state(false);
  let undoMenuOpen = $state(false);
  let flipDir = $state<"next" | "prev" | null>(null);
  let flipSeq = $state(0);
  let now = $state(new Date());

  type PendingAddState =
    | {
        mode: "list";
        kind: string;
        candidates: TargetCandidate[];
        emptyLink: TargetEmptyLink;
        dropCol?: number;
        dropRow?: number;
      }
    | {
        mode: "launch";
        dropCol?: number;
        dropRow?: number;
      }
    | {
        mode: "preset";
        dropCol?: number;
        dropRow?: number;
      };

  let pendingAdd = $state<PendingAddState | null>(null);

  let controlMenu = $state<{ widgetId: string; x: number; y: number } | null>(null);
  let pageMenu = $state<{ pageId: string; x: number; y: number } | null>(null);

  const isWide = $derived(windowWidth >= 860);
  const dockedInspector = $derived(editing && isWide);

  const activeProfile = $derived(appStore.deck);
  const pages = $derived(activeProfile ? orderedPages(activeProfile) : []);
  const currentPage = $derived.by<DeckPage | null>(() => {
    if (!activeProfile) return null;
    return (
      activeProfile.Pages.find((p) => p.Id === appStore.activePageId) ??
      activeProfile.Pages.find((p) => p.Id === activeProfile.HomePageId) ??
      activeProfile.Pages[0] ??
      null
    );
  });
  const currentColumns = $derived(
    activeProfile && currentPage ? columnsOf(activeProfile, currentPage) : 4
  );

  const inspectorWidgetId = $derived(editing ? selectedWidgetId : quickEditWidgetId);
  const inspectorWidget = $derived(
    currentPage && inspectorWidgetId
      ? currentPage.Widgets.find((w) => w.Id === inspectorWidgetId) ?? null
      : null
  );

  const menuWidget = $derived.by(() => {
    const m = controlMenu;
    const p = currentPage;
    if (!m || !p) return null;
    return p.Widgets.find((w) => w.Id === m.widgetId) ?? null;
  });
  const menuPage = $derived.by(() => {
    const m = pageMenu;
    if (!m) return null;
    return pages.find((p) => p.Id === m.pageId) ?? null;
  });
  const menuPageIndex = $derived(
    menuPage ? pages.findIndex((p) => p.Id === menuPage.Id) : -1
  );

  const saveStatusTooltip = $derived.by(() => {
    if (session.status === "saving") return t("deck.saveStatusSaving");
    if (session.status === "failed") {
      return t("deck.saveStatusFailed", {
        message: session.lastError ?? t("deck.saveFailed"),
      });
    }
    return t("deck.saveStatusSaved");
  });

  const undoTooltip = $derived(
    session.lastUndoLabel
      ? `${t("deck.undoNamed", { label: session.lastUndoLabel })} (Ctrl+Z)`
      : `${t("common.undo")} (Ctrl+Z)`
  );

  const redoTooltip = $derived(
    session.lastRedoLabel
      ? `${t("deck.redoNamed", { label: session.lastRedoLabel })} (Ctrl+Y)`
      : `${t("common.redo")} (Ctrl+Y)`
  );

  const timeText = $derived(formatTimeShort(now));
  const hasPerfWidget = $derived(
    Boolean(currentPage?.Widgets.some((w) => w.Kind === "performance"))
  );

  // Flush any pending coalesced text edit on unmount so it still reaches the save queue.
  onDestroy(() => {
    session.flushPending();
    if (editing) {
      session.endEditSession();
    }
  });

  // Handle ?edit=, cross-window flyout handoff, and in-app edit requests (from Settings).
  let checkedUrlEdit = false;
  $effect(() => {
    if (!appStore.deck) return;

    const inAppTarget = appStore.consumeInAppEditTarget();
    if (inAppTarget) {
      enterEditWithTarget(inAppTarget);
      return;
    }

    if (checkedUrlEdit) return;
    checkedUrlEdit = true;
    if (typeof window !== "undefined") {
      const pending = consumePendingEditTarget();
      if (pending) {
        enterEditWithTarget(pending);
        return;
      }
      const params = new URLSearchParams(window.location.search);
      const editParam = params.get("edit");
      if (params.has("edit") && editParam !== "0") {
        enterEditWithTarget(editParam && editParam.length > 0 ? editParam : "1");
      }
    }
  });

  // React when an already-open main window is focused by the tray flyout edit button.
  $effect(() => {
    if (typeof window === "undefined") return;
    const consumeIfReady = () => {
      if (!appStore.deck) return;
      const pending = consumePendingEditTarget();
      if (pending) {
        enterEditWithTarget(pending);
      }
    };
    const onStorage = (e: StorageEvent) => {
      if (e.key === PENDING_EDIT_STORAGE_KEY && e.newValue) {
        consumeIfReady();
      }
    };
    window.addEventListener("storage", onStorage);
    window.addEventListener("focus", consumeIfReady);
    return () => {
      window.removeEventListener("storage", onStorage);
      window.removeEventListener("focus", consumeIfReady);
    };
  });

  // Live clock and performance metric ticker (paused in edit mode).
  $effect(() => {
    if (editing) return;
    now = new Date();
    if (hasPerfWidget) {
      void appStore.sampleMetrics();
    }
    const timer = setInterval(() => {
      now = new Date();
      if (hasPerfWidget) {
        void appStore.sampleMetrics();
      }
    }, 2000);
    return () => clearInterval(timer);
  });

  function isEditableTarget(el: EventTarget | null): boolean {
    if (!(el instanceof HTMLElement)) return false;
    const tag = el.tagName;
    return (
      tag === "INPUT" ||
      tag === "TEXTAREA" ||
      tag === "SELECT" ||
      el.isContentEditable
    );
  }

  function closeInspectorSheet(): void {
    session.flushPending();
    sheetOpen = false;
    if (!editing) {
      quickEditWidgetId = null;
    }
  }

  function enterEditMode(): void {
    const profile = appStore.deck;
    if (!profile) return;
    controlMenu = null;
    pageMenu = null;
    undoMenuOpen = false;
    pendingAdd = null;
    quickEditWidgetId = null;

    if (!editing) {
      session.beginEditSession();
    }
    editing = true;
    const page =
      profile.Pages.find((p) => p.Id === appStore.activePageId) ??
      profile.Pages.find((p) => p.Id === profile.HomePageId) ??
      profile.Pages[0];
    selectedWidgetId = page?.Widgets[0]?.Id ?? null;
    sheetOpen = isWide;
  }

  function enterEditWithTarget(editParam: string): void {
    const profile = appStore.deck;
    if (!profile) return;
    controlMenu = null;
    pageMenu = null;
    undoMenuOpen = false;
    pendingAdd = null;
    quickEditWidgetId = null;

    if (editParam === "flyout") {
      if (profile.FlyoutPageId && profile.Pages.some((p) => p.Id === profile.FlyoutPageId)) {
        if (!editing) session.beginEditSession();
        editing = true;
        appStore.setActivePage(profile.FlyoutPageId);
        const page = profile.Pages.find((p) => p.Id === profile.FlyoutPageId);
        selectedWidgetId = page?.Widgets[0]?.Id ?? null;
        sheetOpen = isWide;
        return;
      }

      if (!editing) session.beginEditSession();

      let createdId = "";
      const res = session.apply(t("deck.opCreateTray"), (base) => {
        if (base.Pages.length >= 15) {
          throw new Error(t("validation.deckMeta"));
        }
        const trayPage = createFlyoutDraftPage(base);
        createdId = trayPage.Id;
        base.Pages.push(trayPage);
        base.FlyoutPageId = trayPage.Id;
      });
      if (!res.ok) {
        appStore.showToast(res.error ?? t("validation.deckMeta"), true);
        editing = true;
        sheetOpen = isWide;
        return;
      }

      const tray = res.profile.Pages.find((p) => p.Id === createdId);
      editing = true;
      if (tray) {
        appStore.setActivePage(tray.Id);
        selectedWidgetId = tray.Widgets[0]?.Id ?? null;
      }
      sheetOpen = isWide;
      return;
    }

    if (editParam !== "1" && profile.Pages.some((p) => p.Id === editParam)) {
      appStore.setActivePage(editParam);
    }
    enterEditMode();
  }

  function exitEditMode(): void {
    session.endEditSession();
    editing = false;
    selectedWidgetId = null;
    sheetOpen = false;
    pendingAdd = null;
    controlMenu = null;
    pageMenu = null;
    undoMenuOpen = false;
  }

  function handleUndo(): void {
    undoMenuOpen = false;
    if (!session.canUndo) return;
    const res = session.undo();
    if (!res.ok && res.error) {
      appStore.showToast(res.error, true);
      return;
    }
    appStore.showToast(t("deck.undone"));
  }

  /** Undo action for a toast: reverts only the operation that raised the toast. */
  function undoToastFor(id: number | null): () => void {
    return () => {
      if (id === null) return;
      const res = session.undoIfLatest(id);
      if (!res.ok) {
        if (res.error) appStore.showToast(res.error, true);
        return;
      }
      appStore.showToast(t("deck.undone"));
    };
  }

  function handleRedo(): void {
    undoMenuOpen = false;
    if (!session.canRedo) return;
    const res = session.redo();
    if (!res.ok && res.error) {
      appStore.showToast(res.error, true);
      return;
    }
    appStore.showToast(t("deck.redone"));
  }

  function handleRevertEditSession(): void {
    undoMenuOpen = false;
    if (!session.hasEditSessionChanges) return;
    const res = session.revertEditSession(t("deck.revertEditSession"));
    if (!res.ok) {
      appStore.showToast(res.error, true);
      return;
    }
    appStore.showToast(t("deck.revertedEditSession"));
  }

  function handleSelectPage(id: string, dir: "next" | "prev" | null): void {
    session.flushPending();
    appStore.setActivePage(id);
    flipDir = dir;
    flipSeq += 1;
    controlMenu = null;
    pageMenu = null;
    undoMenuOpen = false;
    if (editing && activeProfile) {
      const nextPage = activeProfile.Pages.find((p) => p.Id === id);
      selectedWidgetId = nextPage?.Widgets[0]?.Id ?? null;
      if (!dockedInspector) {
        sheetOpen = false;
      }
    } else {
      quickEditWidgetId = null;
      sheetOpen = false;
    }
  }

  function stepPage(delta: -1 | 1, wrap: boolean): void {
    if (pages.length <= 1 || !currentPage) return;
    const idx = pages.findIndex((p) => p.Id === currentPage.Id);
    if (idx < 0) return;
    let nextIdx = idx + delta;
    if (wrap) {
      nextIdx = (nextIdx + pages.length) % pages.length;
    } else {
      if (nextIdx < 0 || nextIdx >= pages.length) return;
    }
    handleSelectPage(pages[nextIdx].Id, delta > 0 ? "next" : "prev");
  }

  function handleKeyDown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      if (pendingAdd) {
        e.preventDefault();
        pendingAdd = null;
        return;
      }
      if (undoMenuOpen) {
        e.preventDefault();
        undoMenuOpen = false;
        return;
      }
      if (controlMenu) {
        e.preventDefault();
        controlMenu = null;
        return;
      }
      if (pageMenu) {
        e.preventDefault();
        pageMenu = null;
        return;
      }
      if (sheetOpen && !dockedInspector) {
        e.preventDefault();
        closeInspectorSheet();
        return;
      }
      if (editing) {
        e.preventDefault();
        exitEditMode();
      }
      return;
    }

    if (e.ctrlKey && !e.altKey && !e.metaKey && e.key === "Tab") {
      e.preventDefault();
      stepPage(e.shiftKey ? -1 : 1, true);
      return;
    }

    if (isEditableTarget(e.target)) return;

    // Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y work in Control in both normal and layout modes.
    if ((e.ctrlKey || e.metaKey) && !e.altKey) {
      const key = e.key.toLowerCase();
      if (key === "z" && !e.shiftKey) {
        if (session.canUndo) {
          e.preventDefault();
          handleUndo();
        }
        return;
      }
      if ((key === "z" && e.shiftKey) || (key === "y" && !e.shiftKey)) {
        if (session.canRedo) {
          e.preventDefault();
          handleRedo();
        }
        return;
      }
    }

    if (controlMenu || pageMenu || undoMenuOpen || pendingAdd) return;

    if (!e.ctrlKey && !e.altKey && !e.metaKey && !e.shiftKey) {
      if (e.key === "e" || e.key === "E") {
        if (!editing && !sheetOpen && appStore.deck) {
          e.preventDefault();
          enterEditMode();
        }
        return;
      }

      if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
        if (e.target instanceof HTMLElement && e.target.closest('[role="slider"]')) {
          return;
        }
        e.preventDefault();
        stepPage(e.key === "ArrowRight" ? 1 : -1, false);
      }
    }
  }

  function handleSelectWidget(id: string, _viaKeyboard: boolean): void {
    selectedWidgetId = id;
  }

  function handleOpenInspector(id: string): void {
    if (editing) {
      selectedWidgetId = id;
    } else {
      quickEditWidgetId = id;
    }
    sheetOpen = true;
  }

  function handleUpdateWidget(
    nextWidget: DeckWidget,
    opts?: ApplyOptions,
    label?: string
  ): string | null {
    if (!currentPage) return t("deck.notLoaded");
    const pageId = currentPage.Id;
    const res = session.apply(
      label ?? t("deck.opUpdateWidget"),
      (base) => {
        const updated = updateWidget(makeRoomFor(base, pageId, nextWidget), pageId, nextWidget);
        if (updated.error || !updated.profile) {
          throw new Error(updated.error ?? t("deck.invalidPosition"));
        }
        return updated.profile;
      },
      opts
    );
    if (!res.ok) {
      return res.error;
    }
    if (editing) {
      selectedWidgetId = nextWidget.Id;
    } else {
      quickEditWidgetId = nextWidget.Id;
    }
    return null;
  }

  /**
   * When an edit changes a widget's position or size, push the widgets it
   * would cover out of the way instead of rejecting the edit. Falls back to
   * `base` so updateWidget reports the usual error when there is no room.
   */
  function makeRoomFor(base: DeckProfile, pageId: string, next: DeckWidget): DeckProfile {
    const page = base.Pages.find((p) => p.Id === pageId);
    const old = page?.Widgets.find((w) => w.Id === next.Id);
    if (!page || !old) return base;
    if (
      old.X === next.X &&
      old.Y === next.Y &&
      old.Width === next.Width &&
      old.Height === next.Height
    ) {
      return base;
    }
    const res = reflowPlace(page.Widgets, columnsOf(base, page), next.Id, next);
    if (!res.ok || !res.changed) return base;
    return applyLayout(base, pageId, res.widgets).profile ?? base;
  }

  /**
   * After a widget leaves `pageId`, let the widgets under it rise into its
   * cells so removal doesn't leave a hole the user must tidy by hand. Part of
   * the same undo step as the removal. Falls back to `after` unchanged.
   */
  function closeGapLeftBy(
    before: DeckProfile,
    after: DeckProfile,
    pageId: string,
    widgetId: string
  ): DeckProfile {
    const page = before.Pages.find((p) => p.Id === pageId);
    if (!page) return after;
    const res = reflowRemove(page.Widgets, widgetId);
    if (!res.ok || !res.changed) return after;
    return applyLayout(after, pageId, res.widgets).profile ?? after;
  }

  function handleUpdateLayout(layout: DeckWidget[], movedId: string | null): void {
    if (!currentPage) return;
    const pageId = currentPage.Id;
    const res = session.apply(t("deck.opMoveResize"), (base) => {
      const updated = applyLayout(base, pageId, layout);
      if (updated.error || !updated.profile) {
        throw new Error(updated.error ?? t("deck.invalidPosition"));
      }
      return updated.profile;
    });
    if (!res.ok) {
      appStore.showToast(res.error || t("deck.invalidPosition"), true);
      return;
    }
    if (movedId) selectedWidgetId = movedId;
  }

  function handleRemoveWidget(widgetId: string): void {
    if (!currentPage) return;
    const pageId = currentPage.Id;
    const res = session.apply(t("deck.opRemoveWidget"), (base) => {
      const updated = removeWidget(base, pageId, widgetId);
      if (updated.error || !updated.profile) {
        throw new Error(updated.error ?? t("deck.removeFailed"));
      }
      return closeGapLeftBy(base, updated.profile, pageId, widgetId);
    });
    if (!res.ok) {
      appStore.showToast(res.error || t("deck.removeFailed"), true);
      return;
    }
    if (editing) {
      const updatedPage = res.profile.Pages.find((p) => p.Id === pageId);
      selectedWidgetId = updatedPage?.Widgets[0]?.Id ?? null;
      if (!dockedInspector) {
        sheetOpen = false;
      }
    } else {
      quickEditWidgetId = null;
      sheetOpen = false;
    }
    const removedUndoId = session.latestUndoId;
    appStore.showToast(t("deck.removed"), {
      durationMs: 6000,
      action: {
        label: t("common.undo"),
        onClick: undoToastFor(removedUndoId),
      },
    });
  }

  function handleContextChangeAccent(widget: DeckWidget, accent: string): void {
    if (!currentPage) return;
    const pageId = currentPage.Id;
    const res = session.apply(t("deck.opChangeColor"), (base) => {
      const updated = updateWidget(base, pageId, { ...widget, Accent: accent });
      if (updated.error || !updated.profile) {
        throw new Error(updated.error ?? t("errors.operationFailed"));
      }
      return updated.profile;
    });
    if (!res.ok) {
      appStore.showToast(res.error || t("errors.operationFailed"), true);
      return;
    }
    appStore.showToast(t("contextMenu.colorUpdated"));
  }

  function handleContextChangeTarget(widget: DeckWidget, targetId: string): void {
    if (!currentPage) return;
    const pageId = currentPage.Id;
    const res = session.apply(t("deck.opChangeTarget"), (base) => {
      const updated = updateWidget(base, pageId, { ...widget, Target: targetId });
      if (updated.error || !updated.profile) {
        throw new Error(updated.error ?? t("errors.operationFailed"));
      }
      return updated.profile;
    });
    if (!res.ok) {
      appStore.showToast(res.error || t("errors.operationFailed"), true);
      return;
    }
    appStore.showToast(t("contextMenu.targetUpdated"));
  }

  function handleMoveWidgetToPage(widget: DeckWidget, targetPageId: string): void {
    if (!activeProfile || !currentPage) return;
    const pageId = currentPage.Id;
    const targetPage = activeProfile.Pages.find((p) => p.Id === targetPageId);
    const targetName = targetPage ? displayPageName(targetPage.Name) : "";

    const res = session.apply(t("deck.opMoveToPage"), (base) => {
      const updated = moveWidgetToPage(base, pageId, targetPageId, widget.Id);
      if (updated.error || !updated.profile) {
        throw new Error(
          targetName ? t("contextMenu.noSpaceTargetPage", { page: targetName }) : t("deck.noSpace")
        );
      }
      return closeGapLeftBy(base, updated.profile, pageId, widget.Id);
    });
    if (!res.ok) {
      appStore.showToast(res.error || t("deck.noSpace"), true);
      return;
    }
    if (editing && selectedWidgetId === widget.Id) {
      const updatedPage = res.profile.Pages.find((p) => p.Id === pageId);
      selectedWidgetId = updatedPage?.Widgets[0]?.Id ?? null;
      if (!selectedWidgetId && !dockedInspector) {
        sheetOpen = false;
      }
    } else if (!editing && quickEditWidgetId === widget.Id) {
      quickEditWidgetId = null;
      sheetOpen = false;
    }
    appStore.showToast(t("contextMenu.movedToPage", { page: targetName }));
  }

  function handleMoveStacked(widgetId: string, delta: -1 | 1): void {
    if (!currentPage) return;
    const pageId = currentPage.Id;
    const res = session.apply(t("deck.opMoveResize"), (base) => {
      const idx = base.Pages.findIndex((p) => p.Id === pageId);
      if (idx < 0) throw new Error(t("validation.missingPage"));
      const cols = columnsOf(base, base.Pages[idx]);
      const reordered = reorderStackedWidget(base.Pages[idx], cols, widgetId, delta);
      if (reordered.error || !reordered.page) {
        throw new Error(reordered.error ?? t("deck.invalidPosition"));
      }
      if (!reordered.changed) return;
      base.Pages[idx] = reordered.page;
    });
    if (!res.ok) {
      appStore.showToast(res.error || t("deck.invalidPosition"), true);
      return;
    }
    selectedWidgetId = widgetId;
  }

  function commitAddWidget(spec: {
    kind: string;
    target: string | null;
    title?: string;
    command?: PresetCommand;
    value?: number;
    dropCol?: number;
    dropRow?: number;
  }): void {
    if (!currentPage) return;
    const pageId = currentPage.Id;
    let createdWidgetId = "";

    const res = session.apply(t("deck.opAddWidget"), (base) => {
      const page = base.Pages.find((p) => p.Id === pageId);
      if (!page) throw new Error(t("validation.missingPage"));
      const cols = columnsOf(base, page);
      const { width, height } = defaultSizeForKind(spec.kind, cols);

      let placement: { X: number; Y: number } | null = null;
      if (spec.dropCol !== undefined && spec.dropRow !== undefined) {
        const clampedX = Math.max(0, Math.min(cols - width, spec.dropCol));
        const clampedY = Math.max(0, spec.dropRow);
        if (
          canPlaceWidget(page, cols, {
            X: clampedX,
            Y: clampedY,
            Width: width,
            Height: height,
          })
        ) {
          placement = { X: clampedX, Y: clampedY };
        }
      }
      if (!placement) {
        placement = findSpace(page, cols, width, height);
      }
      if (!placement) {
        throw new Error(t("deck.noSpace"));
      }

      const widget: DeckWidget = {
        Id: newUuid(),
        Kind: spec.kind,
        Title: spec.title ?? "",
        X: placement.X,
        Y: placement.Y,
        Width: width,
        Height: height,
        Target: spec.target,
        Text: spec.kind === "note" ? t("deck.defaultNoteText") : null,
        Accent: "auto",
        ...(spec.command ? { Command: spec.command } : {}),
        ...(spec.value !== undefined ? { Value: spec.value } : {}),
      };

      createdWidgetId = widget.Id;
      const updated = updateWidget(base, pageId, widget);
      if (updated.error || !updated.profile) {
        throw new Error(updated.error ?? t("deck.addFailed"));
      }
      return updated.profile;
    });

    if (!res.ok) {
      appStore.showToast(res.error || t("deck.addFailed"), true);
      return;
    }
    if (createdWidgetId) {
      selectedWidgetId = createdWidgetId;
      sheetOpen = true;
    }
    appStore.showToast(t("deck.added", { name: getKindLabel(spec.kind) }));
  }

  function addWidgetOfKind(kind: string, dropCol?: number, dropRow?: number): void {
    if (!currentPage || !appStore.devices) return;
    const { width, height } = defaultSizeForKind(kind, currentColumns);
    if (!findSpace(currentPage, currentColumns, width, height)) {
      appStore.showToast(t("deck.noSpace"), true);
      return;
    }

    const step = resolveAddStep(kind, appStore.devices);
    if (step.action === "place") {
      commitAddWidget({ kind, target: step.target, dropCol, dropRow });
      return;
    }
    if (step.action === "choose-launch") {
      pendingAdd = { mode: "launch", dropCol, dropRow };
      return;
    }
    if (step.action === "choose-preset") {
      pendingAdd = { mode: "preset", dropCol, dropRow };
      return;
    }
    pendingAdd = {
      mode: "list",
      kind,
      candidates: step.candidates,
      emptyLink: step.emptyLink,
      dropCol,
      dropRow,
    };
  }

  function handlePendingTargetPick(targetId: string): void {
    const req = pendingAdd;
    if (!req || req.mode !== "list") return;
    pendingAdd = null;
    commitAddWidget({
      kind: req.kind,
      target: targetId,
      dropCol: req.dropCol,
      dropRow: req.dropRow,
    });
  }

  function handlePendingLaunchPick(app: InstalledApp): void {
    const req = pendingAdd;
    if (!req || req.mode !== "launch") return;
    pendingAdd = null;
    const title = systemTargetInfo(app.Target) ? "" : app.Name.slice(0, 60);
    commitAddWidget({
      kind: "launch",
      target: app.Target,
      title,
      dropCol: req.dropCol,
      dropRow: req.dropRow,
    });
  }

  function handlePendingPresetConfirm(choice: PresetChoice): void {
    const req = pendingAdd;
    if (!req || req.mode !== "preset") return;
    pendingAdd = null;
    commitAddWidget({
      kind: "preset",
      target: choice.target,
      command: choice.command,
      value: choice.value,
      dropCol: req.dropCol,
      dropRow: req.dropRow,
    });
  }

  function handlePendingNavigateEmpty(view: "devices" | "automate", section: string): void {
    pendingAdd = null;
    exitEditMode();
    appStore.navigate(view, section);
  }

  function handleCompactRepack(): void {
    if (!currentPage) return;
    const pageId = currentPage.Id;
    const res = session.apply(t("deck.opCompact"), (base) => {
      const idx = base.Pages.findIndex((p) => p.Id === pageId);
      if (idx < 0) throw new Error(t("validation.missingPage"));
      const cols = columnsOf(base, base.Pages[idx]);
      const packed = compactRepackPage(base.Pages[idx], cols);
      if (packed.error || !packed.page) {
        throw new Error(packed.error ?? t("deck.compactFailed"));
      }
      base.Pages[idx] = packed.page;
    });
    if (!res.ok) {
      appStore.showToast(res.error || t("deck.compactFailed"), true);
      return;
    }
    appStore.showToast(t("deck.compacted"));
  }

  function handleAddPage(): void {
    if (!activeProfile) return;
    let newPageId = "";
    const res = session.apply(t("deck.opAddPage"), (base) => {
      const usedPositions = new Set(base.Pages.map((p) => p.Position));
      let nextPos =
        base.Pages.length > 0 ? Math.max(...base.Pages.map((p) => p.Position)) + 1 : 0;
      if (nextPos > 99 || usedPositions.has(nextPos)) {
        nextPos = 0;
        while (usedPositions.has(nextPos) && nextPos < 99) {
          nextPos += 1;
        }
      }
      const newPage: DeckPage = {
        Id: newUuid(),
        Name: t("deck.defaultPageName", { n: base.Pages.length + 1 }),
        Position: nextPos,
        Columns: 4,
        Widgets: [],
      };
      newPageId = newPage.Id;
      base.Pages.push(newPage);
    });
    if (!res.ok) {
      appStore.showToast(res.error, true);
      return;
    }
    appStore.setActivePage(newPageId);
    selectedWidgetId = null;
    appStore.showToast(t("deck.pageAdded"));
  }

  // Page operations work identically in both normal and layout modes.
  function handleRenamePage(pageId: string, name: string): string | null {
    const res = session.apply(t("deck.opRenamePage"), (base) => {
      const target = base.Pages.find((p) => p.Id === pageId);
      if (!target) throw new Error(t("validation.missingPage"));
      target.Name = name;
    });
    if (!res.ok) return res.error;
    appStore.showToast(t("deck.pageUpdated"));
    return null;
  }

  function handleSetPageColumns(pageId: string, cols: number): string | null {
    const res = session.apply(t("deck.opSetColumns"), (base) => {
      const idx = base.Pages.findIndex((p) => p.Id === pageId);
      if (idx < 0) throw new Error(t("validation.missingPage"));
      const resized = resizePageColumns(base.Pages[idx], cols);
      if (resized.error || !resized.page) {
        throw new Error(resized.error ?? t("validation.pageCols", { min: 2, max: 8 }));
      }
      base.Pages[idx] = resized.page;
    });
    if (!res.ok) return res.error;
    appStore.showToast(t("deck.pageUpdated"));
    return null;
  }

  function handleReorderPage(pageId: string, delta: -1 | 1): void {
    const res = session.apply(t("deck.opReorderPage"), (base) => {
      const ordered = orderedPages(base);
      const idx = ordered.findIndex((p) => p.Id === pageId);
      const targetIdx = idx + delta;
      if (idx < 0 || targetIdx < 0 || targetIdx >= ordered.length) return;

      const orderedIds = ordered.map((p) => p.Id);
      const [moved] = orderedIds.splice(idx, 1);
      orderedIds.splice(targetIdx, 0, moved);

      for (let i = 0; i < orderedIds.length; i++) {
        const p = base.Pages.find((item) => item.Id === orderedIds[i]);
        if (p) p.Position = i;
      }
    });
    if (!res.ok) {
      appStore.showToast(res.error, true);
    }
  }

  function handleSetHomePage(pageId: string): void {
    if (!activeProfile || activeProfile.HomePageId === pageId) return;
    const res = session.apply(t("deck.opSetHome"), (base) => {
      base.HomePageId = pageId;
    });
    if (!res.ok) {
      appStore.showToast(res.error, true);
      return;
    }
    appStore.showToast(t("deck.pageUpdated"));
  }

  function handleToggleFlyoutPage(pageId: string): void {
    const res = session.apply(t("deck.opSetTray"), (base) => {
      if (base.FlyoutPageId === pageId) {
        delete base.FlyoutPageId;
      } else {
        base.FlyoutPageId = pageId;
      }
    });
    if (!res.ok) {
      appStore.showToast(res.error, true);
      return;
    }
    appStore.showToast(t("settings.trayUpdated"));
  }

  function handleDeletePage(pageId: string): void {
    if (!activeProfile || activeProfile.Pages.length <= 1) return;
    const res = session.apply(t("deck.opDeletePage"), (base) => {
      if (base.Pages.length <= 1) {
        throw new Error(t("validation.deckMeta"));
      }
      const remaining = base.Pages.filter((p) => p.Id !== pageId).sort(
        (a, b) => a.Position - b.Position
      );
      base.Pages = remaining;
      if (base.HomePageId === pageId) {
        base.HomePageId = remaining[0].Id;
      }
      if (base.FlyoutPageId === pageId) {
        delete base.FlyoutPageId;
      }
    });
    if (!res.ok) {
      appStore.showToast(res.error, true);
      return;
    }
    if (appStore.activePageId === pageId) {
      const nextPage = orderedPages(res.profile)[0];
      if (nextPage) {
        appStore.setActivePage(nextPage.Id);
        selectedWidgetId = nextPage.Widgets[0]?.Id ?? null;
      }
    }
    const deletedUndoId = session.latestUndoId;
    appStore.showToast(t("deck.pageDeleted"), {
      durationMs: 6000,
      action: {
        label: t("common.undo"),
        onClick: undoToastFor(deletedUndoId),
      },
    });
  }
</script>

<svelte:window bind:innerWidth={windowWidth} onkeydown={handleKeyDown} />

<section class={["control-view", { "is-editing": editing }]} aria-label={t("header.panelAria")}>
  <ViewTopBar title={t("nav.control")} hideTitleNarrow={true} accentBorder={editing}>
    {#snippet leading()}
      {#if pages.length > 0}
        <PageTabs
          {pages}
          activePageId={currentPage?.Id ?? ""}
          homePageId={activeProfile?.HomePageId ?? ""}
          flyoutPageId={activeProfile?.FlyoutPageId ?? null}
          onSelectPage={handleSelectPage}
          onAddPage={handleAddPage}
          onPageContextMenu={(page, x, y) => {
            controlMenu = null;
            undoMenuOpen = false;
            pageMenu = { pageId: page.Id, x, y };
          }}
        />
      {/if}
    {/snippet}

    {#snippet actions()}
      {#if !editing}
        {#if session.status !== "idle"}
          <button
            type="button"
            class="save-indicator"
            title={saveStatusTooltip}
            aria-label={saveStatusTooltip}
            disabled={session.status !== "failed"}
            onclick={() => {
              if (session.status === "failed") void session.retry();
            }}
          >
            <span
              class={[
                "save-dot",
                {
                  "is-saving": session.status === "saving",
                  "is-failed": session.status === "failed",
                },
              ]}
              aria-hidden="true"
            ></span>
          </button>
        {/if}

        <span class="header-time tabular" aria-label={t("header.currentTime")}>{timeText}</span>

        <button
          type="button"
          class="edit-btn"
          title={`${t("header.editPanel")} (E)`}
          aria-label={t("header.editPanel")}
          disabled={!appStore.deck}
          onclick={enterEditMode}
        >
          <Icon name="edit" size="sm" />
          <span class="hide-narrow">{t("common.edit")}</span>
        </button>
      {:else}
        <button
          type="button"
          class="save-indicator"
          title={saveStatusTooltip}
          aria-label={saveStatusTooltip}
          disabled={session.status !== "failed"}
          onclick={() => {
            if (session.status === "failed") void session.retry();
          }}
        >
          <span
            class={[
              "save-dot",
              {
                "is-saving": session.status === "saving",
                "is-failed": session.status === "failed",
              },
            ]}
            aria-hidden="true"
          ></span>
        </button>

        <div class="history-group">
          <button
            type="button"
            class="history-btn"
            title={undoTooltip}
            aria-label={undoTooltip}
            disabled={!session.canUndo}
            onclick={handleUndo}
          >
            <Icon name="undo" size="sm" />
          </button>

          <button
            type="button"
            class={["history-btn", "history-btn--menu", { "is-active": undoMenuOpen }]}
            title={t("deck.undoMenu")}
            aria-label={t("deck.undoMenu")}
            aria-haspopup="menu"
            aria-expanded={undoMenuOpen}
            onclick={() => (undoMenuOpen = !undoMenuOpen)}
          >
            <Icon name="chevron-down" size="xs" />
          </button>

          <button
            type="button"
            class="history-btn"
            title={redoTooltip}
            aria-label={redoTooltip}
            disabled={!session.canRedo}
            onclick={handleRedo}
          >
            <Icon name="redo" size="sm" />
          </button>

          {#if undoMenuOpen}
            <button
              type="button"
              class="undo-menu-backdrop"
              aria-label={t("header.closeMenu")}
              onclick={() => (undoMenuOpen = false)}
            ></button>

            <div class="undo-menu" role="menu" aria-label={t("deck.undoMenu")}>
              {#if session.canUndo}
                <button
                  type="button"
                  class="undo-menu__item"
                  role="menuitem"
                  onclick={handleUndo}
                >
                  <Icon name="undo" size="xs" />
                  <span>
                    {session.lastUndoLabel
                      ? t("deck.undoNamed", { label: session.lastUndoLabel })
                      : t("common.undo")}
                  </span>
                </button>
                <div class="undo-menu__divider" role="separator"></div>
              {/if}

              <button
                type="button"
                class="undo-menu__item undo-menu__item--warn"
                role="menuitem"
                disabled={!session.hasEditSessionChanges}
                onclick={handleRevertEditSession}
              >
                <Icon name="refresh" size="xs" />
                <span>{t("deck.revertEditSession")}</span>
              </button>
            </div>
          {/if}
        </div>

        <button
          type="button"
          class="edit-btn"
          title={t("header.compactLayoutTitle")}
          onclick={handleCompactRepack}
        >
          <Icon name="compact" size="sm" />
          <span class="hide-narrow">{t("header.compactLayout")}</span>
        </button>

        <button
          type="button"
          class={["header-icon-btn", { "is-active": sheetOpen }]}
          title={t("header.inspector")}
          aria-label={t("header.openInspector")}
          disabled={!selectedWidgetId && !dockedInspector}
          onclick={() => (sheetOpen = !sheetOpen)}
        >
          <Icon name="sliders" size="sm" />
        </button>

        <button
          type="button"
          class="edit-btn edit-btn--primary"
          onclick={exitEditMode}
        >
          {t("common.done")}
        </button>
      {/if}
    {/snippet}
  </ViewTopBar>

  {#if editing && isStacked}
    <div class="narrow-hint" role="note">
      <Icon name="arrow-up" size="xs" />
      <span>{t("addFlow.narrowReorderHint")}</span>
    </div>
  {/if}

  <div class="control-workspace">
    <main
      class={[
        "control-canvas-wrap",
        { "has-bottom-sheet": editing && !dockedInspector && sheetOpen },
      ]}
    >
      {#if appStore.loading && !appStore.devices}
        <div class="loading-box">{t("deck.connecting")}</div>
      {:else if currentPage && appStore.devices}
        <DeckGrid
          page={currentPage}
          profile={activeProfile}
          columns={currentColumns}
          devices={appStore.devices}
          metrics={appStore.metrics}
          metricsError={appStore.metricsError}
          {now}
          {editing}
          {selectedWidgetId}
          highlightedWidgetId={appStore.highlightedWidgetId}
          {flipDir}
          {flipSeq}
          onSelectWidget={handleSelectWidget}
          onOpenInspector={handleOpenInspector}
          onContextMenu={(widget, x, y) => {
            pageMenu = null;
            undoMenuOpen = false;
            controlMenu = { widgetId: widget.Id, x, y };
          }}
          onUpdateWidget={(w) => {
            const err = handleUpdateWidget(w, undefined, t("deck.opMoveResize"));
            if (err) appStore.showToast(err, true);
          }}
          onUpdateLayout={(layout, movedId) => handleUpdateLayout(layout, movedId)}
          onMoveStacked={handleMoveStacked}
          onStackedChange={(val) => (isStacked = val)}
          onDropKind={(kind, col, row) => addWidgetOfKind(kind, col, row)}
          onReject={(msg) => appStore.showToast(msg, true)}
        />
      {/if}
    </main>

    {#if appStore.devices}
      <Inspector
        widget={inspectorWidget}
        columns={currentColumns}
        devices={appStore.devices}
        {pages}
        currentPageId={currentPage?.Id ?? ""}
        homePageId={activeProfile?.HomePageId ?? ""}
        flyoutPageId={activeProfile?.FlyoutPageId ?? null}
        {editing}
        docked={dockedInspector}
        {sheetOpen}
        onCloseSheet={closeInspectorSheet}
        onUpdateWidget={(w, opts) => handleUpdateWidget(w, opts)}
        onMoveToPage={(targetPageId) => {
          if (inspectorWidget) handleMoveWidgetToPage(inspectorWidget, targetPageId);
        }}
        onRemoveWidget={handleRemoveWidget}
      />
    {/if}
  </div>

  {#if editing}
    <Palette onAddKind={(kind) => addWidgetOfKind(kind)} />
  {/if}

  {#if pendingAdd && appStore.devices}
    {#if pendingAdd.mode === "launch"}
      <LaunchPicker
        onPick={handlePendingLaunchPick}
        onClose={() => (pendingAdd = null)}
      />
    {:else if pendingAdd.mode === "preset"}
      <TargetChooserSheet
        mode="preset"
        kind="preset"
        devices={appStore.devices}
        onConfirmPreset={handlePendingPresetConfirm}
        onNavigateEmpty={handlePendingNavigateEmpty}
        onCancel={() => (pendingAdd = null)}
      />
    {:else}
      <TargetChooserSheet
        mode="list"
        kind={pendingAdd.kind}
        devices={appStore.devices}
        candidates={pendingAdd.candidates}
        emptyLink={pendingAdd.emptyLink}
        onPickTarget={handlePendingTargetPick}
        onNavigateEmpty={handlePendingNavigateEmpty}
        onCancel={() => (pendingAdd = null)}
      />
    {/if}
  {/if}

  {#if controlMenu && menuWidget && currentPage && appStore.devices}
    <ControlContextMenu
      widget={menuWidget}
      x={controlMenu.x}
      y={controlMenu.y}
      {pages}
      currentPageId={currentPage.Id}
      devices={appStore.devices}
      onEdit={() => menuWidget && handleOpenInspector(menuWidget.Id)}
      onChangeAccent={(accent) => menuWidget && handleContextChangeAccent(menuWidget, accent)}
      onChangeTarget={(targetId) => menuWidget && handleContextChangeTarget(menuWidget, targetId)}
      onMoveToPage={(targetPageId) =>
        menuWidget && handleMoveWidgetToPage(menuWidget, targetPageId)
      }
      onRemove={() => menuWidget && handleRemoveWidget(menuWidget.Id)}
      onClose={() => (controlMenu = null)}
    />
  {/if}

  {#if pageMenu && menuPage && activeProfile}
    <PageContextMenu
      page={menuPage}
      pageIndex={menuPageIndex}
      pageCount={pages.length}
      defaultColumns={activeProfile.Columns}
      isHome={menuPage.Id === activeProfile.HomePageId}
      isFlyout={Boolean(activeProfile.FlyoutPageId && menuPage.Id === activeProfile.FlyoutPageId)}
      x={pageMenu.x}
      y={pageMenu.y}
      onRename={(name) => (menuPage ? handleRenamePage(menuPage.Id, name) : null)}
      onSetColumns={(cols) => (menuPage ? handleSetPageColumns(menuPage.Id, cols) : null)}
      onReorder={(delta) => menuPage && handleReorderPage(menuPage.Id, delta)}
      onSetHome={() => menuPage && handleSetHomePage(menuPage.Id)}
      onToggleFlyout={() => menuPage && handleToggleFlyoutPage(menuPage.Id)}
      onDelete={() => menuPage && handleDeletePage(menuPage.Id)}
      onClose={() => (pageMenu = null)}
    />
  {/if}
</section>

<style>
  .control-view {
    flex: 1;
    min-height: 0;
    width: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-canvas);
    overflow: hidden;
  }

  .control-workspace {
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
    position: relative;
  }

  .narrow-hint {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 12px;
    background: var(--ochre-tint);
    border-bottom: 1px solid color-mix(in srgb, var(--ochre) 32%, var(--border-subtle));
    color: var(--ochre);
    font-size: var(--type-micro);
    font-weight: 500;
    line-height: 1.3;
    flex-shrink: 0;
  }

  .control-canvas-wrap {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: var(--content-pad);
  }

  .control-canvas-wrap.has-bottom-sheet {
    padding-bottom: 56vh;
  }

  .loading-box {
    max-width: 280px;
    margin: 40px auto;
    text-align: center;
    color: var(--text-muted);
    font-size: var(--type-caption);
  }

  .header-time {
    font-size: 12px;
    color: var(--text-muted);
    padding: 0 4px;
    user-select: none;
    white-space: nowrap;
  }

  .save-indicator {
    width: 24px;
    height: 24px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .save-indicator:disabled {
    cursor: default;
  }

  .save-indicator:not(:disabled):hover {
    background: var(--danger-tint);
  }

  .save-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--sage);
    transition: background-color var(--dur-state) var(--ease-snap);
  }

  .save-dot.is-saving {
    background: var(--ochre);
    animation: savePulse 900ms ease-in-out infinite;
  }

  .save-dot.is-failed {
    background: var(--danger);
  }

  @keyframes savePulse {
    0%,
    100% {
      opacity: 1;
    }
    50% {
      opacity: 0.35;
    }
  }

  .history-group {
    position: relative;
    display: inline-flex;
    align-items: center;
    padding: 2px;
    border-radius: 6px;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }

  /* 32 px keeps undo/redo an easy target during editing while the group
     (with padding and border) still fits the 44 px top bar. */
  .history-btn {
    width: 32px;
    height: 32px;
    border-radius: 4px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .history-btn--menu {
    width: 22px;
  }

  .history-btn:hover:not(:disabled),
  .history-btn.is-active {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .history-btn:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }

  .undo-menu-backdrop {
    position: fixed;
    inset: 0;
    z-index: 48;
    cursor: default;
  }

  .undo-menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    min-width: 224px;
    padding: 5px;
    border-radius: var(--radius-control);
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    box-shadow: var(--elev-float);
    display: flex;
    flex-direction: column;
    gap: 2px;
    z-index: 52;
  }

  .undo-menu__item {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    padding: 0 9px;
    border-radius: 5px;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-primary);
    text-align: left;
    white-space: nowrap;
  }

  .undo-menu__item:hover:not(:disabled) {
    background: var(--bg-hover);
  }

  .undo-menu__item--warn {
    color: var(--ochre);
  }

  .undo-menu__item--warn:hover:not(:disabled) {
    background: var(--ochre-tint);
  }

  .undo-menu__item:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .undo-menu__divider {
    height: 1px;
    margin: 3px 6px;
    background: var(--border-subtle);
  }

  .header-icon-btn {
    width: 32px;
    height: 32px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .header-icon-btn:hover:not(:disabled),
  .header-icon-btn.is-active {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .header-icon-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .edit-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    height: 32px;
    padding: 0 10px;
    border-radius: 6px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-raised);
    color: var(--text-primary);
    font-size: var(--type-caption);
    font-weight: 500;
    white-space: nowrap;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      border-color var(--dur-state) var(--ease-snap);
  }

  .edit-btn:hover:not(:disabled) {
    background: var(--bg-hover);
    border-color: var(--border-strong);
  }

  .edit-btn--primary {
    background: var(--accent-solid);
    border-color: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  .edit-btn--primary:hover:not(:disabled) {
    background: var(--accent-solid-hover);
    border-color: var(--accent-solid-hover);
  }

  .edit-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  @media (max-width: 560px) {
    .hide-narrow {
      display: none;
    }

    .edit-btn {
      padding: 0 8px;
    }

    .control-canvas-wrap {
      padding: 8px;
    }
  }
</style>
