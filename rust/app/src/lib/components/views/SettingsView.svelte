<script lang="ts">
  import type { UiLanguageSetting } from "$lib/api/types";
  import { cloneProfile, normalizeLegacyAccents, orderedPages, validateDeck } from "$lib/deck/rules";
  import { displayPageName, hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import BrandMark from "$lib/icons/BrandMark.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import ViewTopBar from "$lib/components/shell/ViewTopBar.svelte";

  const APP_VERSION = "0.1.0";

  let scrollEl: HTMLDivElement | undefined = $state();
  let busy = $state(false);
  let commsHighlight = $state(false);

  const profile = $derived(appStore.deck);
  const pages = $derived(profile ? orderedPages(profile) : []);
  const comms = $derived(appStore.devices?.CommsSync ?? null);

  const memorySummary = $derived.by(() => {
    const m = appStore.metrics;
    if (!m || m.MemoryTotal <= 0) return "—";
    const used = (m.MemoryUsed / 1073741824).toFixed(1);
    const total = (m.MemoryTotal / 1073741824).toFixed(0);
    return `${used} / ${total} GB`;
  });

  // Sample metrics once when visiting Settings so the About section shows memory.
  $effect(() => {
    if (!appStore.metrics) {
      void appStore.sampleMetrics();
    }
  });

  // Scroll to #settings-comms when navigated via settings/comms (from Devices -> Audio).
  $effect(() => {
    const sec = appStore.activeSection;
    void appStore.navigationSeq;
    const el = scrollEl;
    if (!el || sec !== "comms") return;
    const target = el.querySelector<HTMLElement>("#settings-comms");
    if (!target) return;
    queueMicrotask(() => {
      target.scrollIntoView({ behavior: "smooth", block: "start" });
      commsHighlight = true;
      setTimeout(() => {
        commsHighlight = false;
      }, 1200);
    });
  });

  async function handleSelectLanguage(pref: UiLanguageSetting): Promise<void> {
    await appStore.setLanguage(pref);
  }

  async function handleFlyoutPageChange(nextId: string): Promise<void> {
    if (!profile || busy) return;
    busy = true;
    try {
      const next = cloneProfile(normalizeLegacyAccents(profile));
      if (nextId) {
        next.FlyoutPageId = nextId;
      } else {
        delete next.FlyoutPageId;
      }
      const err = validateDeck(next);
      if (err) {
        appStore.showToast(err, true);
        return;
      }
      await appStore.saveDeck(next);
      appStore.showToast(t("settings.trayUpdated"));
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("deck.saveFailed"),
        true
      );
    } finally {
      busy = false;
    }
  }

  function handleEditTrayPanel(): void {
    const flyoutId = profile?.FlyoutPageId;
    const target =
      flyoutId && profile?.Pages.some((p) => p.Id === flyoutId) ? flyoutId : "flyout";
    appStore.openControlEdit(target);
  }

  async function toggleComms(which: "output" | "input"): Promise<void> {
    if (!comms || busy) return;
    const current = which === "output" ? comms.Output : comms.Input;
    busy = true;
    try {
      await appStore.sendCommand("audio.commsync.set", which, current ? 0 : 1);
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("errors.operationFailed"),
        true
      );
    } finally {
      busy = false;
    }
  }
</script>

<section class="settings-view" aria-label={t("settings.title")}>
  <ViewTopBar title={t("settings.title")} />

  <div bind:this={scrollEl} class="settings-scroll">
    <div class="settings-content">
      <!-- Language & Appearance -->
      <article class="settings-panel">
        <div class="panel__head">
          <div class="panel__title-group">
            <span class="panel__icon panel__icon--accent">
              <Icon name="globe" size="sm" />
            </span>
            <h2 class="panel__title">{t("settings.appearanceTitle")}</h2>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-row__info">
            <span class="setting-row__label">{t("settings.languageLabel")}</span>
            <span class="setting-row__desc">{t("settings.languageDesc")}</span>
          </div>

          <div class="segmented" role="group" aria-label={t("settings.languageLabel")}>
            <button
              type="button"
              class={["seg-btn", { "is-active": appStore.languagePref === "zh-CN" }]}
              aria-pressed={appStore.languagePref === "zh-CN"}
              onclick={() => void handleSelectLanguage("zh-CN")}
            >
              中文
            </button>
            <button
              type="button"
              class={["seg-btn", { "is-active": appStore.languagePref === "en" }]}
              aria-pressed={appStore.languagePref === "en"}
              onclick={() => void handleSelectLanguage("en")}
            >
              English
            </button>
            <button
              type="button"
              class={["seg-btn", { "is-active": appStore.languagePref === null }]}
              aria-pressed={appStore.languagePref === null}
              onclick={() => void handleSelectLanguage(null)}
            >
              {t("header.languageSystem")}
            </button>
          </div>
        </div>

        <div class="setting-divider"></div>

        <div class="setting-row">
          <div class="setting-row__info">
            <span class="setting-row__label">{t("settings.themeLabel")}</span>
            <span class="setting-row__desc">{t("settings.themeDesc")}</span>
          </div>

          <div class="segmented" role="group" aria-label={t("settings.themeLabel")}>
            <button
              type="button"
              class={["seg-btn", { "is-active": appStore.theme === "dark" }]}
              aria-pressed={appStore.theme === "dark"}
              onclick={() => void appStore.setTheme("dark")}
            >
              <Icon name="moon" size="xs" />
              <span>{t("header.themeDark")}</span>
            </button>
            <button
              type="button"
              class={["seg-btn", { "is-active": appStore.theme === "light" }]}
              aria-pressed={appStore.theme === "light"}
              onclick={() => void appStore.setTheme("light")}
            >
              <Icon name="sun" size="xs" />
              <span>{t("header.themeLight")}</span>
            </button>
          </div>
        </div>
      </article>

      <!-- Tray panel -->
      <article class="settings-panel">
        <div class="panel__head">
          <div class="panel__title-group">
            <span class="panel__icon panel__icon--violet">
              <Icon name="flyout" size="sm" />
            </span>
            <h2 class="panel__title">{t("settings.trayTitle")}</h2>
          </div>
        </div>

        <p class="panel__prose">{t("settings.trayDesc")}</p>

        <div class="tray-controls">
          <label class="field tray-select-field">
            <span class="field__label">{t("settings.trayPageLabel")}</span>
            <select
              class="select"
              value={profile?.FlyoutPageId ?? ""}
              disabled={!profile || busy}
              onchange={(e) =>
                void handleFlyoutPageChange((e.currentTarget as HTMLSelectElement).value)
              }
            >
              <option value="">{t("settings.trayBuiltIn")}</option>
              {#each pages as p (p.Id)}
                <option value={p.Id}>{displayPageName(p.Name)}</option>
              {/each}
            </select>
          </label>

          <button
            type="button"
            class="btn tray-edit-btn"
            disabled={!profile}
            onclick={handleEditTrayPanel}
          >
            <Icon name="edit" size="sm" />
            <span>{t("settings.trayEditBtn")}</span>
          </button>
        </div>
      </article>

      <!-- Communication device sync -->
      <article
        id="settings-comms"
        class={["settings-panel", { "is-highlighted": commsHighlight }]}
      >
        <div class="panel__head">
          <div class="panel__title-group">
            <span class="panel__icon panel__icon--sage">
              <Icon name="sync" size="sm" />
            </span>
            <h2 class="panel__title">{t("settings.commsTitle")}</h2>
          </div>
          {#if comms}
            <span class={["tag", { "tag--sage": comms.Output || comms.Input }]}>
              {comms.Output || comms.Input
                ? t("studio.audio.syncEnabled")
                : t("studio.audio.syncDisabled")}
            </span>
          {/if}
        </div>

        <p class="panel__prose">{t("studio.audio.commsDesc")}</p>

        {#if !comms}
          <p class="notice-inline">{t("studio.audio.commsUnavailable")}</p>
        {:else}
          <div class="sync-list">
            <button
              type="button"
              class="sync-row"
              role="switch"
              aria-checked={comms.Output}
              disabled={busy}
              onclick={() => void toggleComms("output")}
            >
              <div class="sync-row__info">
                <span class="sync-row__title">{t("studio.audio.commsOutputTitle")}</span>
                <span class="sync-row__sub">
                  {t("studio.audio.commsCurrent", {
                    name: comms.OutputDevice ?? t("common.unknown"),
                  })}
                </span>
              </div>
              <span class="switch" data-checked={comms.Output} aria-hidden="true"></span>
            </button>

            <button
              type="button"
              class="sync-row"
              role="switch"
              aria-checked={comms.Input}
              disabled={busy}
              onclick={() => void toggleComms("input")}
            >
              <div class="sync-row__info">
                <span class="sync-row__title">{t("studio.audio.commsInputTitle")}</span>
                <span class="sync-row__sub">
                  {t("studio.audio.commsCurrent", {
                    name: comms.InputDevice ?? t("common.unknown"),
                  })}
                </span>
              </div>
              <span class="switch" data-checked={comms.Input} aria-hidden="true"></span>
            </button>
          </div>

          {#if comms.Error}
            <div class="advisory advisory--danger" role="alert">
              <Icon name="alert" size="sm" />
              <span>{hostError(null, comms.Error)}</span>
            </div>
          {/if}

          {#if comms.ExternalService}
            <div class="advisory" role="note">
              <Icon name="alert" size="sm" />
              <span>{t("studio.audio.commsExternalWarning")}</span>
            </div>
          {/if}
        {/if}
      </article>

      <!-- About -->
      <article class="settings-panel">
        <div class="about-brand">
          <BrandMark size={28} />
          <div>
            <h2 class="about-name">DeckHand</h2>
            <p class="about-sub">{t("about.subtitle")}</p>
          </div>
        </div>

        <div class="about-list">
          <div class="about-row">
            <span class="about-key">{t("settings.version")}</span>
            <span class="about-val tabular">{APP_VERSION}</span>
          </div>
          <div class="about-row">
            <span class="about-key">{t("about.hostStatus")}</span>
            <span class="about-status">
              <span
                class={[
                  "status-dot",
                  {
                    "status-dot--danger": !appStore.connected && !appStore.loading,
                    "status-dot--warn": appStore.loading,
                  },
                ]}
                aria-hidden="true"
              ></span>
              <span class="about-val">
                {appStore.loading
                  ? t("studio.connecting")
                  : appStore.connected
                    ? t("common.online")
                    : t("common.offline")}
              </span>
              {#if !appStore.connected && !appStore.loading}
                <button
                  type="button"
                  class="reconnect-btn"
                  onclick={() => void appStore.refreshState()}
                >
                  {t("settings.reconnect")}
                </button>
              {/if}
            </span>
          </div>
          <div class="about-row">
            <span class="about-key">{t("settings.systemMemory")}</span>
            <span class="about-val tabular">{memorySummary}</span>
          </div>
          <div class="about-row">
            <span class="about-key">{t("about.lastSync")}</span>
            <span class="about-val tabular">{appStore.observedText}</span>
          </div>
          <div class="about-row">
            <span class="about-key">{t("about.protocolVersion")}</span>
            <span class="about-val tabular">local-ipc v1.2</span>
          </div>
        </div>
      </article>
    </div>
  </div>
</section>

<style>
  .settings-view {
    flex: 1;
    min-height: 0;
    width: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-canvas);
    overflow: hidden;
  }

  .settings-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
  }

  .settings-content {
    max-width: 720px;
    margin: 0 auto;
    padding: 16px 16px 36px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .settings-panel {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-panel);
    box-shadow: inset 0 1px 0 var(--edge-highlight);
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    scroll-margin-top: 16px;
    transition: border-color var(--dur-panel) var(--ease-panel);
  }

  .settings-panel.is-highlighted {
    border-color: var(--accent);
  }

  .panel__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .panel__title-group {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .panel__icon {
    display: inline-flex;
    color: var(--text-secondary);
  }

  .panel__icon--accent {
    color: var(--accent);
  }

  .panel__icon--sage {
    color: var(--sage);
  }

  .panel__icon--violet {
    color: var(--violet);
  }

  .panel__title {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  .panel__prose {
    margin: 0;
    font-size: var(--type-body);
    color: var(--text-secondary);
    line-height: 1.5;
  }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    flex-wrap: wrap;
  }

  .setting-row__info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    flex: 1 1 200px;
  }

  .setting-row__label {
    font-size: var(--type-body);
    font-weight: 500;
    color: var(--text-primary);
  }

  .setting-row__desc {
    font-size: var(--type-caption);
    color: var(--text-muted);
  }

  .setting-divider {
    height: 1px;
    background: var(--border-subtle);
  }

  .segmented {
    display: inline-flex;
    align-items: stretch;
    gap: 3px;
    padding: 3px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
  }

  .seg-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    height: 30px;
    padding: 0 11px;
    border-radius: 5px;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-secondary);
    white-space: nowrap;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .seg-btn:hover:not(.is-active) {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .seg-btn.is-active {
    background: var(--accent-solid);
    color: var(--accent-on-solid);
    font-weight: 600;
  }

  .tray-controls {
    display: flex;
    align-items: flex-end;
    gap: 10px;
    flex-wrap: wrap;
  }

  .tray-select-field {
    flex: 1 1 220px;
    min-width: 0;
  }

  .tray-edit-btn {
    flex-shrink: 0;
  }

  .sync-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .sync-row {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 52px;
    padding: 10px 14px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    text-align: left;
  }

  .sync-row:hover:not(:disabled) {
    border-color: var(--border-strong);
  }

  .sync-row__info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .sync-row__title {
    font-size: var(--type-body);
    font-weight: 500;
    color: var(--text-primary);
  }

  .sync-row__sub {
    font-size: var(--type-caption);
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .about-brand {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .about-name {
    margin: 0;
    font-family: var(--font-display);
    font-size: 16px;
    font-weight: 600;
    line-height: 1.15;
  }

  .about-sub {
    margin: 2px 0 0;
    font-size: var(--type-caption);
    color: var(--text-muted);
  }

  .about-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 10px;
    border-top: 1px solid var(--border-subtle);
  }

  .about-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    font-size: var(--type-caption);
  }

  .about-key {
    color: var(--text-muted);
  }

  .about-val {
    color: var(--text-primary);
    font-weight: 500;
  }

  .about-status {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .reconnect-btn {
    margin-left: 4px;
    padding: 2px 8px;
    border-radius: 4px;
    background: var(--accent-tint);
    color: var(--accent);
    font-size: 11px;
    font-weight: 600;
  }

  .reconnect-btn:hover {
    background: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  @media (max-width: 540px) {
    .settings-content {
      padding: 12px 12px 28px;
    }

    .settings-panel {
      padding: 14px;
    }
  }
</style>
