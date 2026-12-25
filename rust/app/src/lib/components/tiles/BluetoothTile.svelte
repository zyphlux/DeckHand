<script lang="ts">
  import type { DeckWidget, DeviceState } from "$lib/api/types";
  import { appStore } from "$lib/state/app.svelte";
  import TileFrame from "./TileFrame.svelte";

  interface Props {
    widget: DeckWidget;
    devices: DeviceState;
    editing: boolean;
    selected: boolean;
    onSelect?: (id: string, viaKeyboard: boolean) => void;
    onStartMove?: (widget: DeckWidget, e: PointerEvent) => void;
    onStartResize?: (widget: DeckWidget, e: PointerEvent) => void;
  }

  let { widget, devices, editing, selected, onSelect, onStartMove, onStartResize }: Props = $props();

  let busy = $state(false);

  const phone = $derived(devices.Bluetooth.find((b) => b.Id === widget.Target) ?? null);
  const connected = $derived(Boolean(phone && devices.ConnectedBluetoothId === phone.Id));

  async function handleToggle(): Promise<void> {
    if (!phone || busy) return;
    busy = true;
    try {
      if (connected) {
        await appStore.sendCommand("bluetooth.disconnect");
        appStore.showToast(`已断开 ${phone.Name}`);
      } else {
        await appStore.sendCommand("bluetooth.connect", phone.Id);
        appStore.showToast(`已连接 ${phone.Name}`);
      }
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "蓝牙音频切换失败", true);
    } finally {
      busy = false;
    }
  }
</script>

<TileFrame
  {widget}
  {editing}
  {selected}
  interactive={Boolean(phone)}
  activeState={connected}
  {busy}
  onAction={handleToggle}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  {#snippet headerMeta()}
    {#if phone}
      <span class={["tag", { "tag--sage": connected }]}>
        {connected ? "已连接" : "未连接"}
      </span>
    {/if}
  {/snippet}

  {#if phone}
    <div class="primary-text">{phone.Name}</div>
    <div class="sub-text">{connected ? "点按断开蓝牙音频" : "点按连接音频通道"}</div>
  {:else}
    <p class="notice-inline">手机未选择或已离线</p>
  {/if}
</TileFrame>

<style>
  .primary-text {
    font-size: var(--type-heading);
    font-weight: 600;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .sub-text {
    font-size: var(--type-caption);
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
