<script lang="ts">
  import { onMount } from "svelte";
  import { replaceState } from "$app/navigation";
  import { appStore, MAIN_VIEWS, type MainView } from "$lib/state/app.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import NavRail from "./NavRail.svelte";
  import ControlView from "$lib/components/views/ControlView.svelte";
  import DevicesView from "$lib/components/views/DevicesView.svelte";
  import AutomateView from "$lib/components/views/AutomateView.svelte";
  import SettingsView from "$lib/components/views/SettingsView.svelte";

  let mounted = $state(false);

  onMount(() => {
    mounted = true;
  });

  // Keep the ?view= query parameter in sync with the active view without reloading.
  $effect(() => {
    if (!mounted || !appStore.isInitialized || typeof window === "undefined") return;
    const view = appStore.activeView;
    const section = appStore.activeSection;
    void appStore.navigationSeq;

    const url = new URL(window.location.href);
    const target = section ? `${view}/${section}` : view;
    const curView = url.searchParams.get("view");
    if (curView === target && (view === "control" || !url.searchParams.has("edit"))) {
      return;
    }
    url.searchParams.set("view", target);
    if (view !== "control") {
      url.searchParams.delete("edit");
    }
    try {
      replaceState(url, {});
    } catch {
      // Ignore if router is mid-transition.
    }
  });

  function switchView(nextView: MainView): void {
    if (nextView === appStore.activeView) return;
    if (appStore.activeView === "control" && appStore.controlEditDirty) {
      appStore.showToast(t("header.saveChangesFirst"), true);
      return;
    }
    appStore.navigate(nextView, null);
  }

  function handleWindowKeyDown(e: KeyboardEvent): void {
    if (!e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return;
    const idx =
      e.key === "1" ? 0 : e.key === "2" ? 1 : e.key === "3" ? 2 : e.key === "4" ? 3 : -1;
    if (idx < 0) return;
    e.preventDefault();
    switchView(MAIN_VIEWS[idx]);
  }
</script>

<svelte:window onkeydown={handleWindowKeyDown} />

<svelte:head>
  <title>DeckHand</title>
</svelte:head>

<div class="app-shell">
  <NavRail activeView={appStore.activeView} onSelectView={switchView} />

  <div class="app-shell__content">
    {#if appStore.activeView === "control"}
      <ControlView />
    {:else if appStore.activeView === "devices"}
      <DevicesView />
    {:else if appStore.activeView === "automate"}
      <AutomateView />
    {:else}
      <SettingsView />
    {/if}
  </div>
</div>

<style>
  .app-shell {
    flex: 1;
    min-height: 0;
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: row;
    background: var(--bg-canvas);
    overflow: hidden;
  }

  .app-shell__content {
    flex: 1 1 0%;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  @media (max-width: 559px) {
    .app-shell {
      flex-direction: column;
    }
  }
</style>
