<script lang="ts">
  import type { DeckPage } from "$lib/api/types";
  import { columnsOf, orderedPages } from "$lib/deck/rules";
  import { t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import PanelHeader from "$lib/components/PanelHeader.svelte";
  import DeckGrid from "$lib/components/DeckGrid.svelte";

  let now = $state(new Date());
  let selectedPageId = $state<string | null>(null);
  let flipDir = $state<"next" | "prev" | null>(null);
  let flipSeq = $state(0);

  const profile = $derived(appStore.deck);
  const pages = $derived(profile ? orderedPages(profile) : []);

  const currentPage = $derived.by<DeckPage | null>(() => {
    if (!profile) return null;
    if (selectedPageId) {
      const found = profile.Pages.find((p) => p.Id === selectedPageId);
      if (found) return found;
    }
    return (
      profile.Pages.find((p) => p.Id === profile.HomePageId) ??
      profile.Pages[0] ??
      null
    );
  });

  const currentColumns = $derived(
    profile && currentPage ? columnsOf(profile, currentPage) : 4
  );

  const hasPerfWidget = $derived(
    Boolean(currentPage?.Widgets.some((w) => w.Kind === "performance"))
  );

  $effect(() => {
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

  function handleSelectPage(id: string, dir: "next" | "prev" | null): void {
    selectedPageId = id;
    flipDir = dir;
    flipSeq += 1;
  }
</script>

<svelte:head>
  <title>{t("header.flyoutTitle")}</title>
</svelte:head>

<section class="flyout-stage" aria-label={t("header.flyoutAria")}>
  <div class="flyout-shell">
    <PanelHeader
      {pages}
      activePageId={currentPage?.Id ?? ""}
      homePageId={profile?.HomePageId ?? ""}
      {now}
      editing={false}
      flyout={true}
      onSelectPage={handleSelectPage}
    />

    <main class="flyout-body">
      {#if appStore.loading && !appStore.devices}
        <div class="flyout-empty">{t("deck.connectingShort")}</div>
      {:else if currentPage && appStore.devices}
        <DeckGrid
          page={currentPage}
          columns={currentColumns}
          devices={appStore.devices}
          metrics={appStore.metrics}
          metricsError={appStore.metricsError}
          {now}
          editing={false}
          selectedWidgetId={null}
          {flipDir}
          {flipSeq}
          flyout={true}
        />
      {/if}
    </main>
  </div>
</section>

<style>
  .flyout-stage {
    flex: 1;
    min-height: 0;
    width: 100%;
    height: 100%;
    display: flex;
    justify-content: center;
    background: var(--bg-canvas);
    overflow: hidden;
  }

  .flyout-shell {
    width: min(356px, 100%);
    max-width: 356px;
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-canvas);
    overflow: hidden;
  }

  .flyout-body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 8px;
  }

  .flyout-empty {
    padding: 32px 12px;
    text-align: center;
    font-size: var(--type-caption);
    color: var(--text-muted);
  }
</style>
