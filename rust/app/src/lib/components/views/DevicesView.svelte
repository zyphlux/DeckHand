<script lang="ts">
  import { appStore } from "$lib/state/app.svelte";
  import { t, type MessageKey } from "$lib/i18n/index.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import ViewTopBar from "$lib/components/shell/ViewTopBar.svelte";
  import AudioSection from "$lib/components/studio/AudioSection.svelte";
  import DisplaysSection from "$lib/components/studio/DisplaysSection.svelte";
  import PhonesSection from "$lib/components/studio/PhonesSection.svelte";
  import PerformanceSection from "$lib/components/studio/PerformanceSection.svelte";

  type DeviceSectionId = "audio" | "displays" | "bluetooth" | "performance";

  interface DeviceSectionDef {
    id: DeviceSectionId;
    labelKey: MessageKey;
    icon: string;
  }

  const SECTIONS: readonly DeviceSectionDef[] = [
    { id: "audio", labelKey: "devices.sections.audio", icon: "output-volume" },
    { id: "displays", labelKey: "devices.sections.displays", icon: "display-sdr" },
    { id: "bluetooth", labelKey: "devices.sections.bluetooth", icon: "bluetooth" },
    { id: "performance", labelKey: "devices.sections.performance", icon: "performance" },
  ] as const;

  let scrollEl: HTMLDivElement | undefined = $state();
  let activeChip = $state<DeviceSectionId>("audio");
  let refreshing = $state(false);

  function scrollToSection(id: DeviceSectionId, smooth = true): void {
    activeChip = id;
    if (!scrollEl) return;
    const target = scrollEl.querySelector<HTMLElement>(`#devices-${id}`);
    if (!target) return;
    const stickyOffset = 52;
    const top = Math.max(0, target.offsetTop - stickyOffset);
    scrollEl.scrollTo({ top, behavior: smooth ? "smooth" : "auto" });
  }

  function handleScroll(): void {
    if (!scrollEl) return;
    const scrollTop = scrollEl.scrollTop + 72;
    let current: DeviceSectionId = "audio";
    for (const sec of SECTIONS) {
      const el = scrollEl.querySelector<HTMLElement>(`#devices-${sec.id}`);
      if (el && el.offsetTop <= scrollTop) {
        current = sec.id;
      }
    }
    activeChip = current;
  }

  // Respond to ?view=devices/<section> or deckhand://navigate { View: "devices/..." }.
  $effect(() => {
    const sec = appStore.activeSection;
    void appStore.navigationSeq;
    const el = scrollEl;
    if (!el || !sec) return;
    const normalized: DeviceSectionId | null =
      sec === "audio" || sec === "displays" || sec === "bluetooth" || sec === "performance"
        ? sec
        : sec === "phones"
          ? "bluetooth"
          : null;
    if (normalized) {
      queueMicrotask(() => scrollToSection(normalized, true));
    }
  });

  async function handleRefresh(): Promise<void> {
    if (refreshing) return;
    refreshing = true;
    await appStore.refreshState();
    refreshing = false;
    if (!appStore.hostError) {
      appStore.showToast(t("studio.refreshed"));
    }
  }
</script>

<section class="devices-view" aria-label={t("devices.title")}>
  <ViewTopBar title={t("devices.title")}>
    {#snippet actions()}
      <button
        type="button"
        class="top-action-btn"
        disabled={refreshing}
        onclick={() => void handleRefresh()}
      >
        <Icon name="refresh" size="sm" />
        <span class="hide-xs">{refreshing ? t("common.refreshing") : t("common.refresh")}</span>
      </button>
    {/snippet}
  </ViewTopBar>

  <div bind:this={scrollEl} class="devices-scroll" onscroll={handleScroll}>
    <nav class="sticky-chips" aria-label={t("devices.sectionsAria")}>
      <div class="sticky-chips__inner">
        {#each SECTIONS as sec (sec.id)}
          <button
            type="button"
            class={["section-chip", { "is-active": activeChip === sec.id }]}
            aria-current={activeChip === sec.id ? "true" : undefined}
            onclick={() => scrollToSection(sec.id, true)}
          >
            <Icon name={sec.icon} size="xs" />
            <span>{t(sec.labelKey)}</span>
          </button>
        {/each}
      </div>
    </nav>

    <div class="devices-content">
      {#if appStore.hostError}
        <div class="advisory advisory--danger" role="alert">
          <Icon name="alert" size="sm" />
          <span>{appStore.hostError}</span>
        </div>
      {/if}

      {#if !appStore.devices}
        <div class="loading-box">{t("studio.loadingDevices")}</div>
      {:else}
        <section id="devices-audio" class="device-section" aria-labelledby="heading-audio">
          <h2 id="heading-audio" class="section-heading">{t("devices.sections.audio")}</h2>
          <AudioSection devices={appStore.devices} />
        </section>

        <section id="devices-displays" class="device-section" aria-labelledby="heading-displays">
          <h2 id="heading-displays" class="section-heading">{t("devices.sections.displays")}</h2>
          <DisplaysSection devices={appStore.devices} />
        </section>

        <section id="devices-bluetooth" class="device-section" aria-labelledby="heading-bluetooth">
          <h2 id="heading-bluetooth" class="section-heading">{t("devices.sections.bluetooth")}</h2>
          <PhonesSection devices={appStore.devices} />
        </section>

        <section id="devices-performance" class="device-section" aria-labelledby="heading-perf">
          <h2 id="heading-perf" class="section-heading">{t("devices.sections.performance")}</h2>
          <PerformanceSection />
        </section>
      {/if}
    </div>
  </div>
</section>

<style>
  .devices-view {
    flex: 1;
    min-height: 0;
    width: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-canvas);
    overflow: hidden;
  }

  .top-action-btn {
    display: inline-flex;
    align-items: center;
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
  }

  .top-action-btn:hover:not(:disabled) {
    background: var(--bg-hover);
    border-color: var(--border-strong);
  }

  .top-action-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .devices-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    position: relative;
  }

  .sticky-chips {
    position: sticky;
    top: 0;
    z-index: 10;
    background: color-mix(in srgb, var(--bg-canvas) 92%, transparent);
    backdrop-filter: blur(8px);
    border-bottom: 1px solid var(--border-subtle);
    padding: 8px 16px;
  }

  .sticky-chips__inner {
    max-width: var(--content-max);
    margin: 0 auto;
    display: flex;
    align-items: center;
    gap: 6px;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .sticky-chips__inner::-webkit-scrollbar {
    display: none;
  }

  .section-chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 30px;
    padding: 0 12px;
    border-radius: 999px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    color: var(--text-secondary);
    font-size: var(--type-caption);
    font-weight: 500;
    white-space: nowrap;
    flex-shrink: 0;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      border-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .section-chip:hover {
    border-color: var(--border-strong);
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .section-chip.is-active {
    background: var(--accent-solid);
    border-color: var(--accent-solid);
    color: var(--accent-on-solid);
    font-weight: 600;
  }

  .devices-content {
    max-width: var(--content-max);
    margin: 0 auto;
    padding: var(--content-pad) var(--content-pad) 36px;
    display: flex;
    flex-direction: column;
    gap: 24px;
  }

  .device-section {
    display: flex;
    flex-direction: column;
    gap: 10px;
    scroll-margin-top: 56px;
  }

  .section-heading {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    color: var(--text-primary);
    line-height: 1.25;
  }

  .loading-box {
    padding: 40px 0;
    text-align: center;
    color: var(--text-muted);
    font-size: var(--type-caption);
  }

  @media (max-width: 540px) {
    .sticky-chips {
      padding: 8px 12px;
    }

    .devices-content {
      padding: 12px 12px 28px;
      gap: 20px;
    }

    .hide-xs {
      display: none;
    }
  }
</style>
