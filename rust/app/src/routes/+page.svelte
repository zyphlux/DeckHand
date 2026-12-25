<script lang="ts">
  import type { DeckPage, DeckProfile, DeckWidget } from "$lib/api/types";
  import {
    canPlaceWidget,
    cloneProfile,
    columnsOf,
    findSpace,
    getKindMeta,
    newUuid,
    orderedPages,
    removeWidget,
    updateWidget,
    validateDeck,
  } from "$lib/deck/rules";
  import { appStore } from "$lib/state/app.svelte";
  import BrandMark from "$lib/icons/BrandMark.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import PageTabs from "$lib/components/PageTabs.svelte";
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

  // Support ?edit=1 on initial load for quick inspection.
  let checkedUrlEdit = false;
  $effect(() => {
    if (checkedUrlEdit || !appStore.deck) return;
    checkedUrlEdit = true;
    if (typeof window !== "undefined") {
      const params = new URLSearchParams(window.location.search);
      if (params.has("edit") && params.get("edit") !== "0") {
        enterEditMode();
      }
    }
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
    const next = cloneProfile(appStore.deck);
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

  function cancelEditMode(): void {
    draft = null;
    editing = false;
    selectedWidgetId = null;
    sheetOpen = false;
    pageSettingsOpen = false;
    if (appStore.deck && !appStore.deck.Pages.some((p) => p.Id === appStore.activePageId)) {
      appStore.activePageId = appStore.deck.HomePageId;
    }
    appStore.showToast("已取消未保存的修改");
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
      appStore.showToast("布局已保存");
    } catch (e) {
      appStore.showToast(e instanceof Error ? e.message : "保存布局失败", true);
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
    if (!draft || !currentPage) return "未处于编辑模式";
    const res = updateWidget(draft, currentPage.Id, nextWidget);
    if (res.error || !res.profile) {
      appStore.showToast(res.error ?? "模块位置无效", true);
      return res.error ?? "模块位置无效";
    }
    draft = res.profile;
    selectedWidgetId = nextWidget.Id;
    appStore.showToast("草稿已更新");
    return null;
  }

  function handleRemoveWidget(widgetId: string): void {
    if (!draft || !currentPage) return;
    const res = removeWidget(draft, currentPage.Id, widgetId);
    if (res.error || !res.profile) {
      appStore.showToast(res.error ?? "无法移除模块", true);
      return;
    }
    draft = res.profile;
    const updatedPage = draft.Pages.find((p) => p.Id === currentPage.Id);
    selectedWidgetId = updatedPage?.Widgets[0]?.Id ?? null;
    sheetOpen = false;
    appStore.showToast("已移除模块");
  }

  function buildDefaultWidget(
    kind: string,
    x: number,
    y: number,
    width: number,
    height: number
  ): DeckWidget {
    const meta = getKindMeta(kind);
    const devices = appStore.devices;
    let target: string | null = null;
    let title = meta.label;

    if (devices) {
      if (kind === "audio-device") {
        const dev =
          devices.Audio.Devices.find((d) => !d.IsDefault) ?? devices.Audio.Devices[0];
        if (dev) {
          target = dev.Id;
          title = dev.Name;
        }
      } else if (kind === "display-brightness" || kind === "display-sdr") {
        const disp = devices.Displays[0];
        if (disp) {
          target = disp.Id;
          title = kind === "display-sdr" ? `${disp.Name} SDR` : disp.Name;
        }
      } else if (kind === "action") {
        const act = devices.Actions[0];
        if (act) {
          target = act.Id;
          title = act.Name;
        }
      } else if (kind === "scene") {
        const sc = devices.Scenes[0];
        if (sc) {
          target = sc.Id;
          title = sc.Name;
        }
      } else if (kind === "bluetooth") {
        const phone = devices.Bluetooth[0];
        if (phone) {
          target = phone.Id;
          title = phone.Name;
        }
      }
    }

    return {
      Id: newUuid(),
      Kind: kind,
      Title: title,
      X: x,
      Y: y,
      Width: width,
      Height: height,
      Target: target,
      Text: kind === "note" ? "新备注内容" : null,
      Accent: meta.accent,
    };
  }

  function addWidgetOfKind(kind: string, dropCol?: number, dropRow?: number): void {
    if (!draft || !currentPage) return;
    const cols = columnsOf(draft, currentPage);
    const meta = getKindMeta(kind);
    const width = Math.min(meta.defaultW, cols);
    const height = meta.defaultH;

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
      appStore.showToast("当前页没有足够空位，请缩小模块或新建一页。", true);
      return;
    }

    const widget = buildDefaultWidget(kind, placement.X, placement.Y, width, height);
    const res = updateWidget(draft, currentPage.Id, widget);
    if (res.error || !res.profile) {
      appStore.showToast(res.error ?? "添加模块失败", true);
      return;
    }
    draft = res.profile;
    selectedWidgetId = widget.Id;
    appStore.showToast(`已添加「${meta.label}」`);
  }

  function handleAddPage(): void {
    if (!draft) return;
    const nextPos =
      draft.Pages.length > 0 ? Math.max(...draft.Pages.map((p) => p.Position)) + 1 : 0;
    const newPage: DeckPage = {
      Id: newUuid(),
      Name: `新页面 ${draft.Pages.length + 1}`,
      Position: nextPos,
      Columns: 3,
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
    appStore.showToast("已新建控制页");
  }

  function handleApplyPageSettings(patch: {
    name: string;
    columns: number;
    position: number;
    setAsHome: boolean;
  }): string | null {
    if (!draft || !currentPage) return "未处于编辑模式";
    const next = cloneProfile(draft);
    const targetPage = next.Pages.find((p) => p.Id === currentPage.Id);
    if (!targetPage) return "页面不存在";

    targetPage.Name = patch.name;
    targetPage.Columns = patch.columns;
    targetPage.Position = patch.position;
    if (patch.setAsHome) {
      next.HomePageId = targetPage.Id;
    }

    const err = validateDeck(next);
    if (err) return err;

    draft = next;
    appStore.showToast("页面设置已更新到草稿");
    return null;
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
    const err = validateDeck(next);
    if (err) {
      appStore.showToast(err, true);
      return;
    }
    draft = next;
    appStore.activePageId = remaining[0].Id;
    selectedWidgetId = remaining[0].Widgets[0]?.Id ?? null;
    pageSettingsOpen = false;
    appStore.showToast("已移除该控制页");
  }
</script>

<svelte:head>
  <title>{currentPage ? `DeckHand · ${currentPage.Name}` : "DeckHand"}</title>
</svelte:head>

<section class={["deck-shell", { "is-editing": editing }]} aria-label="控制面">
  <header class="topbar">
    <div class="topbar__left">
      <BrandMark size={24} hideXs={true} />

      {#if activeProfile && currentPage}
        <PageTabs
          {pages}
          activePageId={currentPage.Id}
          homePageId={activeProfile.HomePageId}
          {editing}
          onSelectPage={handleSelectPage}
          onAddPage={handleAddPage}
          onOpenPageSettings={() => (pageSettingsOpen = true)}
        />
      {/if}
    </div>

    <div class="topbar__right">
      {#if !editing}
        <div
          class="host-pill"
          title={appStore.connected ? `本地主机在线 · 更新于 ${appStore.observedText}` : (appStore.hostError ?? "连接主机中")}
        >
          <span
            class={[
              "status-dot",
              {
                "status-dot--danger": !appStore.connected && !appStore.loading,
                "status-dot--warn": appStore.loading,
              },
            ]}
            aria-hidden="true"
          ></span>
          <span class="host-pill__text">
            {appStore.loading ? "连接中" : appStore.connected ? "已连接" : "主机离线"}
          </span>
        </div>

        <button
          type="button"
          class="btn btn--ghost btn--icon-sm"
          title="编辑布局"
          aria-label="编辑布局"
          disabled={!appStore.deck}
          onclick={enterEditMode}
        >
          <Icon name="edit" size="sm" />
          <span class="label-hide-sm">编辑</span>
        </button>

        <a
          href="/studio"
          class="btn btn--ghost btn--icon-sm"
          title="打开工作室"
          aria-label="打开工作室"
        >
          <Icon name="studio" size="sm" />
          <span class="label-hide-sm">工作室</span>
        </a>

        <a
          href="/flyout"
          class="btn btn--ghost btn--icon"
          title="托盘快速控制"
          aria-label="托盘快速控制"
        >
          <Icon name="flyout" />
        </a>

        <button
          type="button"
          class="btn btn--ghost btn--icon"
          title={appStore.theme === "dark" ? "切换到浅色主题" : "切换到深色主题"}
          aria-label="切换深浅主题"
          onclick={() => appStore.toggleTheme()}
        >
          <Icon name={appStore.theme === "dark" ? "sun" : "moon"} />
        </button>
      {:else}
        <button
          type="button"
          class="btn btn--ghost btn--icon edit-narrow-only"
          title="模块属性"
          aria-label="打开模块属性"
          onclick={() => (sheetOpen = !sheetOpen)}
        >
          <Icon name="sliders" size="sm" />
        </button>

        <button type="button" class="btn btn--ghost edit-action-btn" onclick={cancelEditMode}>
          取消
        </button>

        <button
          type="button"
          class="btn btn--primary edit-action-btn"
          disabled={saving}
          onclick={() => void saveEditMode()}
        >
          {saving ? "保存中…" : "保存布局"}
        </button>
      {/if}
    </div>
  </header>

  <div class="deck-workspace">
    <main class="deck-canvas-wrap">
      {#if appStore.hostError}
        <div class="advisory advisory--danger deck-banner" role="alert">
          <Icon name="alert" size="sm" />
          <span>{appStore.hostError}</span>
          <button
            type="button"
            class="btn btn--ghost"
            onclick={() => void appStore.refreshState()}
          >
            重新连接
          </button>
        </div>
      {/if}

      {#if appStore.loading && !appStore.devices}
        <div class="loading-box">正在连接 DeckHand 本地主机…</div>
      {:else if currentPage && appStore.devices}
        <DeckGrid
          page={currentPage}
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
            handleUpdateWidget(w);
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
      defaultColumns={activeProfile.Columns}
      isHome={currentPage.Id === activeProfile.HomePageId}
      canDelete={activeProfile.Pages.length > 1}
      onApply={handleApplyPageSettings}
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
  }

  .deck-shell.is-editing {
    border-top: 2px solid var(--ochre);
  }

  .topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
    width: 100%;
    min-width: 0;
    min-height: 52px;
    padding: 6px var(--sp-3);
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }

  .topbar__left {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    flex: 1 1 auto;
    min-width: 0;
  }

  .topbar__right {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    flex-shrink: 0;
    min-width: 0;
  }

  .host-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 0 8px;
    height: 32px;
    font-size: var(--type-caption);
    color: var(--text-secondary);
    white-space: nowrap;
  }

  .edit-narrow-only {
    display: none;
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
    padding: var(--sp-3);
  }

  .deck-banner {
    max-width: 1360px;
    margin: 0 auto var(--sp-3);
    align-items: center;
  }

  .loading-box {
    max-width: 320px;
    margin: 48px auto;
    text-align: center;
    color: var(--text-secondary);
    font-size: var(--type-body);
  }

  @media (max-width: 859px) {
    .edit-narrow-only {
      display: inline-flex;
    }
  }

  @media (max-width: 540px) {
    .topbar {
      padding: 4px var(--sp-2);
      min-height: 48px;
      gap: 4px;
    }

    .topbar__left,
    .topbar__right {
      gap: 2px;
    }

    .host-pill {
      padding: 0 2px;
    }

    .host-pill__text,
    .label-hide-sm {
      display: none;
    }

    .btn--icon-sm {
      width: var(--touch-min);
      min-width: var(--touch-min);
      padding: 0;
    }

    .edit-action-btn {
      padding: 0 9px;
      font-size: 12px;
    }

    .deck-canvas-wrap {
      padding: var(--sp-2);
    }
  }

  @media (max-height: 360px) {
    .topbar {
      min-height: 44px;
      padding: 2px var(--sp-2);
    }

    .deck-canvas-wrap {
      padding: 6px var(--sp-2);
    }
  }
</style>
