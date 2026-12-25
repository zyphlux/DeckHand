<script lang="ts">
  import {
    consumePendingEditTarget,
    PENDING_EDIT_STORAGE_KEY,
  } from "$lib/api/client";
  import type { DeckPage, DeckProfile, DeckWidget } from "$lib/api/types";
  import {
    canPlaceWidget,
    cloneProfile,
    columnsOf,
    compactRepackPage,
    createFlyoutDraftPage,
    defaultSizeForKind,
    findSpace,
    getKindLabel,
    moveWidgetToPage,
    newUuid,
    normalizeLegacyAccents,
    orderedPages,
    removeWidget,
    updateWidget,
    validateDeck,
  } from "$lib/deck/rules";
  import { displayPageName, formatTimeShort, hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import { createInlineConfirm } from "$lib/ui/confirm.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import ViewTopBar from "$lib/components/shell/ViewTopBar.svelte";
  import PageTabs from "$lib/components/PageTabs.svelte";
  import DeckGrid from "$lib/components/DeckGrid.svelte";
  import Inspector from "$lib/components/Inspector.svelte";
  import Palette from "$lib/components/Palette.svelte";
  import ControlContextMenu from "$lib/components/ControlContextMenu.svelte";
  import PageContextMenu from "$lib/components/PageContextMenu.svelte";

  let editing = $state(false);
  let draft = $state<DeckProfile | null>(null);
  let initialDraftJson = $state("");
  let selectedWidgetId = $state<string | null>(null);
  let quickEditWidgetId = $state<string | null>(null);
  let sheetOpen = $state(false);
  let saving = $state(false);
  let flipDir = $state<"next" | "prev" | null>(null);
  let flipSeq = $state(0);
  let now = $state(new Date());

  let controlMenu = $state<{ widgetId: string; x: number; y: number } | null>(null);
  let pageMenu = $state<{ pageId: string; x: number; y: number } | null>(null);

  const discardConfirm = createInlineConfirm();
  let quickSaveTimer: ReturnType<typeof setTimeout> | null = null;
  let pendingQuickProfile: DeckProfile | null = null;

  const activeProfile = $derived(editing && draft ? draft : appStore.deck);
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

  const draftDirty = $derived(
    editing && draft !== null && JSON.stringify(draft) !== initialDraftJson
  );

  const timeText = $derived(formatTimeShort(now));
  const hasPerfWidget = $derived(
    Boolean(currentPage?.Widgets.some((w) => w.Kind === "performance"))
  );

  $effect(() => {
    appStore.controlEditDirty = draftDirty;
    return () => {
      appStore.controlEditDirty = false;
    };
  });

  // Clean up any pending debounced quick-save timer on unmount.
  $effect(() => {
    return () => {
      if (quickSaveTimer !== null) {
        clearTimeout(quickSaveTimer);
        quickSaveTimer = null;
      }
      if (pendingQuickProfile) {
        const toSave = pendingQuickProfile;
        pendingQuickProfile = null;
        void appStore.saveDeck(toSave);
      }
    };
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

  function flushQuickSave(): void {
    if (quickSaveTimer !== null) {
      clearTimeout(quickSaveTimer);
      quickSaveTimer = null;
    }
    if (pendingQuickProfile) {
      const toSave = pendingQuickProfile;
      pendingQuickProfile = null;
      void appStore.saveDeck(toSave).catch((err) => {
        appStore.showToast(
          err instanceof Error ? hostError(null, err.message) : t("deck.saveFailed"),
          true
        );
      });
    }
  }

  function closeInspectorSheet(): void {
    flushQuickSave();
    sheetOpen = false;
    if (!editing) {
      quickEditWidgetId = null;
    }
  }

  function enterEditMode(): void {
    if (!appStore.deck) return;
    flushQuickSave();
    controlMenu = null;
    pageMenu = null;
    quickEditWidgetId = null;
    discardConfirm.clear();

    const next = normalizeLegacyAccents(appStore.deck);
    draft = next;
    initialDraftJson = JSON.stringify(next);
    editing = true;
    sheetOpen = false;
    const page =
      next.Pages.find((p) => p.Id === appStore.activePageId) ??
      next.Pages.find((p) => p.Id === next.HomePageId) ??
      next.Pages[0];
    selectedWidgetId = page?.Widgets[0]?.Id ?? null;
  }

  function enterEditWithTarget(editParam: string): void {
    if (!appStore.deck) return;
    flushQuickSave();
    controlMenu = null;
    pageMenu = null;
    quickEditWidgetId = null;
    discardConfirm.clear();

    if (editParam === "flyout") {
      const base = editing && draft ? cloneProfile(draft) : normalizeLegacyAccents(appStore.deck);
      if (base.FlyoutPageId && base.Pages.some((p) => p.Id === base.FlyoutPageId)) {
        if (!editing) initialDraftJson = JSON.stringify(base);
        draft = base;
        editing = true;
        sheetOpen = false;
        appStore.setActivePage(base.FlyoutPageId);
        const page = base.Pages.find((p) => p.Id === base.FlyoutPageId);
        selectedWidgetId = page?.Widgets[0]?.Id ?? null;
        return;
      }
      if (base.Pages.length >= 15) {
        appStore.showToast(t("validation.deckMeta"), true);
        if (!editing) enterEditMode();
        return;
      }
      const beforeJson = JSON.stringify(base);
      const trayPage = createFlyoutDraftPage(base);
      base.Pages.push(trayPage);
      base.FlyoutPageId = trayPage.Id;
      if (!editing) initialDraftJson = beforeJson;
      draft = base;
      editing = true;
      sheetOpen = false;
      appStore.setActivePage(trayPage.Id);
      selectedWidgetId = trayPage.Widgets[0]?.Id ?? null;
      return;
    }

    if (editing && draft) {
      if (editParam !== "1" && draft.Pages.some((p) => p.Id === editParam)) {
        appStore.setActivePage(editParam);
        const page = draft.Pages.find((p) => p.Id === editParam);
        selectedWidgetId = page?.Widgets[0]?.Id ?? null;
        sheetOpen = false;
      }
      return;
    }

    if (editParam !== "1" && appStore.deck.Pages.some((p) => p.Id === editParam)) {
      appStore.setActivePage(editParam);
    }
    enterEditMode();
  }

  function cancelEditImmediate(): void {
    discardConfirm.clear();
    draft = null;
    initialDraftJson = "";
    editing = false;
    selectedWidgetId = null;
    sheetOpen = false;
    controlMenu = null;
    pageMenu = null;
    if (appStore.deck && !appStore.deck.Pages.some((p) => p.Id === appStore.activePageId)) {
      appStore.setActivePage(appStore.deck.HomePageId);
    }
    appStore.showToast(t("deck.editCanceled"));
  }

  function requestCancelEdit(): void {
    if (!editing) return;
    if (!draftDirty) {
      cancelEditImmediate();
      return;
    }
    const confirmed = discardConfirm.trigger("discard-edit", () => cancelEditImmediate());
    if (!confirmed) {
      appStore.showToast(t("header.discardHint"));
    }
  }

  async function saveEditMode(): Promise<void> {
    if (!draft || saving) return;
    const err = validateDeck(draft);
    if (err) {
      appStore.showToast(err, true);
      return;
    }
    saving = true;
    try {
      await appStore.saveDeck(draft);
      discardConfirm.clear();
      draft = null;
      initialDraftJson = "";
      editing = false;
      selectedWidgetId = null;
      sheetOpen = false;
      controlMenu = null;
      pageMenu = null;
      appStore.showToast(t("deck.saved"));
    } catch (e) {
      appStore.showToast(
        e instanceof Error ? hostError(null, e.message) : t("deck.saveFailed"),
        true
      );
    } finally {
      saving = false;
    }
  }

  function handleSelectPage(id: string, dir: "next" | "prev" | null): void {
    flushQuickSave();
    appStore.setActivePage(id);
    flipDir = dir;
    flipSeq += 1;
    controlMenu = null;
    pageMenu = null;
    if (editing && draft) {
      const nextPage = draft.Pages.find((p) => p.Id === id);
      selectedWidgetId = nextPage?.Widgets[0]?.Id ?? null;
      sheetOpen = false;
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
      if (sheetOpen) {
        e.preventDefault();
        closeInspectorSheet();
        return;
      }
      if (editing) {
        e.preventDefault();
        requestCancelEdit();
      }
      return;
    }

    if (e.ctrlKey && !e.altKey && !e.metaKey && e.key === "Tab") {
      e.preventDefault();
      stepPage(e.shiftKey ? -1 : 1, true);
      return;
    }

    if (isEditableTarget(e.target) || controlMenu || pageMenu) return;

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

  /** Commit a profile mutation either to the edit draft or immediately to appStore. */
  function commitProfileChange(
    nextProfile: DeckProfile,
    opts?: { debounce?: boolean; toast?: string }
  ): void {
    if (editing) {
      draft = nextProfile;
      if (opts?.toast) appStore.showToast(opts.toast);
      return;
    }
    // Optimistically reflect in appStore.deck and save.
    appStore.deck = nextProfile;
    if (opts?.debounce) {
      pendingQuickProfile = nextProfile;
      if (quickSaveTimer !== null) clearTimeout(quickSaveTimer);
      quickSaveTimer = setTimeout(() => {
        quickSaveTimer = null;
        const toSave = pendingQuickProfile;
        pendingQuickProfile = null;
        if (toSave) {
          void appStore.saveDeck(toSave).catch((err) => {
            appStore.showToast(
              err instanceof Error ? hostError(null, err.message) : t("deck.saveFailed"),
              true
            );
          });
        }
      }, 260);
    } else {
      pendingQuickProfile = null;
      if (quickSaveTimer !== null) {
        clearTimeout(quickSaveTimer);
        quickSaveTimer = null;
      }
      void appStore
        .saveDeck(nextProfile)
        .then(() => {
          if (opts?.toast) appStore.showToast(opts.toast);
        })
        .catch((err) => {
          appStore.showToast(
            err instanceof Error ? hostError(null, err.message) : t("deck.saveFailed"),
            true
          );
        });
    }
  }

  function handleUpdateWidget(nextWidget: DeckWidget): string | null {
    const base = activeProfile;
    if (!base || !currentPage) return t("deck.notEditing");
    const res = updateWidget(normalizeLegacyAccents(base), currentPage.Id, nextWidget);
    if (res.error || !res.profile) {
      return res.error ?? t("deck.invalidPosition");
    }
    commitProfileChange(res.profile, { debounce: !editing });
    if (editing) {
      selectedWidgetId = nextWidget.Id;
    } else {
      quickEditWidgetId = nextWidget.Id;
    }
    return null;
  }

  function handleRemoveWidget(widgetId: string): void {
    const base = activeProfile;
    if (!base || !currentPage) return;
    const res = removeWidget(normalizeLegacyAccents(base), currentPage.Id, widgetId);
    if (res.error || !res.profile) {
      appStore.showToast(res.error ?? t("deck.removeFailed"), true);
      return;
    }
    commitProfileChange(res.profile, { toast: t("deck.removed") });
    if (editing) {
      const updatedPage = res.profile.Pages.find((p) => p.Id === currentPage.Id);
      selectedWidgetId = updatedPage?.Widgets[0]?.Id ?? null;
    } else {
      quickEditWidgetId = null;
    }
    sheetOpen = false;
  }

  function handleContextChangeAccent(widget: DeckWidget, accent: string): void {
    const base = activeProfile;
    if (!base || !currentPage) return;
    const res = updateWidget(normalizeLegacyAccents(base), currentPage.Id, {
      ...widget,
      Accent: accent,
    });
    if (res.error || !res.profile) {
      appStore.showToast(res.error ?? t("errors.operationFailed"), true);
      return;
    }
    commitProfileChange(res.profile, { toast: t("contextMenu.colorUpdated") });
  }

  function handleContextChangeTarget(widget: DeckWidget, targetId: string): void {
    const base = activeProfile;
    if (!base || !currentPage) return;
    const res = updateWidget(normalizeLegacyAccents(base), currentPage.Id, {
      ...widget,
      Target: targetId,
    });
    if (res.error || !res.profile) {
      appStore.showToast(res.error ?? t("errors.operationFailed"), true);
      return;
    }
    commitProfileChange(res.profile, { toast: t("contextMenu.targetUpdated") });
  }

  function handleContextMoveToPage(widget: DeckWidget, targetPageId: string): void {
    const base = activeProfile;
    if (!base || !currentPage) return;
    const targetPage = base.Pages.find((p) => p.Id === targetPageId);
    const targetName = targetPage ? displayPageName(targetPage.Name) : "";
    const res = moveWidgetToPage(
      normalizeLegacyAccents(base),
      currentPage.Id,
      targetPageId,
      widget.Id
    );
    if (res.error || !res.profile) {
      appStore.showToast(
        targetName ? t("contextMenu.noSpaceTargetPage", { page: targetName }) : t("deck.noSpace"),
        true
      );
      return;
    }
    commitProfileChange(res.profile, {
      toast: t("contextMenu.movedToPage", { page: targetName }),
    });
    if (editing && selectedWidgetId === widget.Id) {
      const updatedPage = res.profile.Pages.find((p) => p.Id === currentPage.Id);
      selectedWidgetId = updatedPage?.Widgets[0]?.Id ?? null;
    }
  }

  function buildDefaultWidget(
    kind: string,
    x: number,
    y: number,
    width: number,
    height: number
  ): DeckWidget {
    const devices = appStore.devices;
    let target: string | null = null;
    const base: DeckWidget = {
      Id: newUuid(),
      Kind: kind,
      Title: "",
      X: x,
      Y: y,
      Width: width,
      Height: height,
      Target: null,
      Text: kind === "note" ? t("deck.defaultNoteText") : null,
      Accent: "auto",
    };

    if (devices) {
      if (kind === "audio-device") {
        const dev =
          devices.Audio.Devices.find((d) => !d.IsDefault) ?? devices.Audio.Devices[0];
        if (dev) target = dev.Id;
      } else if (kind === "display-brightness" || kind === "display-sdr" || kind === "hdr") {
        const disp = devices.Displays[0];
        if (disp) target = disp.Id;
      } else if (kind === "app-volume") {
        const app = devices.Apps?.[0];
        if (app) target = app.Id;
      } else if (kind === "action") {
        const act = devices.Actions[0];
        if (act) target = act.Id;
      } else if (kind === "scene") {
        const sc = devices.Scenes[0];
        if (sc) target = sc.Id;
      } else if (kind === "bluetooth") {
        const phone = devices.Bluetooth[0];
        if (phone) target = phone.Id;
      }
    }

    if (kind === "launch") {
      target = "ms-settings:sound";
    }
    if (kind === "preset") {
      base.Command = "audio.volume.set";
      base.Value = 30;
    }

    base.Target = target;
    return base;
  }

  function addWidgetOfKind(kind: string, dropCol?: number, dropRow?: number): void {
    if (!draft || !currentPage) return;
    const cols = columnsOf(draft, currentPage);
    const { width, height } = defaultSizeForKind(kind, cols);

    let placement: { X: number; Y: number } | null = null;
    if (dropCol !== undefined && dropRow !== undefined) {
      const clampedX = Math.max(0, Math.min(cols - width, dropCol));
      const clampedY = Math.max(0, dropRow);
      if (
        canPlaceWidget(currentPage, cols, {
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
      placement = findSpace(currentPage, cols, width, height);
    }
    if (!placement) {
      appStore.showToast(t("deck.noSpace"), true);
      return;
    }

    const widget = buildDefaultWidget(kind, placement.X, placement.Y, width, height);
    const res = updateWidget(draft, currentPage.Id, widget);
    if (res.error || !res.profile) {
      appStore.showToast(res.error ?? t("deck.addFailed"), true);
      return;
    }
    draft = res.profile;
    selectedWidgetId = widget.Id;
    appStore.showToast(t("deck.added", { name: getKindLabel(kind) }));
  }

  function handleCompactRepack(): void {
    if (!draft || !currentPage) return;
    const cols = columnsOf(draft, currentPage);
    const res = compactRepackPage(currentPage, cols);
    if (res.error || !res.page) {
      appStore.showToast(res.error ?? t("deck.compactFailed"), true);
      return;
    }
    const next = cloneProfile(draft);
    const idx = next.Pages.findIndex((p) => p.Id === currentPage.Id);
    if (idx < 0) return;
    next.Pages[idx] = res.page;
    const err = validateDeck(next);
    if (err) {
      appStore.showToast(err, true);
      return;
    }
    draft = next;
    appStore.showToast(t("deck.compacted"));
  }

  function handleAddPage(): void {
    if (!draft) return;
    const nextPos =
      draft.Pages.length > 0 ? Math.max(...draft.Pages.map((p) => p.Position)) + 1 : 0;
    const newPage: DeckPage = {
      Id: newUuid(),
      Name: t("deck.defaultPageName", { n: draft.Pages.length + 1 }),
      Position: nextPos,
      Columns: 4,
      Widgets: [],
    };
    const next: DeckProfile = {
      ...cloneProfile(draft),
      Pages: [...cloneProfile(draft).Pages, newPage],
    };
    const err = validateDeck(next);
    if (err) {
      appStore.showToast(err, true);
      return;
    }
    draft = next;
    appStore.setActivePage(newPage.Id);
    selectedWidgetId = null;
    appStore.showToast(t("deck.pageAdded"));
  }

  // Page context menu mutations (work in both normal and edit modes)
  function handleRenamePage(pageId: string, name: string): string | null {
    const base = activeProfile;
    if (!base) return t("deck.notLoaded");
    const next = cloneProfile(normalizeLegacyAccents(base));
    const target = next.Pages.find((p) => p.Id === pageId);
    if (!target) return t("validation.missingPage");
    target.Name = name;
    const err = validateDeck(next);
    if (err) return err;
    commitProfileChange(next, { toast: t("deck.pageUpdated") });
    return null;
  }

  function handleSetPageColumns(pageId: string, cols: number): string | null {
    const base = activeProfile;
    if (!base) return t("deck.notLoaded");
    const next = cloneProfile(normalizeLegacyAccents(base));
    const target = next.Pages.find((p) => p.Id === pageId);
    if (!target) return t("validation.missingPage");
    target.Columns = cols;
    const err = validateDeck(next);
    if (err) return err;
    commitProfileChange(next, { toast: t("deck.pageUpdated") });
    return null;
  }

  function handleReorderPage(pageId: string, delta: -1 | 1): void {
    const base = activeProfile;
    if (!base) return;
    const ordered = orderedPages(base);
    const idx = ordered.findIndex((p) => p.Id === pageId);
    const targetIdx = idx + delta;
    if (idx < 0 || targetIdx < 0 || targetIdx >= ordered.length) return;

    const next = cloneProfile(normalizeLegacyAccents(base));
    const orderedIds = ordered.map((p) => p.Id);
    const [moved] = orderedIds.splice(idx, 1);
    orderedIds.splice(targetIdx, 0, moved);

    for (let i = 0; i < orderedIds.length; i++) {
      const p = next.Pages.find((item) => item.Id === orderedIds[i]);
      if (p) p.Position = i;
    }

    const err = validateDeck(next);
    if (err) {
      appStore.showToast(err, true);
      return;
    }
    commitProfileChange(next);
  }

  function handleSetHomePage(pageId: string): void {
    const base = activeProfile;
    if (!base || base.HomePageId === pageId) return;
    const next = cloneProfile(normalizeLegacyAccents(base));
    next.HomePageId = pageId;
    const err = validateDeck(next);
    if (err) {
      appStore.showToast(err, true);
      return;
    }
    commitProfileChange(next, { toast: t("deck.pageUpdated") });
  }

  function handleToggleFlyoutPage(pageId: string): void {
    const base = activeProfile;
    if (!base) return;
    const next = cloneProfile(normalizeLegacyAccents(base));
    if (next.FlyoutPageId === pageId) {
      delete next.FlyoutPageId;
    } else {
      next.FlyoutPageId = pageId;
    }
    const err = validateDeck(next);
    if (err) {
      appStore.showToast(err, true);
      return;
    }
    commitProfileChange(next, { toast: t("settings.trayUpdated") });
  }

  function handleDeletePage(pageId: string): void {
    const base = activeProfile;
    if (!base || base.Pages.length <= 1) return;
    const next = cloneProfile(normalizeLegacyAccents(base));
    const remaining = next.Pages.filter((p) => p.Id !== pageId).sort(
      (a, b) => a.Position - b.Position
    );
    next.Pages = remaining;
    if (next.HomePageId === pageId) {
      next.HomePageId = remaining[0].Id;
    }
    if (next.FlyoutPageId === pageId) {
      delete next.FlyoutPageId;
    }
    const err = validateDeck(next);
    if (err) {
      appStore.showToast(err, true);
      return;
    }
    commitProfileChange(next, { toast: t("deck.pageDeleted") });
    if (appStore.activePageId === pageId) {
      appStore.setActivePage(remaining[0].Id);
      selectedWidgetId = remaining[0].Widgets[0]?.Id ?? null;
    }
  }
</script>

<svelte:window onkeydown={handleKeyDown} />

<section class={["control-view", { "is-editing": editing }]} aria-label={t("header.panelAria")}>
  <ViewTopBar title={t("nav.control")} hideTitleNarrow={true} accentBorder={editing}>
    {#snippet leading()}
      {#if pages.length > 0}
        <PageTabs
          {pages}
          activePageId={currentPage?.Id ?? ""}
          homePageId={activeProfile?.HomePageId ?? ""}
          {editing}
          onSelectPage={handleSelectPage}
          onAddPage={handleAddPage}
          onPageContextMenu={(page, x, y) => {
            controlMenu = null;
            pageMenu = { pageId: page.Id, x, y };
          }}
        />
      {/if}
    {/snippet}

    {#snippet actions()}
      {#if !editing}
        <span class="header-time tabular" aria-label={t("header.currentTime")}>{timeText}</span>

        <button
          type="button"
          class="header-icon-btn"
          title={`${t("header.editPanel")} (E)`}
          aria-label={t("header.editPanel")}
          disabled={!appStore.deck}
          onclick={enterEditMode}
        >
          <Icon name="edit" size="sm" />
        </button>
      {:else}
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
          disabled={!selectedWidgetId}
          onclick={() => (sheetOpen = !sheetOpen)}
        >
          <Icon name="sliders" size="sm" />
        </button>

        <button
          type="button"
          class={["edit-btn", { "edit-btn--danger": discardConfirm.isArmed("discard-edit") }]}
          onclick={requestCancelEdit}
        >
          {discardConfirm.isArmed("discard-edit") ? t("header.discardConfirm") : t("common.cancel")}
        </button>

        <button
          type="button"
          class="edit-btn edit-btn--primary"
          disabled={saving}
          onclick={() => void saveEditMode()}
        >
          {saving ? t("common.saving") : t("common.done")}
        </button>
      {/if}
    {/snippet}
  </ViewTopBar>

  <div class="control-workspace">
    <main class="control-canvas-wrap">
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
          {flipDir}
          {flipSeq}
          onSelectWidget={handleSelectWidget}
          onOpenInspector={handleOpenInspector}
          onContextMenu={(widget, x, y) => {
            pageMenu = null;
            controlMenu = { widgetId: widget.Id, x, y };
          }}
          onUpdateWidget={(w) => {
            const err = handleUpdateWidget(w);
            if (err) appStore.showToast(err, true);
          }}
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
        {sheetOpen}
        onCloseSheet={closeInspectorSheet}
        onUpdateWidget={handleUpdateWidget}
        onRemoveWidget={handleRemoveWidget}
      />
    {/if}
  </div>

  {#if editing}
    <Palette onAddKind={(kind) => addWidgetOfKind(kind)} />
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
        menuWidget && handleContextMoveToPage(menuWidget, targetPageId)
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

  .control-canvas-wrap {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 12px;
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

  .header-icon-btn {
    width: 30px;
    height: 30px;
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
    height: 30px;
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

  .edit-btn--danger {
    background: var(--danger);
    border-color: var(--danger);
    color: #FFFFFF;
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
