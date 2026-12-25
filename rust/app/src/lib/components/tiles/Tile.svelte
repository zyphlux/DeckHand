<script lang="ts">
  import type { DeckWidget, DeviceState, MetricsSnapshot } from "$lib/api/types";
  import OutputVolumeTile from "./OutputVolumeTile.svelte";
  import InputVolumeTile from "./InputVolumeTile.svelte";
  import AudioDeviceTile from "./AudioDeviceTile.svelte";
  import AudioCycleTile from "./AudioCycleTile.svelte";
  import DisplayBrightnessTile from "./DisplayBrightnessTile.svelte";
  import DisplaySdrTile from "./DisplaySdrTile.svelte";
  import ActionTile from "./ActionTile.svelte";
  import SceneTile from "./SceneTile.svelte";
  import BluetoothTile from "./BluetoothTile.svelte";
  import ClockTile from "./ClockTile.svelte";
  import PerformanceTile from "./PerformanceTile.svelte";
  import NoteTile from "./NoteTile.svelte";

  interface Props {
    widget: DeckWidget;
    devices: DeviceState;
    metrics: MetricsSnapshot | null;
    metricsError: string | null;
    now: Date;
    editing: boolean;
    selected: boolean;
    onSelect?: (id: string, viaKeyboard: boolean) => void;
    onStartMove?: (widget: DeckWidget, e: PointerEvent) => void;
    onStartResize?: (widget: DeckWidget, e: PointerEvent) => void;
  }

  let {
    widget,
    devices,
    metrics,
    metricsError,
    now,
    editing,
    selected,
    onSelect,
    onStartMove,
    onStartResize,
  }: Props = $props();
</script>

{#if widget.Kind === "output-volume"}
  <OutputVolumeTile {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if widget.Kind === "input-volume"}
  <InputVolumeTile {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if widget.Kind === "audio-device"}
  <AudioDeviceTile {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if widget.Kind === "audio-cycle"}
  <AudioCycleTile {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if widget.Kind === "display-brightness"}
  <DisplayBrightnessTile {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if widget.Kind === "display-sdr"}
  <DisplaySdrTile {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if widget.Kind === "action"}
  <ActionTile {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if widget.Kind === "scene"}
  <SceneTile {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if widget.Kind === "bluetooth"}
  <BluetoothTile {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if widget.Kind === "clock"}
  <ClockTile {widget} {now} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if widget.Kind === "performance"}
  <PerformanceTile {widget} {metrics} {metricsError} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else}
  <NoteTile {widget} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{/if}
