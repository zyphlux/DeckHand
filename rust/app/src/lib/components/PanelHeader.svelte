<script lang="ts">
  import { goto } from "$app/navigation";
  import { openWindow, shouldUseMock } from "$lib/api/client";
  import type { DeckPage, UiLanguageSetting } from "$lib/api/types";
  import { formatTimeShort, hostError, t } from "$lib/i18n/index.svelte";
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
    flyoutTitle?: string;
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
    flyoutTitle = "",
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

  const timeText = $derived(formatTimeShort(now));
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
      void openWindow("studio").catch((err) =>
        appStore.showToast(hostError(null, err instanceof Error ? err.message : undefined), true)
      );
    }
  }

  function handleOpenMain(): void {
    menuOpen = false;
    if (shouldUseMock()) {
      void goto("/");
    } else {
      void openWindow("main").catch((err) =>
        appStore.showToast(hostError(null, err instanceof Error ? err.message : undefined), true)
      );
    }
  }

  function handleEditClick(): void {
    menuOpen = false;
    if (onEnterEdit) {
      onEnterEdit();
    } else if (shouldUseMock()) {
      void goto("/?edit=1");
    } else {
      void openWindow("main").catch((err) =>
        appStore.showToast(hostError(null, err instanceof Error ? err.message : undefined), true)
      );
    }
  }

  function handleToggleTheme(): void {
    menuOpen = false;
    appStore.toggleTheme();
  }

  function handleSetLanguage(pref: UiLanguageSetting): void {
    menuOpen = false;
    void appStore.setLanguage(pref);
  }

  function handleOpenAbout(): void {
    menuOpen = false;
    aboutOpen = true;
  }
</script>

<svelte:window onkeydown={handleWindowKeyDown} />

<header class={["panel-header", { "is-editing": editing }]}>
  <div class="header-left">
    {#if flyout}
      <span class="flyout-title">{flyoutTitle || t("flyout.defaultPageName")}</span>
    {:else if pages.length > 0}
      <PageTabs
        {pages}
        {activePageId}
        {homePageId}
        {editing}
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
          title={appStore.hostError ?? t("header.offlineTooltip")}
          onclick={() => void appStore.refreshState()}
        >
          <span class="offline-dot" aria-hidden="true"></span>
          <span>{t("common.offline")}</span>
        </button>
      {/if}

      <span class="header-time tabular" aria-label={t("header.currentTime")}>{timeText}</span>

      <button
        type="button"
        class="header-btn"
        title={t("header.editPanel")}
        aria-label={t("header.editPanel")}
        disabled={!appStore.deck}
        onclick={handleEditClick}
      >
        <Icon name="edit" size="sm" />
      </button>

      <div class="overflow-anchor">
        <button
          type="button"
          class={["header-btn", { "is-open": menuOpen }]}
          title={t("header.more")}
          aria-label={t("header.moreMenu")}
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
            aria-label={t("header.closeMenu")}
            onclick={() => (menuOpen = false)}
          ></button>

          <div class="overflow-menu" role="menu">
            {#if flyout}
              <button type="button" class="menu-item" role="menuitem" onclick={handleOpenMain}>
                <Icon name="scene" size="sm" />
                <span>{t("header.mainWindow")}</span>
              </button>
            {/if}

            <button type="button" class="menu-item" role="menuitem" onclick={handleOpenStudio}>
              <Icon name="studio" size="sm" />
              <span>{t("header.studio")}</span>
            </button>

            <button type="button" class="menu-item" role="menuitem" onclick={handleToggleTheme}>
              <Icon name={appStore.theme === "dark" ? "sun" : "moon"} size="sm" />
              <span>
                {t("header.themeLabel", {
                  mode: appStore.theme === "dark" ? t("header.themeDark") : t("header.themeLight"),
                })}
              </span>
            </button>

            <div class="menu-divider" role="separator"></div>

            <div class="menu-lang" role="group" aria-label={t("header.language")}>
              <div class="menu-lang__head">
                <Icon name="globe" size="sm" />
                <span>{t("header.language")}</span>
              </div>
              <div class="menu-lang__choices">
                <button
                  type="button"
                  class={["lang-btn", { "is-active": appStore.languagePref === "zh-CN" }]}
                  aria-pressed={appStore.languagePref === "zh-CN"}
                  onclick={() => handleSetLanguage("zh-CN")}
                >
                  中文
                </button>
                <button
                  type="button"
                  class={["lang-btn", { "is-active": appStore.languagePref === "en" }]}
                  aria-pressed={appStore.languagePref === "en"}
                  onclick={() => handleSetLanguage("en")}
                >
                  English
                </button>
                <button
                  type="button"
                  class={["lang-btn", { "is-active": appStore.languagePref === null }]}
                  aria-pressed={appStore.languagePref === null}
                  onclick={() => handleSetLanguage(null)}
                >
                  {t("header.languageSystem")}
                </button>
              </div>
            </div>

            <div class="menu-divider" role="separator"></div>

            <button type="button" class="menu-item" role="menuitem" onclick={handleOpenAbout}>
              <Icon name="info" size="sm" />
              <span>{t("header.about")}</span>
            </button>
          </div>
        {/if}
      </div>
    {:else}
      <button
        type="button"
        class="edit-btn"
        title={t("header.compactLayoutTitle")}
        onclick={() => onCompactRepack?.()}
      >
        <Icon name="compact" size="sm" />
        <span class="hide-narrow">{t("header.compactLayout")}</span>
      </button>

      <button
        type="button"
        class="header-btn inspector-toggle"
        title={t("header.inspector")}
        aria-label={t("header.openInspector")}
        onclick={() => onToggleInspector?.()}
      >
        <Icon name="sliders" size="sm" />
      </button>

      <button type="button" class="edit-btn" onclick={() => onCancelEdit?.()}>
        {t("common.cancel")}
      </button>

      <button
        type="button"
        class="edit-btn edit-btn--primary"
        disabled={saving}
        onclick={() => onSaveEdit?.()}
      >
        {saving ? t("common.saving") : t("common.save")}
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

  .flyout-title {
    font-size: var(--type-body);
    font-weight: 600;
    color: var(--text-primary);
    padding: 0 4px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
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
    white-space: nowrap;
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
    min-width: 212px;
    max-width: calc(100vw - 20px);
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

  .menu-divider {
    height: 1px;
    margin: 3px 6px;
    background: var(--border-subtle);
  }

  .menu-lang {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 5px 8px 6px;
  }

  .menu-lang__head {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--type-micro);
    font-weight: 500;
    color: var(--text-muted);
    padding: 0 2px;
  }

  .menu-lang__choices {
    display: flex;
    align-items: stretch;
    gap: 3px;
    padding: 2px;
    border-radius: 6px;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
  }

  .lang-btn {
    flex: 1 1 0%;
    min-width: 0;
    height: 26px;
    padding: 0 6px;
    border-radius: 4px;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .lang-btn:hover:not(.is-active) {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .lang-btn.is-active {
    background: var(--accent-solid);
    color: var(--accent-on-solid);
    font-weight: 600;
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
