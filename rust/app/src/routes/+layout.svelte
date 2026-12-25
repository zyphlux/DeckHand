<script lang="ts">
  import type { Snippet } from "svelte";
  import "$lib/styles/tokens.css";
  import { appStore } from "$lib/state/app.svelte";
  import Toast from "$lib/components/Toast.svelte";

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();

  $effect(() => {
    appStore.init();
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
