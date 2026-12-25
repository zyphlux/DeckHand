<script lang="ts">
  import type { DeckWidget, DeviceState, MetricsSnapshot } from "$lib/api/types";
  import { getKindMeta } from "$lib/deck/rules";
  import SliderControl from "./SliderControl.svelte";
  import ToggleControl from "./ToggleControl.svelte";
  import ButtonControl from "./ButtonControl.svelte";
  import PickerControl from "./PickerControl.svelte";
  import MediaControl from "./MediaControl.svelte";
  import MixerControl from "./MixerControl.svelte";
  import StatControl from "./StatControl.svelte";
  import NoteControl from "./NoteControl.svelte";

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

  const renderType = $derived(getKindMeta(widget.Kind).renderType);
</script>

{#if renderType === "slider"}
  <SliderControl {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if renderType === "toggle"}
  <ToggleControl {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if renderType === "button"}
  <ButtonControl {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if renderType === "picker"}
  <PickerControl {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if renderType === "media"}
  <MediaControl {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if renderType === "mixer"}
  <MixerControl {widget} {devices} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{:else if renderType === "stat"}
  <StatControl
    {widget}
    {metrics}
    {metricsError}
    {now}
    {editing}
    {selected}
    {onSelect}
    {onStartMove}
    {onStartResize}
  />
{:else}
  <NoteControl {widget} {editing} {selected} {onSelect} {onStartMove} {onStartResize} />
{/if}
