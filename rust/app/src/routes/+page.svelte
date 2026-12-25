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
    newUuid,
    normalizeLegacyAccents,
    orderedPages,
    removeWidget,
    updateWidget,
    validateDeck,
  } from "$lib/deck/rules";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import PanelHeader from "$lib/components/PanelHeader.svelte";
  import DeckGrid from "$lib/components/DeckGrid.svelte";
  import Inspector from "$lib/components/Inspector.svelte";
  import Palette from "$lib/components/Palette.svelte";
  import PageSettingsModal from "$lib/components/PageSettingsModal.svelte";

  let editing = $state(false);
  let draft = $state<DeckProfile | null>(null);
  let selectedWidgetId = $state<string | null>(null);
  let sheetOpen = $state(false);
  let pageSettingsOpen = $state(false);
  let saving = $state(false);
  let flipDir = $state<"next" | "prev" | null>(null);
  let flipSeq = $state(0);
  let now = $state(new Date());

  // Support ?edit=1, ?edit=<pageId>, ?edit=flyout, and cross-window flyout handoff.
  let checkedUrlEdit = false;
  $effect(() => {
    if (checkedUrlEdit || !appStore.deck) return;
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

  // Also react when an already-open main window is focused by the flyout editor trigger.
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
  const selectedWidget = $derived(
    editing && currentPage && selectedWidgetId
      ? currentPage.Widgets.find((w) => w.Id === selectedWidgetId) ?? null
      : null
  );
  const hasPerfWidget = $derived(
    Boolean(currentPage?.Widgets.some((w) => w.Kind === "performance"))
  );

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

  function enterEditMode(): void {
    if (!appStore.deck) return;
    const next = normalizeLegacyAccents(appStore.deck);
    draft = next;
    editing = true;
    sheetOpen = false;
    pageSettingsOpen = false;
    const page =
      next.Pages.find((p) => p.Id === appStore.activePageId) ??
      next.Pages.find((p) => p.Id === next.HomePageId) ??
      next.Pages[0];
    selectedWidgetId = page?.Widgets[0]?.Id ?? null;
  }

  function enterEditWithTarget(editParam: string): void {
    if (!appStore.deck) return;

    if (editParam === "flyout") {
      const base = editing && draft ? cloneProfile(draft) : normalizeLegacyAccents(appStore.deck);
      if (base.FlyoutPageId && base.Pages.some((p) => p.Id === base.FlyoutPageId)) {
        draft = base;
        editing = true;
        sheetOpen = false;
        pageSettingsOpen = false;
        appStore.activePageId = base.FlyoutPageId;
        const page = base.Pages.find((p) => p.Id === base.FlyoutPageId);
        selectedWidgetId = page?.Widgets[0]?.Id ?? null;
        return;
      }
      if (base.Pages.length >= 15) {
        appStore.showToast(t("validation.deckMeta"), true);
        if (!editing) enterEditMode();
        return;
      }
      const trayPage = createFlyoutDraftPage(base);
      base.Pages.push(trayPage);
      base.FlyoutPageId = trayPage.Id;
      draft = base;
      editing = true;
      sheetOpen = false;
      pageSettingsOpen = false;
      appStore.activePageId = trayPage.Id;
      selectedWidgetId = trayPage.Widgets[0]?.Id ?? null;
      return;
    }

    if (editing && draft) {
      if (editParam !== "1" && draft.Pages.some((p) => p.Id === editParam)) {
        appStore.activePageId = editParam;
        const page = draft.Pages.find((p) => p.Id === editParam);
        selectedWidgetId = page?.Widgets[0]?.Id ?? null;
        sheetOpen = false;
      }
      return;
    }

    if (editParam !== "1" && appStore.deck.Pages.some((p) => p.Id === editParam)) {
      appStore.activePageId = editParam;
    }
    enterEditMode();
  }

  function cancelEditMode(): void {
    draft = null;
    editing = false;
    selectedWidgetId = null;
    sheetOpen = false;
    pageSettingsOpen = false;
    if (appStore.deck && !appStore.deck.Pages.some((p) => p.Id === appStore.activePageId)) {
      appStore.activePageId = appStore.deck.HomePageId;
    }
    appStore.showToast(t("deck.editCanceled"));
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
      draft = null;
      editing = false;
      selectedWidgetId = null;
      sheetOpen = false;
      pageSettingsOpen = false;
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
    appStore.activePageId = id;
    flipDir = dir;
    flipSeq += 1;
    if (editing && draft) {
      const nextPage = draft.Pages.find((p) => p.Id === id);
      selectedWidgetId = nextPage?.Widgets[0]?.Id ?? null;
      sheetOpen = false;
    }
  }

  function handleSelectWidget(id: string, _viaKeyboard: boolean): void {
    selectedWidgetId = id;
    if (typeof window !== "undefined" && window.innerWidth <= 859) {
      sheetOpen = true;
    }
  }

  function handleUpdateWidget(nextWidget: DeckWidget): string | null {
    if (!draft || !currentPage) return t("deck.notEditing");
    const res = updateWidget(draft, currentPage.Id, nextWidget);
    if (res.error || !res.profile) {
      return res.error ?? t("deck.invalidPosition");
    }
    draft = res.profile;
    selectedWidgetId = nextWidget.Id;
    return null;
  }

  function handleRemoveWidget(widgetId: string): void {
    if (!draft || !currentPage) return;
    const res = removeWidget(draft, currentPage.Id, widgetId);
    if (res.error || !res.profile) {
      appStore.showToast(res.error ?? t("deck.removeFailed"), true);
      return;
    }
    draft = res.profile;
    const updatedPage = draft.Pages.find((p) => p.Id === currentPage.Id);
    selectedWidgetId = updatedPage?.Widgets[0]?.Id ?? null;
    sheetOpen = false;
    appStore.showToast(t("deck.removed"));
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
    appStore.activePageId = newPage.Id;
    selectedWidgetId = null;
    appStore.showToast(t("deck.pageAdded"));
  }

  function handleApplyPageSettings(patch: {
    name: string;
    columns: number;
    setAsHome: boolean;
    useAsFlyout: boolean;
  }): string | null {
    if (!draft || !currentPage) return t("deck.notEditing");
    const next = cloneProfile(draft);
    const targetPage = next.Pages.find((p) => p.Id === currentPage.Id);
    if (!targetPage) return t("validation.missingPage");

    targetPage.Name = patch.name;
    targetPage.Columns = patch.columns;
    if (patch.setAsHome) {
      next.HomePageId = targetPage.Id;
    }
    if (patch.useAsFlyout) {
      next.FlyoutPageId = targetPage.Id;
    } else if (next.FlyoutPageId === targetPage.Id) {
      delete next.FlyoutPageId;
    }

    const err = validateDeck(next);
    if (err) return err;

    draft = next;
    appStore.showToast(t("deck.pageUpdated"));
    return null;
  }

  function handleReorderPage(pageId: string, delta: -1 | 1): void {
    if (!draft) return;
    const ordered = orderedPages(draft);
    const idx = ordered.findIndex((p) => p.Id === pageId);
    const targetIdx = idx + delta;
    if (idx < 0 || targetIdx < 0 || targetIdx >= ordered.length) return;

    const next = cloneProfile(draft);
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
    draft = next;
  }

  function handleDeletePage(): void {
    if (!draft || !currentPage || draft.Pages.length <= 1) return;
    const next = cloneProfile(draft);
    const remaining = next.Pages.filter((p) => p.Id !== currentPage.Id).sort(
      (a, b) => a.Position - b.Position
    );
    next.Pages = remaining;
    if (next.HomePageId === currentPage.Id) {
      next.HomePageId = remaining[0].Id;
    }
    if (next.FlyoutPageId === currentPage.Id) {
      delete next.FlyoutPageId;
    }
    const err = validateDeck(next);
    if (err) {
      appStore.showToast(err, true);
      return;
    }
    draft = next;
    appStore.activePageId = remaining[0].Id;
    selectedWidgetId = remaining[0].Widgets[0]?.Id ?? null;
    pageSettingsOpen = false;
    appStore.showToast(t("deck.pageDeleted"));
  }
</script>

<svelte:head>
  <title>{currentPage ? `DeckHand · ${currentPage.Name}` : "DeckHand"}</title>
</svelte:head>

<section class={["deck-shell", { "is-editing": editing }]} aria-label={t("header.panelAria")}>
  <PanelHeader
    {pages}
    activePageId={currentPage?.Id ?? ""}
    homePageId={activeProfile?.HomePageId ?? ""}
    {now}
    {editing}
    {saving}
    onSelectPage={handleSelectPage}
    onEnterEdit={enterEditMode}
    onCancelEdit={cancelEditMode}
    onSaveEdit={() => void saveEditMode()}
    onCompactRepack={handleCompactRepack}
    onAddPage={handleAddPage}
    onOpenPageSettings={() => (pageSettingsOpen = true)}
    onToggleInspector={() => (sheetOpen = !sheetOpen)}
  />

  <div class="deck-workspace">
    <main class="deck-canvas-wrap">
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
          onUpdateWidget={(w) => {
            const err = handleUpdateWidget(w);
            if (err) appStore.showToast(err, true);
          }}
          onDropKind={(kind, col, row) => addWidgetOfKind(kind, col, row)}
          onReject={(msg) => appStore.showToast(msg, true)}
        />
      {/if}
    </main>

    {#if editing && appStore.devices}
      <Inspector
        widget={selectedWidget}
        columns={currentColumns}
        devices={appStore.devices}
        {sheetOpen}
        onCloseSheet={() => (sheetOpen = false)}
        onUpdateWidget={handleUpdateWidget}
        onRemoveWidget={handleRemoveWidget}
      />
    {/if}
  </div>

  {#if editing}
    <Palette onAddKind={(kind) => addWidgetOfKind(kind)} />
  {/if}

  {#if editing && pageSettingsOpen && currentPage && activeProfile}
    <PageSettingsModal
      page={currentPage}
      {pages}
      defaultColumns={activeProfile.Columns}
      homePageId={activeProfile.HomePageId}
      flyoutPageId={activeProfile.FlyoutPageId ?? null}
      onApply={handleApplyPageSettings}
      onAddPage={handleAddPage}
      onReorderPage={handleReorderPage}
      onSelectPage={(id) => handleSelectPage(id, null)}
      onDelete={handleDeletePage}
      onClose={() => (pageSettingsOpen = false)}
    />
  {/if}
</section>

<style>
  .deck-shell {
    flex: 1;
    min-height: 0;
    width: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-canvas);
    overflow: hidden;
  }

  .deck-workspace {
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
    position: relative;
  }

  .deck-canvas-wrap {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 10px;
  }

  .loading-box {
    max-width: 280px;
    margin: 40px auto;
    text-align: center;
    color: var(--text-muted);
    font-size: var(--type-caption);
  }

  @media (max-width: 440px) {
    .deck-canvas-wrap {
      padding: 8px;
    }
  }
</style>
