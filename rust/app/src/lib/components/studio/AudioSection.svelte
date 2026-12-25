<script lang="ts">
  import type { DeviceState } from "$lib/api/types";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import Fader from "$lib/components/Fader.svelte";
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

  async function toggleComms(which: "output" | "input"): Promise<void> {
    if (!comms) return;
    const current = which === "output" ? comms.Output : comms.Input;
    await runAction(async () => {
      await appStore.sendCommand("audio.commsync.set", which, current ? 0 : 1);
    });
  }
</script>

<div class="studio-grid">
  <!-- Output audio panel -->
  <article class="panel">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon panel__icon--accent">
          <Icon name="output-volume" />
        </span>
        <h2 class="panel__title">{t("studio.audio.outputTitle")}</h2>
      </div>
      {#if audio.Muted}
        <span class="tag tag--danger">{t("studio.audio.muted")}</span>
      {:else}
        <span class="tag tag--accent">{t("studio.audio.defaultChannel")}</span>
      {/if}
    </div>

    {#if audio.Error}
      <div class="advisory advisory--danger" role="alert">
        <Icon name="alert" size="sm" />
        <span>{hostError(null, audio.Error)}</span>
      </div>
    {/if}

    <div class="device-list" role="radiogroup" aria-label={t("studio.audio.outputDevicesAria")}>
      {#each audio.Devices as dev (dev.Id)}
        <div class="device-row">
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
            <span class="device-name">{dev.Name}</span>
            {#if dev.IsDefault}
              <span class="tag tag--accent">{t("studio.audio.current")}</span>
            {/if}
          </button>

          {#if !dev.IsDefault}
            <button
              type="button"
              class="btn btn--ghost btn--icon"
              title={t("common.pinToDeck")}
              aria-label={t("common.pinNamedToDeck", { name: dev.Name })}
              onclick={() => void appStore.pinToDeck("audio-device", dev.Id, dev.Name)}
            >
              <Icon name="pin" size="sm" />
            </button>
          {/if}
        </div>
      {/each}
    </div>

    {#if defaultOut && !audio.Error}
      <div class="fader-block">
        <div class="fader-block__label">
          <span>{t("studio.audio.masterVolume")}</span>
          <span class="fader-block__device">{defaultOut.Name}</span>
        </div>
        <Fader
          label={t("studio.audio.masterVolume")}
          value={Math.round(audio.Volume * 100)}
          color="accent"
          muted={audio.Muted}
          onWrite={(v) => appStore.writeNumeric("audio.volume.set", null, v)}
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

        <button
          type="button"
          class="btn btn--ghost"
          onclick={() => void appStore.pinToDeck("output-volume", null, t("kinds.output-volume.label"))}
        >
          <Icon name="pin" size="sm" />
          <span>{t("studio.audio.pinMasterVolume")}</span>
        </button>

        {#if audio.Devices.length >= 2}
          <button
            type="button"
            class="btn btn--ghost"
            onclick={() => void appStore.pinToDeck("audio-cycle", null, t("kinds.audio-cycle.label"))}
          >
            <Icon name="audio-cycle" size="sm" />
            <span>{t("studio.audio.pinCycleOutput")}</span>
          </button>
        {/if}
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
        <h2 class="panel__title">{t("studio.audio.micTitle")}</h2>
      </div>
      {#if !input || !defaultMic}
        <span class="tag">{t("studio.audio.noDevice")}</span>
      {:else if input.Muted}
        <span class="tag tag--danger">{t("studio.audio.muted")}</span>
      {:else}
        <span class="tag tag--sage">{t("studio.audio.active")}</span>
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
          <div class="device-row">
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
              <span class="device-name">{dev.Name}</span>
              {#if dev.IsDefault}
                <span class="tag tag--sage">{t("studio.audio.current")}</span>
              {/if}
            </button>
          </div>
        {/each}
      </div>

      {#if defaultMic && !input.Error}
        <div class="fader-block">
          <div class="fader-block__label">
            <span>{t("studio.audio.inputVolume")}</span>
            <span class="fader-block__device">{defaultMic.Name}</span>
          </div>
          <Fader
            label={t("studio.audio.inputVolume")}
            value={Math.round(input.Volume * 100)}
            color="sage"
            muted={input.Muted}
            onWrite={(v) => appStore.writeNumeric("audio.input.volume.set", null, v)}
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

          <button
            type="button"
            class="btn btn--ghost"
            onclick={() => void appStore.pinToDeck("input-volume", null, t("kinds.input-volume.label"))}
          >
            <Icon name="pin" size="sm" />
            <span>{t("common.pinToDeck")}</span>
          </button>
        </div>
      {/if}
    {/if}
  </article>

  <!-- Communication device sync panel -->
  <article class="panel panel--full">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon panel__icon--sage">
          <Icon name="sync" />
        </span>
        <h2 class="panel__title">{t("studio.audio.commsTitle")}</h2>
      </div>
      {#if comms}
        <span class={["tag", { "tag--sage": comms.Output || comms.Input }]}>
          {comms.Output || comms.Input
            ? t("studio.audio.syncEnabled")
            : t("studio.audio.syncDisabled")}
        </span>
      {/if}
    </div>

    <p class="panel__prose">
      {t("studio.audio.commsDesc")}
    </p>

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
              {t("studio.audio.commsCurrent", { name: comms.OutputDevice ?? t("common.unknown") })}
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
              {t("studio.audio.commsCurrent", { name: comms.InputDevice ?? t("common.unknown") })}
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
          <span class="advisory__icon">
            <Icon name="alert" size="sm" />
          </span>
          <span>
            {t("studio.audio.commsExternalWarning")}
          </span>
        </div>
      {/if}
    {/if}
  </article>
</div>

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

  .panel__title {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }

  .panel__prose {
    margin: 0;
    max-width: 68ch;
    font-size: var(--type-body);
    color: var(--text-secondary);
    line-height: 1.55;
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
    min-height: 44px;
    padding: 0 12px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-inset);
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

  .sync-list {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
  }

  .sync-row {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-3);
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

  .advisory__icon {
    display: inline-flex;
    color: var(--ochre);
    margin-top: 2px;
    flex-shrink: 0;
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
