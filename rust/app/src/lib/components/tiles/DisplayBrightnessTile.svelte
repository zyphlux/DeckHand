<script lang="ts">
  import type { DeckWidget, DeviceState } from "$lib/api/types";
  import { displayBrightnessPercent } from "$lib/deck/rules";
  import { appStore } from "$lib/state/app.svelte";
  import Fader from "$lib/components/Fader.svelte";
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

  const display = $derived(
    devices.Displays.find((d) => d.Id === widget.Target) ?? null
  );
  const compact = $derived(widget.Width === 1);
  const percent = $derived(display ? displayBrightnessPercent(display) : 0);

  async function handleBrightnessWrite(next: number): Promise<number> {
    if (!display) throw new Error("显示器已离线");
    return appStore.writeNumeric("display.brightness.set", display.Id, next);
  }
</script>

<TileFrame
  {widget}
  {editing}
  {selected}
  tooltip={compact && display ? `${display.Name} (${display.Color.Mode})` : undefined}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  {#snippet headerMeta()}
    {#if display}
      {#if !compact}
        <span class="meta-text">{display.Name}</span>
      {/if}
      <span class={["tag", { "tag--ochre": display.Color.Mode === "HDR" }]}>
        {display.Color.Mode === "Unknown" ? "—" : display.Color.Mode}
      </span>
    {/if}
  {/snippet}

  {#if !display}
    <p class="notice-inline">显示器未选择或已离线</p>
  {:else if !display.BrightnessSupported}
    <p class="notice-inline">{display.Error ?? "此屏当前不支持硬件亮度控制"}</p>
  {:else}
    <Fader
      label="{display.Name} 硬件亮度"
      value={percent}
      color="ochre"
      {compact}
      disabled={editing}
      onWrite={handleBrightnessWrite}
    />
  {/if}
</TileFrame>

<style>
  .meta-text {
    font-size: var(--type-caption);
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }
</style>
