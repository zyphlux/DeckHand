<script lang="ts">
  import type { DeviceState } from "$lib/api/types";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    devices: DeviceState;
  }

  let { devices }: Props = $props();

  let busy = $state(false);
  const linked = $derived(devices.ConnectedBluetoothId !== null);
  const statusText = $derived(
    devices.BluetoothStatus
      ? hostError(null, devices.BluetoothStatus)
      : linked
        ? t("studio.phones.audioConnected")
        : t("studio.phones.waitingConnection")
  );
  const phoneItems = $derived(
    devices.Bluetooth.map((phone) => ({
      phone,
      connected: devices.ConnectedBluetoothId === phone.Id,
    }))
  );

  async function togglePhone(id: string, isConnected: boolean, name: string): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      if (isConnected) {
        await appStore.sendCommand("bluetooth.disconnect");
        appStore.showToast(t("studio.phones.disconnectedToast", { name }));
      } else {
        await appStore.sendCommand("bluetooth.connect", id);
        appStore.showToast(t("studio.phones.connectedToast", { name }));
      }
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("studio.phones.btFailed"),
        true
      );
    } finally {
      busy = false;
    }
  }
</script>

<div class="studio-grid">
  <article class="panel panel--full">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon panel__icon--sage">
          <Icon name="bluetooth" />
        </span>
        <h3 class="panel__title">{t("studio.phones.receiverTitle")}</h3>
      </div>
      <span class={["tag", { "tag--sage": linked }]}>
        {statusText}
      </span>
    </div>

    <div class={["signal-path", { "is-linked": linked }]} aria-hidden="true">
      <div class="signal-node">
        <Icon name="phone" size="lg" />
        <span>{t("studio.phones.phone")}</span>
      </div>
      <div class="signal-wire">
        <span class="signal-wire__line"></span>
      </div>
      <div class="signal-node">
        <Icon name="pc" size="lg" />
        <span>{t("studio.phones.thisPc")}</span>
      </div>
    </div>

    <p class="panel__prose">
      {t("studio.phones.receiverDesc")}
    </p>

    {#if devices.BluetoothError}
      <div class="advisory advisory--danger" role="alert">
        <Icon name="alert" size="sm" />
        <span>{hostError(null, devices.BluetoothError)}</span>
      </div>
    {/if}

    {#if devices.Bluetooth.length === 0}
      <p class="notice-inline">{t("studio.phones.noneFound")}</p>
    {/if}
  </article>

  {#each phoneItems as { phone, connected } (phone.Id)}
    <article class="panel">
      <div class="panel__head">
        <div class="panel__title-group">
          <span class={["panel__icon", { "panel__icon--sage": connected }]}>
            <Icon name="phone" />
          </span>
          <h3 class="panel__title">{phone.Name}</h3>
        </div>
        <span class={["tag", { "tag--sage": connected }]}>
          {connected ? t("studio.phones.connected") : t("studio.phones.paired")}
        </span>
      </div>

      <p class="panel__prose">
        {connected ? t("studio.phones.connectedDesc") : t("studio.phones.disconnectedDesc")}
      </p>

      <div class="action-bar">
        <button
          type="button"
          class={["btn", { "btn--primary": !connected }]}
          disabled={busy}
          onclick={() => void togglePhone(phone.Id, connected, phone.Name)}
        >
          <Icon name={connected ? "close" : "bluetooth"} size="sm" />
          <span>
            {connected
              ? t("studio.phones.disconnectAudio")
              : linked
                ? t("studio.phones.switchToPhone")
                : t("studio.phones.connectAudio")}
          </span>
        </button>

        <button
          type="button"
          class="btn btn--ghost"
          onclick={() => void appStore.pinToDeck("bluetooth", phone.Id, phone.Name)}
        >
          <Icon name="pin" size="sm" />
          <span>{t("common.pinToDeck")}</span>
        </button>
      </div>
    </article>
  {/each}

  <article class="panel">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon">
          <Icon name="sync" />
        </span>
        <h3 class="panel__title">{t("studio.phones.lanRemoteTitle")}</h3>
      </div>
      <span class="tag">{t("studio.phones.comingSoon")}</span>
    </div>
    <p class="panel__prose">{t("studio.phones.lanRemoteDesc")}</p>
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
  }

  .panel__icon {
    display: inline-flex;
    color: var(--text-secondary);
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
    color: var(--text-secondary);
    line-height: 1.55;
  }

  .signal-path {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 14px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
  }

  .signal-node {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-secondary);
  }

  .signal-path.is-linked .signal-node {
    color: var(--sage);
  }

  .signal-wire {
    flex: 1;
    display: flex;
    align-items: center;
  }

  .signal-wire__line {
    display: block;
    width: 100%;
    height: 2px;
    border-top: 2px dashed var(--border-strong);
  }

  .signal-path.is-linked .signal-wire__line {
    border-top: 2px solid var(--sage);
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
