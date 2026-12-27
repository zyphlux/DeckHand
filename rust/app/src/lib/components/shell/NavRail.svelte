<script lang="ts">
  import type { MainView } from "$lib/state/app.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import { t, type MessageKey } from "$lib/i18n/index.svelte";
  import BrandMark from "$lib/icons/BrandMark.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    activeView: MainView;
    onSelectView: (view: MainView) => void;
  }

  let { activeView, onSelectView }: Props = $props();

  interface NavItem {
    view: MainView;
    labelKey: MessageKey;
    icon: string;
    shortcut: string;
  }

  const NAV_ITEMS: readonly NavItem[] = [
    { view: "control", labelKey: "nav.control", icon: "scene", shortcut: "Ctrl+1" },
    { view: "devices", labelKey: "nav.devices", icon: "sliders", shortcut: "Ctrl+2" },
    { view: "automate", labelKey: "nav.automate", icon: "action", shortcut: "Ctrl+3" },
    { view: "settings", labelKey: "nav.settings", icon: "settings", shortcut: "Ctrl+4" },
  ] as const;

  // Reading the cache here keeps the check in the main window; the flyout never marks a release as seen.
  $effect(() => {
    void appStore.loadUpdate();
  });

  const updateBadge = $derived(appStore.update?.Available === true);

  const themeLabel = $derived(
    appStore.theme === "dark" ? t("nav.switchToLight") : t("nav.switchToDark")
  );
</script>

<nav class="nav-rail" aria-label={t("nav.aria")}>
  <div class="nav-rail__brand">
    <BrandMark size={22} />
    <span class="nav-rail__wordmark">DeckHand</span>
  </div>

  <div class="nav-rail__items">
    {#each NAV_ITEMS as item (item.view)}
      <button
        type="button"
        class={["nav-btn", { "is-active": activeView === item.view }]}
        aria-current={activeView === item.view ? "page" : undefined}
        aria-label={item.view === "settings" && updateBadge
          ? `${t(item.labelKey)}, ${t("update.navBadge")}`
          : t(item.labelKey)}
        title={item.view === "settings" && updateBadge
          ? `${t(item.labelKey)} (${item.shortcut}), ${t("update.navBadge")}`
          : `${t(item.labelKey)} (${item.shortcut})`}
        onclick={() => onSelectView(item.view)}
      >
        <span class="nav-btn__icon" aria-hidden="true">
          <Icon name={item.icon} size="md" />
          {#if item.view === "settings" && updateBadge}
            <span class="nav-btn__badge"></span>
          {/if}
        </span>
        <span class="nav-btn__label">{t(item.labelKey)}</span>
      </button>
    {/each}
  </div>

  <div class="nav-rail__foot">
    <button
      type="button"
      class="nav-btn nav-btn--theme"
      aria-label={t("nav.themeTooltip")}
      title={themeLabel}
      onclick={() => appStore.toggleTheme()}
    >
      <span class="nav-btn__icon" aria-hidden="true">
        <Icon name={appStore.theme === "dark" ? "sun" : "moon"} size="md" />
      </span>
      <span class="nav-btn__label">{themeLabel}</span>
    </button>
  </div>
</nav>

<style>
  .nav-rail {
    width: 56px;
    flex-shrink: 0;
    background: var(--bg-surface);
    border-right: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    user-select: none;
    z-index: 15;
  }

  .nav-rail__brand {
    height: 44px;
    min-height: 44px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 9px;
    padding: 0 8px;
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }

  .nav-rail__wordmark {
    display: none;
    font-family: var(--font-display);
    font-size: 16px;
    font-weight: 600;
    letter-spacing: 0.01em;
    color: var(--text-primary);
    white-space: nowrap;
  }

  .nav-rail__items {
    flex: 1 1 auto;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 6px;
  }

  .nav-rail__foot {
    padding: 8px 6px;
    border-top: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
  }

  .nav-btn {
    position: relative;
    width: 100%;
    height: 40px;
    border-radius: var(--radius-control);
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 0;
    color: var(--text-secondary);
    font-size: var(--type-body);
    font-weight: 500;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .nav-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .nav-btn.is-active {
    background: var(--accent-tint);
    color: var(--text-primary);
  }

  .nav-btn.is-active::before {
    content: "";
    position: absolute;
    left: 0;
    top: 8px;
    bottom: 8px;
    width: 3px;
    border-radius: 0 2px 2px 0;
    background: var(--accent);
  }

  .nav-btn__icon {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .nav-btn__badge {
    position: absolute;
    top: -2px;
    right: -3px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 2px var(--bg-surface);
  }

  .nav-btn.is-active .nav-btn__icon {
    color: var(--accent);
  }

  .nav-btn__label {
    display: none;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Expanded rail with labels at >= 1100 px (spec §8.2) */
  @media (min-width: 1100px) {
    .nav-rail {
      width: 200px;
    }

    .nav-rail__brand {
      justify-content: flex-start;
      padding: 0 14px;
    }

    .nav-rail__wordmark {
      display: inline;
    }

    .nav-rail__items,
    .nav-rail__foot {
      padding: 8px 10px;
    }

    .nav-btn {
      justify-content: flex-start;
      padding: 0 12px;
    }

    .nav-btn__label {
      display: inline;
    }
  }

  /* Bottom tab bar under 560 px (spec §8.2) */
  @media (max-width: 559px) {
    .nav-rail {
      order: 2;
      width: 100%;
      height: 54px;
      flex-direction: row;
      align-items: stretch;
      border-right: none;
      border-top: 1px solid var(--border-subtle);
    }

    .nav-rail__brand {
      display: none;
    }

    .nav-rail__items {
      flex-direction: row;
      align-items: stretch;
      gap: 2px;
      padding: 4px 6px;
    }

    .nav-rail__foot {
      padding: 4px 6px 4px 4px;
      border-top: none;
      border-left: 1px solid var(--border-subtle);
      flex-direction: row;
      align-items: center;
      flex-shrink: 0;
    }

    .nav-btn {
      flex: 1 1 0%;
      height: 100%;
      flex-direction: column;
      justify-content: center;
      gap: 3px;
      padding: 2px 4px;
    }

    .nav-btn.is-active::before {
      left: 14px;
      right: 14px;
      top: 0;
      bottom: auto;
      width: auto;
      height: 2.5px;
      border-radius: 0 0 2px 2px;
    }

    .nav-btn__label {
      display: inline;
      font-size: 10px;
      line-height: 1.1;
    }

    .nav-btn--theme {
      flex: 0 0 auto;
      width: 40px;
      height: 40px;
    }

    .nav-btn--theme .nav-btn__label {
      display: none;
    }
  }
</style>
