<script lang="ts">
  import type { DeviceState } from "$lib/api/types";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import Fader from "$lib/components/Fader.svelte";
  import MixerRow from "$lib/components/controls/MixerRow.svelte";
  import PinButton from "$lib/components/PinButton.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    devices: DeviceState;
  }

  let { devices }: Props = $props();

  let busy = $state(false);

  const audio = $derived(devices.Audio);
  const defaultOut = $derived(audio.Devices.find((d) => d.IsDefault) ?? null);
  const input = $derived(devices.Input);
  const defaultMic = $derived(input?.Devices.find((d) => d.IsDefault) ?? null);
  const apps = $derived(devices.Apps ?? []);
  const comms = $derived(devices.CommsSync);

  async function runAction(fn: () => Promise<void>, successToast?: string): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      await fn();
      if (successToast) appStore.showToast(successToast);
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("errors.operationFailed"),
        true
      );
    } finally {
      busy = false;
    }
  }

  async function selectOutput(id: string): Promise<void> {
    await runAction(async () => {
      await appStore.sendCommand("audio.output.set", id);
    }, t("studio.audio.outputSwitched"));
  }

  async function selectInput(id: string): Promise<void> {
    await runAction(async () => {
      await appStore.sendCommand("audio.input.set", id);
    }, t("studio.audio.micSwitched"));
  }

  async function toggleOutputMute(): Promise<void> {
    await runAction(async () => {
      await appStore.sendCommand("audio.mute.set", null, audio.Muted ? 0 : 1);
    });
  }

  async function toggleInputMute(): Promise<void> {
    if (!input) return;
    await runAction(async () => {
      await appStore.sendCommand("audio.input.mute.set", null, input.Muted ? 0 : 1);
    });
  }

  /** Windows names endpoints "Speakers (Realtek USB Audio)"; the driver part is secondary. */
  function splitDeviceName(name: string): [string, string] {
    const match = /^(.+?)\s*\(([^()]+)\)$/.exec(name);
    return match ? [match[1], match[2]] : [name, ""];
  }
</script>

{#snippet deviceName(name: string, [main, driver] = splitDeviceName(name))}
  <span class="device-name" title={name}>
    {main}{#if driver}<span class="device-name__driver">{driver}</span>{/if}
  </span>
{/snippet}

<div class="studio-grid">
  <!-- Output audio panel -->
  <article class="panel">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon panel__icon--accent">
          <Icon name="output-volume" />
        </span>
        <h3 class="panel__title">{t("studio.audio.outputTitle")}</h3>
        {#if audio.Muted}
          <span class="tag tag--danger">{t("studio.audio.muted")}</span>
        {:else}
          <span class="tag tag--accent">{t("studio.audio.defaultChannel")}</span>
        {/if}
      </div>
      <!-- Pins for the whole list sit with the panel title; per-device pins sit on each row. -->
      <div class="panel__tools">
        {#if audio.Devices.length > 0}
          <PinButton
            iconOnly
            kind="output-picker"
            target={null}
            displayTitle={t("kinds.output-picker.label")}
            label={t("addFlow.pinOutputPicker")}
          />
        {/if}
        {#if audio.Devices.length >= 2 && defaultOut && !audio.Error}
          <PinButton
            iconOnly
            kind="audio-cycle"
            target={null}
            displayTitle={t("kinds.audio-cycle.label")}
            label={t("studio.audio.pinCycleOutput")}
            icon="audio-cycle"
          />
        {/if}
      </div>
    </div>

    {#if audio.Error}
      <div class="advisory advisory--danger" role="alert">
        <Icon name="alert" size="sm" />
        <span>{hostError(null, audio.Error)}</span>
      </div>
    {/if}

    <div class="device-list" role="radiogroup" aria-label={t("studio.audio.outputDevicesAria")}>
      {#each audio.Devices as dev (dev.Id)}
        <div class="device-row quiet-tools">
          <button
            type="button"
            class={["device-select", { "is-current": dev.IsDefault }]}
            role="radio"
            aria-checked={dev.IsDefault}
            disabled={busy}
            onclick={() => {
              if (!dev.IsDefault) void selectOutput(dev.Id);
            }}
          >
            <span class="device-radio" aria-hidden="true"></span>
            {@render deviceName(dev.Name)}
            {#if dev.IsDefault}
              <span class="tag tag--accent">{t("studio.audio.current")}</span>
            {/if}
          </button>

          <PinButton iconOnly kind="audio-device" target={dev.Id} displayTitle={dev.Name} />
        </div>
      {/each}
    </div>

    {#if defaultOut && !audio.Error}
      <div class="fader-block">
        <div class="fader-block__label quiet-tools">
          <span>{t("studio.audio.masterVolume")}</span>
          <span class="fader-block__device">{defaultOut.Name}</span>
          <PinButton
            iconOnly
            kind="output-volume"
            target={null}
            displayTitle={t("kinds.output-volume.label")}
            label={t("studio.audio.pinMasterVolume")}
          />
        </div>
        <Fader
          label={t("studio.audio.masterVolume")}
          value={Math.round(audio.Volume * 100)}
          color="accent"
          muted={audio.Muted}
          command="audio.volume.set"
          resourceId={null}
        />
      </div>

      <div class="action-bar">
        <button
          type="button"
          class={["btn", { "btn--muted-active": audio.Muted }]}
          disabled={busy}
          onclick={() => void toggleOutputMute()}
        >
          <Icon name={audio.Muted ? "output-volume" : "mute"} size="sm" />
          <span>{audio.Muted ? t("studio.audio.unmuteOutput") : t("studio.audio.muteOutput")}</span>
        </button>
      </div>
    {:else}
      <p class="notice-inline">{t("studio.audio.noDefaultOutput")}</p>
    {/if}
  </article>

  <!-- Microphone panel -->
  <article class="panel">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon panel__icon--sage">
          <Icon name="input-volume" />
        </span>
        <h3 class="panel__title">{t("studio.audio.micTitle")}</h3>
        {#if !input || !defaultMic}
          <span class="tag">{t("studio.audio.noDevice")}</span>
        {:else if input.Muted}
          <span class="tag tag--danger">{t("studio.audio.muted")}</span>
        {:else}
          <span class="tag tag--sage">{t("studio.audio.active")}</span>
        {/if}
      </div>
      {#if input && input.Devices.length > 0}
        <div class="panel__tools">
          <PinButton
            iconOnly
            kind="input-picker"
            target={null}
            displayTitle={t("kinds.input-picker.label")}
            label={t("addFlow.pinInputPicker")}
          />
        </div>
      {/if}
    </div>

    {#if !input}
      <p class="panel__prose">{t("studio.audio.noMicReported")}</p>
    {:else}
      {#if input.Error}
        <div class="advisory advisory--danger" role="alert">
          <Icon name="alert" size="sm" />
          <span>{hostError(null, input.Error)}</span>
        </div>
      {/if}

      <div class="device-list" role="radiogroup" aria-label={t("studio.audio.micDevicesAria")}>
        {#each input.Devices as dev (dev.Id)}
          <div class="device-row quiet-tools">
            <button
              type="button"
              class={["device-select", { "is-current": dev.IsDefault }]}
              role="radio"
              aria-checked={dev.IsDefault}
              disabled={busy}
              onclick={() => {
                if (!dev.IsDefault) void selectInput(dev.Id);
              }}
            >
              <span class="device-radio" aria-hidden="true"></span>
              {@render deviceName(dev.Name)}
              {#if dev.IsDefault}
                <span class="tag tag--sage">{t("studio.audio.current")}</span>
              {/if}
            </button>

            <PinButton
              iconOnly
              kind="input-picker"
              target={null}
              items={[dev.Id]}
              displayTitle={dev.Name}
            />
          </div>
        {/each}
      </div>

      {#if defaultMic && !input.Error}
        <div class="fader-block">
          <div class="fader-block__label quiet-tools">
            <span>{t("studio.audio.inputVolume")}</span>
            <span class="fader-block__device">{defaultMic.Name}</span>
            <PinButton
              iconOnly
              kind="input-volume"
              target={null}
              displayTitle={t("kinds.input-volume.label")}
              label={t("addFlow.pinMicVolume")}
            />
          </div>
          <Fader
            label={t("studio.audio.inputVolume")}
            value={Math.round(input.Volume * 100)}
            color="sage"
            muted={input.Muted}
            command="audio.input.volume.set"
            resourceId={null}
          />
        </div>

        <div class="action-bar">
          <button
            type="button"
            class={["btn", { "btn--muted-active": input.Muted }]}
            disabled={busy}
            onclick={() => void toggleInputMute()}
          >
            <Icon name={input.Muted ? "input-volume" : "mic-off"} size="sm" />
            <span>{input.Muted ? t("studio.audio.unmuteMic") : t("studio.audio.muteMic")}</span>
          </button>
        </div>
      {/if}
    {/if}
  </article>

  <!-- Per-app volumes panel (spec §8.2) -->
  <article class="panel panel--full">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon panel__icon--accent">
          <Icon name="mixer" />
        </span>
        <h3 class="panel__title">{t("devices.audio.appVolumesTitle")}</h3>
      </div>

      <div class="panel__tools">
        <PinButton
          iconOnly
          kind="mixer"
          target={null}
          displayTitle={t("kinds.mixer.label")}
          label={t("devices.audio.pinMixer")}
        />
      </div>
    </div>

    {#if apps.length === 0}
      <p class="panel__prose">{t("devices.audio.appVolumesEmpty")}</p>
    {:else}
      <div class="app-mixer-list">
        {#each apps as app (app.Id)}
          <div class="app-mixer-item quiet-tools">
            <div class="app-mixer-item__row">
              <MixerRow {app} showValue={true} disabled={false} />
            </div>
            <PinButton iconOnly kind="app-volume" target={app.Id} displayTitle={app.Name} />
          </div>
        {/each}
      </div>
    {/if}
  </article>

  <!-- Link to Communication device sync in Settings -->
  <div class="comms-link-bar panel--full">
    <div class="comms-link-bar__info">
      <span class="panel__icon panel__icon--sage">
        <Icon name="sync" size="sm" />
      </span>
      <div class="comms-link-bar__text">
        <div class="comms-link-bar__head">
          <span class="comms-link-bar__title">{t("studio.audio.commsTitle")}</span>
          {#if comms}
            <span class={["tag", { "tag--sage": comms.Output || comms.Input }]}>
              {comms.Output || comms.Input
                ? t("studio.audio.syncEnabled")
                : t("studio.audio.syncDisabled")}
            </span>
          {/if}
        </div>
        <span class="comms-link-bar__desc">{t("devices.audio.commsLinkDesc")}</span>
      </div>
    </div>

    <button
      type="button"
      class="btn"
      onclick={() => appStore.navigate("settings", "comms")}
    >
      <span>{t("devices.audio.openCommsSettings")}</span>
      <Icon name="chevron-right" size="xs" />
    </button>
  </div>
</div>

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

  .panel--full {
    grid-column: 1 / -1;
  }

  .panel__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
  }

  .panel__title-group {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .panel__tools {
    display: flex;
    align-items: center;
    gap: 2px;
    margin: -8px -8px -8px 0;
  }


  .panel__icon {
    display: inline-flex;
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .panel__icon--accent {
    color: var(--accent);
  }

  .panel__icon--sage {
    color: var(--sage);
  }

  .panel__title {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  .panel__prose {
    margin: 0;
    max-width: 68ch;
    font-size: var(--type-body);
    color: var(--text-secondary);
    line-height: 1.5;
  }

  .device-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .device-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .device-select {
    flex: 1;
    min-width: 0;
    min-height: 42px;
    padding: 0 12px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-nested);
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    transition: border-color var(--dur-snap) var(--ease-snap),
                background-color var(--dur-snap) var(--ease-snap);
  }

  .device-select:hover:not(:disabled) {
    border-color: var(--border-strong);
    background: var(--bg-hover);
  }

  .device-select.is-current {
    background: var(--accent-tint);
    border-color: var(--accent);
  }

  .device-radio {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    border: 1.5px solid var(--border-strong);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .device-select.is-current .device-radio {
    border-color: var(--accent);
  }

  .device-select.is-current .device-radio::after {
    content: "";
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent);
  }

  .device-name {
    flex: 1;
    min-width: 0;
    font-size: var(--type-body);
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .device-name__driver {
    margin-left: 8px;
    font-size: var(--type-caption);
    font-weight: 400;
    color: var(--text-muted);
  }

  .fader-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-top: var(--sp-1);
  }

  .fader-block__label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-secondary);
  }

  .fader-block__device {
    margin-left: auto;
    min-width: 0;
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .action-bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--sp-2);
    padding-top: var(--sp-1);
  }

  .app-mixer-list {
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-nested);
    --ctrl-accent: var(--tile-blue);
    --ctrl-solid: var(--tile-blue-solid);
  }

  .app-mixer-item {
    display: flex;
    align-items: center;
    gap: 4px;
    padding-right: 6px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .app-mixer-item:last-child {
    border-bottom: none;
  }

  .app-mixer-item__row {
    flex: 1 1 0%;
    min-width: 0;
  }

  .comms-link-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    padding: 12px 16px;
    border-radius: var(--radius-panel);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
  }

  .comms-link-bar__info {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    flex: 1 1 240px;
  }

  .comms-link-bar__text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .comms-link-bar__head {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .comms-link-bar__title {
    font-size: var(--type-body);
    font-weight: 600;
    color: var(--text-primary);
  }

  .comms-link-bar__desc {
    font-size: var(--type-caption);
    color: var(--text-muted);
    line-height: 1.4;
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
