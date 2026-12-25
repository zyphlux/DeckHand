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

  const device = $derived(devices.Audio.Devices.find((d) => d.Id === widget.Target) ?? null);
  const canSwitch = $derived(Boolean(device && !device.IsDefault));

  async function handleSwitch(): Promise<void> {
    if (!device || device.IsDefault || busy) return;
    busy = true;
    try {
      await appStore.sendCommand("audio.output.set", device.Id);
      appStore.showToast(`已切换到 ${device.Name}`);
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "切换输出失败", true);
    } finally {
      busy = false;
    }
  }
</script>

<TileFrame
  {widget}
  {editing}
  {selected}
  interactive={canSwitch}
  activeState={Boolean(device?.IsDefault)}
  {busy}
  onAction={handleSwitch}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  {#snippet headerMeta()}
    {#if device?.IsDefault}
      <span class="tag tag--accent">当前</span>
    {/if}
  {/snippet}

  {#if device}
    <div class="primary-text">{device.Name}</div>
    <div class="sub-text">{device.IsDefault ? "当前默认输出" : "点按切换到此输出"}</div>
  {:else}
    <p class="notice-inline">输出设备未选择或已离线</p>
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
