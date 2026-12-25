<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { beforeNavigate } from "$app/navigation";
  import { openWindow, shouldUseMock } from "$lib/api/client";
  import "$lib/styles/tokens.css";
  import { appStore } from "$lib/state/app.svelte";
  import { hostError } from "$lib/i18n/index.svelte";
  import Toast from "$lib/components/Toast.svelte";

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();

  beforeNavigate(({ type, to, cancel }) => {
    if (type !== "link" || !to || shouldUseMock()) return;
    const path = to.route.id;
    if (path !== "/" && path !== "/studio" && path !== "/flyout") return;
    cancel();
    const kind = path === "/" ? "main" : path === "/studio" ? "studio" : "flyout";
    void openWindow(kind).catch((err) =>
      appStore.showToast(hostError(null, err instanceof Error ? err.message : undefined), true)
    );
  });

  onMount(() => {
    appStore.init();
    return () => { void appStore.destroy(); };
  });
</script>

<div class="app-root">
  {@render children()}
</div>

<Toast />

<style>
  .app-root {
    width: 100%;
    min-height: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
</style>
