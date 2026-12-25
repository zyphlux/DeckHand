<script lang="ts">
  import type { DeckWidget, DeviceState } from "$lib/api/types";
  import { appStore } from "$lib/state/app.svelte";
  import Fader from "$lib/components/Fader.svelte";
  import type { FaderColor } from "$lib/components/Fader.svelte";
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

  const audio = $derived(devices.Audio);
  const defaultOut = $derived(audio.Devices.find((d) => d.IsDefault) ?? null);
  const faderColor = $derived<FaderColor>(
    widget.Accent === "amber"
      ? "ochre"
      : widget.Accent === "mint"
        ? "sage"
        : widget.Accent === "violet"
          ? "violet"
          : "accent"
  );
  const compact = $derived(widget.Width === 1);

  async function handleVolumeWrite(next: number): Promise<number> {
    return appStore.writeNumeric("audio.volume.set", null, next);
  }

  async function toggleMute(e: MouseEvent): Promise<void> {
    e.stopPropagation();
    try {
      await appStore.sendCommand("audio.mute.set", null, audio.Muted ? 0 : 1);
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "静音切换失败", true);
    }
  }
</script>

<TileFrame
  {widget}
  {editing}
  {selected}
  mutedTile={audio.Muted}
  tooltip={compact && defaultOut ? defaultOut.Name : undefined}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  {#snippet headerMeta()}
    {#if defaultOut && !compact}
      <span class="meta-text">{defaultOut.Name}</span>
    {/if}
  {/snippet}

  {#if audio.Error || !defaultOut}
    <p class="notice-inline">{audio.Error ?? "没有可用音频设备"}</p>
  {:else}
    <div class="fader-row">
      <Fader
        label={widget.Title}
        value={Math.round(audio.Volume * 100)}
        color={faderColor}
        muted={audio.Muted}
        {compact}
        disabled={editing}
        onWrite={handleVolumeWrite}
      />
      <button
        type="button"
        class="btn btn--icon"
        class:btn--muted-active={audio.Muted}
        title={audio.Muted ? "取消静音" : "静音"}
        aria-label={audio.Muted ? "取消静音" : "静音"}
        aria-pressed={audio.Muted}
        tabindex={editing ? -1 : 0}
        onclick={toggleMute}
      >
        <Icon name={audio.Muted ? "mute" : "output-volume"} />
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
