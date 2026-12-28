<script lang="ts">
  import { goto } from "$app/navigation";
  import { fitFlyout, openWindow, setPendingEditTarget, shouldUseMock } from "$lib/api/client";
  import type { DeckPage } from "$lib/api/types";
  import { BUILTIN_FLYOUT_PAGE } from "$lib/deck/rules";
  import { displayPageName, formatTimeShort, hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import ViewTopBar from "$lib/components/shell/ViewTopBar.svelte";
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
    flyoutPage ? displayPageName(flyoutPage.Name) : t("flyout.defaultPageName")
  );
  const timeText = $derived(formatTimeShort(now));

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

  let shellEl = $state<HTMLDivElement | null>(null);
  let contentEl = $state<HTMLDivElement | null>(null);

  // Size the native window to the panel's content instead of a fixed 480px,
  // so a short panel has no empty band and a long one grows (Rust clamps it).
  $effect(() => {
    const shell = shellEl;
    const content = contentEl;
    // Wait for the first load to settle (online or not) so the window opens once
    // at its final height instead of growing as controls arrive.
    if (!shell || !content || shouldUseMock() || appStore.loading) return;
    let raf = 0;
    let last = 0;
    const fit = () => {
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(() => {
        const body = content.parentElement;
        if (!body) return;
        const chrome = shell.offsetHeight - body.clientHeight;
        const pad = parseFloat(getComputedStyle(body).paddingTop) + parseFloat(getComputedStyle(body).paddingBottom);
        const height = Math.ceil(chrome + content.offsetHeight + pad);
        if (Math.abs(height - last) < 1) return;
        last = height;
        void fitFlyout(height).catch(() => {});
      });
    };
    fit();
    const ro = new ResizeObserver(fit);
    ro.observe(content);
    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
    };
  });

  function buildPreservedParams(): URLSearchParams {
    const next = new URLSearchParams();
    if (typeof window !== "undefined") {
      const cur = new URLSearchParams(window.location.search);
      if (cur.has("mock")) next.set("mock", cur.get("mock") ?? "1");
      const theme = cur.get("theme");
      if (theme) next.set("theme", theme);
      const lang = cur.get("lang");
      if (lang) next.set("lang", lang);
    }
    return next;
  }

  function openFlyoutEditor(): void {
    const editTarget = flyoutPage ? flyoutPage.Id : "flyout";
    if (shouldUseMock()) {
      const next = buildPreservedParams();
      next.set("view", "control");
      next.set("edit", editTarget);
      void goto(`/?${next.toString()}`);
    } else {
      setPendingEditTarget(editTarget);
      void openWindow("main", "control").catch((err) =>
        appStore.showToast(hostError(null, err instanceof Error ? err.message : undefined), true)
      );
    }
  }

  function openMainWindow(): void {
    if (shouldUseMock()) {
      const next = buildPreservedParams();
      next.set("view", "control");
      void goto(`/?${next.toString()}`);
    } else {
      void openWindow("main", "control").catch((err) =>
        appStore.showToast(hostError(null, err instanceof Error ? err.message : undefined), true)
      );
    }
  }
</script>

<svelte:head>
  <title>DeckHand</title>
</svelte:head>

<section class="flyout-stage" aria-label={t("header.flyoutAria")}>
  <div class="flyout-shell" bind:this={shellEl}>
    <ViewTopBar title={flyoutTitle}>
      {#snippet actions()}
        <span class="header-time tabular" aria-label={t("header.currentTime")}>{timeText}</span>

        <button
          type="button"
          class="header-icon-btn"
          title={t("header.editPanel")}
          aria-label={t("header.editPanel")}
          disabled={!appStore.deck}
          onclick={openFlyoutEditor}
        >
          <Icon name="edit" size="sm" />
        </button>
      {/snippet}
    </ViewTopBar>

    <main class="flyout-body">
      <div bind:this={contentEl}>
        {#if appStore.loading && !appStore.devices}
          <div class="flyout-empty">{t("deck.connectingShort")}</div>
        {:else if !appStore.devices}
          <div class="flyout-empty">{t("studio.hostOffline")}</div>
        {:else if displayPage}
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
      </div>
    </main>

    <footer class="flyout-foot">
      <button type="button" class="open-main-link" onclick={openMainWindow}>
        <span>{t("flyout.openDeckHand")}</span>
        <Icon name="external-link" size="xs" />
      </button>
    </footer>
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

  .header-time {
    font-size: 12px;
    color: var(--text-muted);
    padding: 0 4px;
    user-select: none;
    white-space: nowrap;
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

  .header-icon-btn:hover:not(:disabled) {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .header-icon-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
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

  .flyout-foot {
    padding: 6px 8px;
    border-top: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    display: flex;
    justify-content: center;
    flex-shrink: 0;
  }

  .open-main-link {
    width: 100%;
    height: 30px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-secondary);
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .open-main-link:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }
</style>
