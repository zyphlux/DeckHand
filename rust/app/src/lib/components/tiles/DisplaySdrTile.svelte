<script lang="ts">
  import type { DeckWidget, DeviceState } from "$lib/api/types";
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
  const canAdjust = $derived(
    Boolean(
      display &&
        display.Color.Mode === "HDR" &&
        display.Color.SdrPercent !== null &&
        display.Color.DevicePath
    )
  );
  const percent = $derived(Math.round(display?.Color.SdrPercent ?? 0));

  async function handleSdrWrite(next: number): Promise<number> {
    if (!display || !display.Color.DevicePath) {
      throw new Error("此屏未提供 SDR 内容亮度控制");
    }
    return appStore.writeNumeric("display.sdrWhiteLevel.set", display.Color.DevicePath, next);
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
  {:else if !canAdjust}
    <p class="notice-inline">此屏当前未开启 HDR</p>
  {:else}
    <Fader
      label="{display.Name} SDR 内容亮度"
      value={percent}
      color="ochre"
      {compact}
      disabled={editing}
      onWrite={handleSdrWrite}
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
