<script lang="ts">
  import type { DeviceState, DisplayItem } from "$lib/api/types";
  import { displayBrightnessPercent, isDisplayHdrSupported } from "$lib/deck/rules";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import Fader from "$lib/components/Fader.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    devices: DeviceState;
  }

  let { devices }: Props = $props();

  let busyId = $state<string | null>(null);

  const displayItems = $derived(
    devices.Displays.map((disp) => {
      const isHdr = disp.Color.Mode === "HDR";
      const hdrSupported = isDisplayHdrSupported(disp);
      const canSdr =
        isHdr && disp.Color.SdrPercent !== null && disp.Color.DevicePath !== null;
      return { disp, isHdr, hdrSupported, canSdr };
    })
  );

  async function toggleHdr(disp: DisplayItem, isHdr: boolean): Promise<void> {
    if (busyId) return;
    busyId = disp.Id;
    try {
      await appStore.sendCommand("display.hdr.set", disp.Id, isHdr ? 0 : 1);
      appStore.showToast(t("devices.displays.hdrSwitched"));
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("errors.operationFailed"),
        true
      );
    } finally {
      busyId = null;
    }
  }
</script>

{#if devices.Displays.length === 0}
  <article class="panel">
    <p class="panel__prose">{t("studio.displays.noneDetected")}</p>
  </article>
{:else}
  <div class="studio-grid">
    {#each displayItems as { disp, isHdr, hdrSupported, canSdr } (disp.Id)}
      <article class="panel">
        <div class="panel__head">
          <div class="panel__title-group">
            <span class={["panel__icon", { "panel__icon--ochre": isHdr }]}>
              <Icon name="display-sdr" />
            </span>
            <h3 class="panel__title">{disp.Name}</h3>
          </div>
          <div class="tag-row">
            <span class={["tag", { "tag--ochre": isHdr }]}>
              {disp.Color.Mode === "Unknown" ? t("studio.displays.colorUnknown") : disp.Color.Mode}
            </span>
            <span class="tag tabular">{disp.Width}×{disp.Height}</span>
            {#if disp.BrightnessSupported}
              <span class="tag tag--accent">DDC/CI</span>
            {/if}
          </div>
        </div>

        {#if disp.Color.Error}
          <p class="notice-inline">{hostError(null, disp.Color.Error)}</p>
        {/if}

        {#if hdrSupported}
          <button
            type="button"
            class="hdr-row"
            role="switch"
            aria-checked={isHdr}
            disabled={busyId === disp.Id}
            onclick={() => void toggleHdr(disp, isHdr)}
          >
            <div class="hdr-row__info">
              <Icon name="hdr" size="sm" />
              <span class="hdr-row__label">{t("devices.displays.hdrToggle")}</span>
              <span class="hdr-row__state">
                {isHdr ? t("devices.displays.hdrOn") : t("devices.displays.hdrOff")}
              </span>
            </div>
            <span class="switch" data-checked={isHdr} aria-hidden="true"></span>
          </button>
        {/if}

        {#if canSdr && disp.Color.DevicePath}
          <div class="fader-block">
            <span class="fader-block__label">{t("studio.displays.sdrBrightness")}</span>
            <Fader
              label={t("studio.displays.sdrBrightnessAria", { name: disp.Name })}
              value={Math.round(disp.Color.SdrPercent ?? 0)}
              color="ochre"
              onWrite={(v) =>
                appStore.writeNumeric("display.sdrWhiteLevel.set", disp.Color.DevicePath, v)
              }
            />
          </div>
        {/if}

        {#if disp.BrightnessSupported}
          <div class="fader-block">
            <span class="fader-block__label">{t("studio.displays.hardwareBrightness")}</span>
            <Fader
              label={t("studio.displays.hardwareBrightnessAria", { name: disp.Name })}
              value={displayBrightnessPercent(disp)}
              color="ochre"
              onWrite={(v) => appStore.writeNumeric("display.brightness.set", disp.Id, v)}
            />
          </div>
        {:else}
          <p class="notice-inline">
            {disp.Error ? hostError(null, disp.Error) : t("studio.displays.brightnessUnsupported")}
          </p>
        {/if}

        {#if disp.BrightnessSupported || canSdr || hdrSupported}
          <div class="action-bar">
            {#if disp.BrightnessSupported}
              <button
                type="button"
                class="btn btn--ghost"
                onclick={() => void appStore.pinToDeck("display-brightness", disp.Id, disp.Name)}
              >
                <Icon name="pin" size="sm" />
                <span>{t("studio.displays.pinBrightness")}</span>
              </button>
            {/if}
            {#if canSdr}
              <button
                type="button"
                class="btn btn--ghost"
                onclick={() =>
                  void appStore.pinToDeck("display-sdr", disp.Id, `${disp.Name} SDR`)
                }
              >
                <Icon name="pin" size="sm" />
                <span>{t("studio.displays.pinSdr")}</span>
              </button>
            {/if}
            {#if hdrSupported}
              <button
                type="button"
                class="btn btn--ghost"
                onclick={() => void appStore.pinToDeck("hdr", disp.Id, `${disp.Name} HDR`)}
              >
                <Icon name="pin" size="sm" />
                <span>{t("devices.displays.pinHdr")}</span>
              </button>
            {/if}
          </div>
        {/if}
      </article>
    {/each}
  </div>
{/if}

<style>
  .studio-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sp-3);
    align-items: start;
  }

  .panel {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-panel);
    box-shadow: inset 0 1px 0 var(--edge-highlight);
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    min-width: 0;
  }

  .panel__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
    flex-wrap: wrap;
  }

  .panel__title-group {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .panel__icon {
    display: inline-flex;
    color: var(--accent);
  }

  .panel__icon--ochre {
    color: var(--ochre);
  }

  .panel__title {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  .panel__prose {
    margin: 0;
    color: var(--text-secondary);
  }

  .tag-row {
    display: flex;
    align-items: center;
    gap: 5px;
    flex-wrap: wrap;
  }

  .hdr-row {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    min-height: 44px;
    padding: 8px 12px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    text-align: left;
  }

  .hdr-row:hover:not(:disabled) {
    border-color: var(--border-strong);
  }

  .hdr-row__info {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--ochre);
  }

  .hdr-row__label {
    font-size: var(--type-body);
    font-weight: 500;
    color: var(--text-primary);
  }

  .hdr-row__state {
    font-size: var(--type-caption);
    color: var(--text-muted);
  }

  .fader-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .fader-block__label {
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-secondary);
  }

  .action-bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--sp-2);
  }

  @media (max-width: 859px) {
    .studio-grid {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 540px) {
    .panel {
      padding: 14px;
    }
  }
</style>
