<script lang="ts">
  import { goto } from "$app/navigation";
  import { openWindow, shouldUseMock } from "$lib/api/client";
  import type { DeckPage } from "$lib/api/types";
  import { appStore } from "$lib/state/app.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import PageTabs from "./PageTabs.svelte";
  import AboutModal from "./AboutModal.svelte";

  interface Props {
    pages: DeckPage[];
    activePageId: string;
    homePageId: string;
    now: Date;
    editing: boolean;
    saving?: boolean;
    flyout?: boolean;
    onSelectPage: (id: string, dir: "next" | "prev" | null) => void;
    onEnterEdit?: () => void;
    onCancelEdit?: () => void;
    onSaveEdit?: () => void;
    onCompactRepack?: () => void;
    onAddPage?: () => void;
    onOpenPageSettings?: () => void;
    onToggleInspector?: () => void;
  }

  let {
    pages,
    activePageId,
    homePageId,
    now,
    editing,
    saving = false,
    flyout = false,
    onSelectPage,
    onEnterEdit,
    onCancelEdit,
    onSaveEdit,
    onCompactRepack,
    onAddPage,
    onOpenPageSettings,
    onToggleInspector,
  }: Props = $props();

  let menuOpen = $state(false);
  let aboutOpen = $state(false);

  const timeText = $derived.by(() => {
    const hh = String(now.getHours()).padStart(2, "0");
    const mm = String(now.getMinutes()).padStart(2, "0");
    return `${hh}:${mm}`;
  });

  const isOffline = $derived(!appStore.connected && !appStore.loading);

  function handleWindowKeyDown(e: KeyboardEvent): void {
    if (e.key === "Escape" && menuOpen) {
      menuOpen = false;
    }
  }

  function handleOpenStudio(): void {
    menuOpen = false;
    if (shouldUseMock()) {
      void goto("/studio");
    } else {
      void openWindow("studio").catch((err) => appStore.showToast(err.message, true));
    }
  }

  function handleOpenMain(): void {
    menuOpen = false;
    if (shouldUseMock()) {
      void goto("/");
    } else {
      void openWindow("main").catch((err) => appStore.showToast(err.message, true));
    }
  }

  function handleEditClick(): void {
    menuOpen = false;
    if (onEnterEdit) {
      onEnterEdit();
    } else if (shouldUseMock()) {
      void goto("/?edit=1");
    } else {
      void openWindow("main").catch((err) => appStore.showToast(err.message, true));
    }
  }

  function handleToggleTheme(): void {
    menuOpen = false;
    appStore.toggleTheme();
  }

  function handleOpenAbout(): void {
    menuOpen = false;
    aboutOpen = true;
  }
</script>

<svelte:window onkeydown={handleWindowKeyDown} />

<header class={["panel-header", { "is-editing": editing }]}>
  <div class="header-left">
    {#if pages.length > 0}
      <PageTabs
        {pages}
        {activePageId}
        {homePageId}
        {editing}
        dotsOnly={flyout}
        {onSelectPage}
        {onAddPage}
        {onOpenPageSettings}
      />
    {/if}
  </div>

  <div class="header-right">
    {#if !editing}
      {#if isOffline}
        <button
          type="button"
          class="offline-chip"
          title={appStore.hostError ?? "主机离线，点击重连"}
          onclick={() => void appStore.refreshState()}
        >
          <span class="offline-dot" aria-hidden="true"></span>
          <span>离线</span>
        </button>
      {/if}

      <span class="header-time tabular" aria-label="当前时间">{timeText}</span>

      <button
        type="button"
        class="header-btn"
        title="编辑面板"
        aria-label="编辑面板"
        disabled={!appStore.deck}
        onclick={handleEditClick}
      >
        <Icon name="edit" size="sm" />
      </button>

      <div class="overflow-anchor">
        <button
          type="button"
          class={["header-btn", { "is-open": menuOpen }]}
          title="更多"
          aria-label="更多菜单"
          aria-haspopup="menu"
          aria-expanded={menuOpen}
          onclick={() => (menuOpen = !menuOpen)}
        >
          <Icon name="more" size="sm" />
        </button>

        {#if menuOpen}
          <button
            type="button"
            class="menu-backdrop"
            aria-label="关闭菜单"
            onclick={() => (menuOpen = false)}
          ></button>

          <div class="overflow-menu" role="menu">
            {#if flyout}
              <button type="button" class="menu-item" role="menuitem" onclick={handleOpenMain}>
                <Icon name="scene" size="sm" />
                <span>主窗口</span>
              </button>
            {/if}

            <button type="button" class="menu-item" role="menuitem" onclick={handleOpenStudio}>
              <Icon name="studio" size="sm" />
              <span>工作室</span>
            </button>

            <button type="button" class="menu-item" role="menuitem" onclick={handleToggleTheme}>
              <Icon name={appStore.theme === "dark" ? "sun" : "moon"} size="sm" />
              <span>主题：{appStore.theme === "dark" ? "深色" : "浅色"}</span>
            </button>

            <button type="button" class="menu-item" role="menuitem" onclick={handleOpenAbout}>
              <Icon name="info" size="sm" />
              <span>关于</span>
            </button>
          </div>
        {/if}
      </div>
    {:else}
      <button
        type="button"
        class="edit-btn"
        title="按当前顺序把所有控件重排为紧凑布局"
        onclick={() => onCompactRepack?.()}
      >
        <Icon name="compact" size="sm" />
        <span class="hide-narrow">一键紧凑排列</span>
      </button>

      <button
        type="button"
        class="header-btn inspector-toggle"
        title="控件属性"
        aria-label="打开控件属性"
        onclick={() => onToggleInspector?.()}
      >
        <Icon name="sliders" size="sm" />
      </button>

      <button type="button" class="edit-btn" onclick={() => onCancelEdit?.()}>
        取消
      </button>

      <button
        type="button"
        class="edit-btn edit-btn--primary"
        disabled={saving}
        onclick={() => onSaveEdit?.()}
      >
        {saving ? "保存中…" : "保存"}
      </button>
    {/if}
  </div>
</header>

{#if aboutOpen}
  <AboutModal onClose={() => (aboutOpen = false)} />
{/if}

<style>
  .panel-header {
    height: 44px;
    min-height: 44px;
    padding: 0 10px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    width: 100%;
    min-width: 0;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
    position: relative;
    z-index: 20;
  }

  .panel-header.is-editing {
    border-bottom-color: color-mix(in srgb, var(--ochre) 55%, var(--border-subtle));
  }

  .header-left {
    display: flex;
    align-items: center;
    flex: 1 1 auto;
    min-width: 0;
  }

  .header-right {
    display: flex;
    align-items: center;
    gap: 4px;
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

  .header-time {
    font-size: 12px;
    color: var(--text-muted);
    padding: 0 4px;
    user-select: none;
  }

  .header-btn {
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

  .header-btn:hover:not(:disabled),
  .header-btn.is-open {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .header-btn:disabled {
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

  .edit-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .inspector-toggle {
    display: none;
  }

  .overflow-anchor {
    position: relative;
  }

  .menu-backdrop {
    position: fixed;
    inset: 0;
    z-index: 30;
    cursor: default;
  }

  .overflow-menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    min-width: 148px;
    padding: 4px;
    border-radius: var(--radius-control);
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    box-shadow: var(--elev-float);
    display: flex;
    flex-direction: column;
    gap: 2px;
    z-index: 35;
  }

  .menu-item {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 34px;
    padding: 0 10px;
    border-radius: 5px;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-primary);
    text-align: left;
    white-space: nowrap;
    transition: background-color var(--dur-state) var(--ease-snap);
  }

  .menu-item:hover {
    background: var(--bg-hover);
  }

  @media (max-width: 859px) {
    .inspector-toggle {
      display: inline-flex;
    }
  }

  @media (max-width: 520px) {
    .hide-narrow {
      display: none;
    }

    .edit-btn {
      padding: 0 8px;
    }
  }
</style>
