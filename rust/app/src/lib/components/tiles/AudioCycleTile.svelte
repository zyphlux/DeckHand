<script lang="ts">
  import type { DeckWidget, DeviceState } from "$lib/api/types";
  import { cycleSet, nextInCycle } from "$lib/deck/rules";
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

  const ring = $derived(cycleSet(devices.Audio, widget.Target));
  const current = $derived(ring.find((d) => d.IsDefault));
  const upcoming = $derived(ring.length >= 2 ? nextInCycle(ring, current) : null);
  const canCycle = $derived(!devices.Audio.Error && ring.length >= 2);

  async function handleCycle(): Promise<void> {
    if (!canCycle || busy) return;
    busy = true;
    try {
      // Re-read latest audio state so rapid taps advance from what is really active.
      const latestAudio = appStore.devices?.Audio ?? devices.Audio;
      const latestRing = cycleSet(latestAudio, widget.Target);
      if (latestRing.length < 2) return;
      const next = nextInCycle(latestRing, latestRing.find((d) => d.IsDefault));
      await appStore.sendCommand("audio.output.set", next.Id);
      appStore.showToast(`已切换到 ${next.Name}`);
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "循环切换失败", true);
    } finally {
      busy = false;
    }
  }
</script>

<TileFrame
  {widget}
  {editing}
  {selected}
  interactive={canCycle}
  {busy}
  tooltip={upcoming ? `下一切换：${upcoming.Name}` : undefined}
  onAction={handleCycle}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  {#if devices.Audio.Error}
    <p class="notice-inline">{devices.Audio.Error}</p>
  {:else if ring.length < 2}
    <p class="notice-inline">
      {ring.length === 0 ? "循环列表里的设备都已离线" : "循环列表至少需要两个在线设备"}
    </p>
  {:else}
    <div class="primary-text">{current?.Name ?? "当前输出不在列表中"}</div>
    <div class="sub-text">下一切换：{upcoming?.Name ?? ""}</div>
    <div class="cycle-pips" aria-hidden="true">
      {#each ring as dev (dev.Id)}
        <span class={["cycle-pip", { "is-current": dev.IsDefault }]}></span>
      {/each}
    </div>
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

  .cycle-pips {
    display: flex;
    align-items: center;
    gap: 5px;
    margin-top: 2px;
  }

  .cycle-pip {
    width: 8px;
    height: 4px;
    border-radius: 2px;
    background: var(--border-strong);
    transition: width var(--dur-snap) var(--ease-snap),
                background-color var(--dur-snap) var(--ease-snap);
  }

  .cycle-pip.is-current {
    width: 22px;
    background: var(--tile-accent);
  }
</style>
