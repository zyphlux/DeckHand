<script lang="ts">
  import type { DeviceState } from "$lib/api/types";
  import { displayBrightnessPercent } from "$lib/deck/rules";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import Fader from "$lib/components/Fader.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    devices: DeviceState;
  }

  let { devices }: Props = $props();

  const displayItems = $derived(
    devices.Displays.map((disp) => {
      const isHdr = disp.Color.Mode === "HDR";
      const canSdr =
        isHdr && disp.Color.SdrPercent !== null && disp.Color.DevicePath !== null;
      return { disp, isHdr, canSdr };
    })
  );
</script>

{#if devices.Displays.length === 0}
  <article class="panel">
    <p class="panel__prose">{t("studio.displays.noneDetected")}</p>
  </article>
{:else}
  <div class="studio-grid">
    {#each displayItems as { disp, isHdr, canSdr } (disp.Id)}
      <article class="panel">
        <div class="panel__head">
          <div class="panel__title-group">
            <span class={["panel__icon", { "panel__icon--ochre": isHdr }]}>
              <Icon name="display-sdr" />
            </span>
            <h2 class="panel__title">{disp.Name}</h2>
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

        {#if disp.BrightnessSupported || canSdr}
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
    gap: var(--sp-4);
    align-items: start;
  }

  .panel {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-panel);
    box-shadow: inset 0 1px 0 var(--edge-highlight);
    padding: 18px 20px;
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
    font-size: 15px;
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
