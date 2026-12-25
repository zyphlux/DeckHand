<script lang="ts">
  import type { DeckWidget, DeviceState } from "$lib/api/types";
  import { appStore } from "$lib/state/app.svelte";
  import Fader from "$lib/components/Fader.svelte";
  import Icon from "$lib/icons/Icon.svelte";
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

  const input = $derived(devices.Input);
  const defaultMic = $derived(input?.Devices.find((d) => d.IsDefault) ?? null);
  const compact = $derived(widget.Width === 1);

  async function handleVolumeWrite(next: number): Promise<number> {
    return appStore.writeNumeric("audio.input.volume.set", null, next);
  }

  async function toggleMute(e: MouseEvent): Promise<void> {
    e.stopPropagation();
    if (!input) return;
    try {
      await appStore.sendCommand("audio.input.mute.set", null, input.Muted ? 0 : 1);
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "麦克风静音切换失败", true);
    }
  }
</script>

<TileFrame
  {widget}
  {editing}
  {selected}
  mutedTile={Boolean(input?.Muted)}
  tooltip={compact && defaultMic ? defaultMic.Name : undefined}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  {#snippet headerMeta()}
    {#if defaultMic && !compact}
      <span class="meta-text">{defaultMic.Name}</span>
    {/if}
  {/snippet}

  {#if !input || input.Error || !defaultMic}
    <p class="notice-inline">{input?.Error ?? "没有可用麦克风"}</p>
  {:else}
    <div class="fader-row">
      <Fader
        label={widget.Title}
        value={Math.round(input.Volume * 100)}
        color="sage"
        muted={input.Muted}
        {compact}
        disabled={editing}
        onWrite={handleVolumeWrite}
      />
      <button
        type="button"
        class="btn btn--icon"
        class:btn--muted-active={input.Muted}
        title={input.Muted ? "取消麦克风静音" : "麦克风静音"}
        aria-label={input.Muted ? "取消麦克风静音" : "麦克风静音"}
        aria-pressed={input.Muted}
        tabindex={editing ? -1 : 0}
        onclick={toggleMute}
      >
        <Icon name={input.Muted ? "mic-off" : "input-volume"} />
      </button>
    </div>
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

  .fader-row {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-width: 0;
  }

  @media (max-width: 540px) {
    .fader-row {
      gap: 6px;
    }
  }
</style>
