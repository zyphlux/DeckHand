<script lang="ts">
  import type { Snippet } from "svelte";
  import { appStore } from "$lib/state/app.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    title: string;
    hideTitleNarrow?: boolean;
    accentBorder?: boolean;
    leading?: Snippet;
    actions?: Snippet;
  }

  let {
    title,
    hideTitleNarrow = false,
    accentBorder = false,
    leading,
    actions,
  }: Props = $props();

  const isOffline = $derived(!appStore.connected && !appStore.loading);
</script>

<header class={["view-topbar", { "is-accent-border": accentBorder }]}>
  <div class="topbar-left">
    {#if title}
      <h1 class={["topbar-title", { "is-hide-narrow": hideTitleNarrow }]}>{title}</h1>
    {/if}
    {#if leading}
      <div class="topbar-leading">
        {@render leading()}
      </div>
    {/if}
  </div>

  <div class="topbar-right">
    {#if isOffline}
      <button
        type="button"
        class="offline-chip"
        title={appStore.hostError ?? t("header.offlineTooltip")}
        onclick={() => void appStore.refreshState()}
      >
        <span class="offline-dot" aria-hidden="true"></span>
        <span>{t("common.offline")}</span>
      </button>
    {/if}

    {#if actions}
      {@render actions()}
    {/if}
  </div>
</header>

<style>
  .view-topbar {
    height: 44px;
    min-height: 44px;
    padding: 0 12px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    width: 100%;
    min-width: 0;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
    position: relative;
    z-index: 20;
  }

  .view-topbar.is-accent-border {
    border-bottom-color: color-mix(in srgb, var(--ochre) 60%, var(--border-subtle));
  }

  .topbar-left {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: 1 1 auto;
    min-width: 0;
  }

  .topbar-title {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    line-height: 1.2;
    color: var(--text-primary);
    white-space: nowrap;
    flex-shrink: 0;
  }

  .topbar-leading {
    display: flex;
    align-items: center;
    flex: 1 1 auto;
    min-width: 0;
  }

  .topbar-right {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .offline-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 24px;
    padding: 0 8px;
    border-radius: 999px;
    background: var(--danger-tint);
    color: var(--danger);
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
  }

  .offline-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--danger);
  }

  @media (max-width: 680px) {
    .topbar-title.is-hide-narrow {
      display: none;
    }
  }

  @media (max-width: 440px) {
    .view-topbar {
      padding: 0 8px;
      gap: 6px;
    }
  }
</style>
