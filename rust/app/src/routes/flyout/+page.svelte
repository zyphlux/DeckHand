<script lang="ts">
  import { goto } from "$app/navigation";
  import { openWindow, setPendingEditTarget, shouldUseMock } from "$lib/api/client";
  import type { DeckPage } from "$lib/api/types";
  import { BUILTIN_FLYOUT_PAGE } from "$lib/deck/rules";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import PanelHeader from "$lib/components/PanelHeader.svelte";
  import DeckGrid from "$lib/components/DeckGrid.svelte";

  let now = $state(new Date());

  const profile = $derived(appStore.deck);

  const flyoutPage = $derived.by<DeckPage | null>(() => {
    if (!profile || !profile.FlyoutPageId) return null;
    return profile.Pages.find((p) => p.Id === profile.FlyoutPageId) ?? null;
  });

  const isBuiltInDefault = $derived(profile !== null && flyoutPage === null);
  const displayPage = $derived<DeckPage | null>(
    profile ? (flyoutPage ?? BUILTIN_FLYOUT_PAGE) : null
  );
  const flyoutTitle = $derived(
    flyoutPage ? flyoutPage.Name : t("flyout.defaultPageName")
  );

  const hasPerfWidget = $derived(
    Boolean(displayPage?.Widgets.some((w) => w.Kind === "performance"))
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

  function openFlyoutEditor(): void {
    const editTarget = flyoutPage ? flyoutPage.Id : "flyout";
    if (shouldUseMock()) {
      const next = new URLSearchParams();
      if (typeof window !== "undefined") {
        const cur = new URLSearchParams(window.location.search);
        if (cur.has("mock")) next.set("mock", cur.get("mock") ?? "1");
        const theme = cur.get("theme");
        if (theme) next.set("theme", theme);
        const lang = cur.get("lang");
        if (lang) next.set("lang", lang);
      }
      next.set("edit", editTarget);
      void goto(`/?${next.toString()}`);
    } else {
      setPendingEditTarget(editTarget);
      void openWindow("main").catch((err) =>
        appStore.showToast(hostError(null, err instanceof Error ? err.message : undefined), true)
      );
    }
  }
</script>

<svelte:head>
  <title>{t("header.flyoutTitle")}</title>
</svelte:head>

<section class="flyout-stage" aria-label={t("header.flyoutAria")}>
  <div class="flyout-shell">
    <PanelHeader
      pages={[]}
      activePageId={displayPage?.Id ?? ""}
      homePageId={profile?.HomePageId ?? ""}
      {now}
      editing={false}
      flyout={true}
      {flyoutTitle}
      onSelectPage={() => {}}
      onEnterEdit={openFlyoutEditor}
    />

    <main class="flyout-body">
      {#if appStore.loading && !appStore.devices}
        <div class="flyout-empty">{t("deck.connectingShort")}</div>
      {:else if displayPage && appStore.devices}
        <DeckGrid
          page={displayPage}
          {profile}
          columns={4}
          devices={appStore.devices}
          metrics={appStore.metrics}
          metricsError={appStore.metricsError}
          {now}
          editing={false}
          selectedWidgetId={null}
          flyout={true}
        />

        {#if isBuiltInDefault}
          <button
            type="button"
            class="flyout-customize-hint"
            onclick={openFlyoutEditor}
          >
            <Icon name="edit" size="xs" />
            <span>{t("flyout.customizeHint")}</span>
          </button>
        {/if}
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

  .flyout-customize-hint {
    margin-top: 8px;
    width: 100%;
    height: 36px;
    padding: 0 12px;
    border-radius: var(--radius-tile);
    border: 1px dashed var(--border-subtle);
    background: transparent;
    color: var(--text-secondary);
    font-size: var(--type-caption);
    font-weight: 500;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    transition:
      border-color var(--dur-state) var(--ease-snap),
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .flyout-customize-hint:hover {
    border-color: var(--border-strong);
    background: var(--bg-surface);
    color: var(--text-primary);
  }
</style>
