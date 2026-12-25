<script lang="ts">
  import type { DeckProfile, DeckWidget, DeviceState, MetricsSnapshot } from "$lib/api/types";
  import { getKindMeta, type StackedPlacement } from "$lib/deck/rules";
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
    profile?: DeckProfile | null;
    stackedPlacement?: StackedPlacement | null;
    devices: DeviceState;
    metrics: MetricsSnapshot | null;
    metricsError: string | null;
    now: Date;
    editing: boolean;
    selected: boolean;
    onSelect?: (id: string, viaKeyboard: boolean) => void;
    onOpenInspector?: (id: string) => void;
    onContextMenu?: (widget: DeckWidget, x: number, y: number) => void;
    onStartMove?: (widget: DeckWidget, e: PointerEvent) => void;
    onStartResize?: (widget: DeckWidget, e: PointerEvent) => void;
  }

  let {
    widget,
    profile = null,
    stackedPlacement = null,
    devices,
    metrics,
    metricsError,
    now,
    editing,
    selected,
    onSelect,
    onOpenInspector,
    onContextMenu,
    onStartMove,
    onStartResize,
  }: Props = $props();

  const renderType = $derived(getKindMeta(widget.Kind).renderType);
</script>

{#if renderType === "slider"}
  <SliderControl
    {widget}
    {profile}
    {stackedPlacement}
    {devices}
    {editing}
    {selected}
    {onSelect}
    {onOpenInspector}
    {onContextMenu}
    {onStartMove}
    {onStartResize}
  />
{:else if renderType === "toggle"}
  <ToggleControl
    {widget}
    {profile}
    {stackedPlacement}
    {devices}
    {editing}
    {selected}
    {onSelect}
    {onOpenInspector}
    {onContextMenu}
    {onStartMove}
    {onStartResize}
  />
{:else if renderType === "button"}
  <ButtonControl
    {widget}
    {profile}
    {stackedPlacement}
    {devices}
    {editing}
    {selected}
    {onSelect}
    {onOpenInspector}
    {onContextMenu}
    {onStartMove}
    {onStartResize}
  />
{:else if renderType === "picker"}
  <PickerControl
    {widget}
    {profile}
    {stackedPlacement}
    {devices}
    {editing}
    {selected}
    {onSelect}
    {onOpenInspector}
    {onContextMenu}
    {onStartMove}
    {onStartResize}
  />
{:else if renderType === "media"}
  <MediaControl
    {widget}
    {profile}
    {stackedPlacement}
    {devices}
    {editing}
    {selected}
    {onSelect}
    {onOpenInspector}
    {onContextMenu}
    {onStartMove}
    {onStartResize}
  />
{:else if renderType === "mixer"}
  <MixerControl
    {widget}
    {profile}
    {stackedPlacement}
    {devices}
    {editing}
    {selected}
    {onSelect}
    {onOpenInspector}
    {onContextMenu}
    {onStartMove}
    {onStartResize}
  />
{:else if renderType === "stat"}
  <StatControl
    {widget}
    {profile}
    {stackedPlacement}
    {metrics}
    {metricsError}
    {now}
    {editing}
    {selected}
    {onSelect}
    {onOpenInspector}
    {onContextMenu}
    {onStartMove}
    {onStartResize}
  />
{:else}
  <NoteControl
    {widget}
    {profile}
    {stackedPlacement}
    {editing}
    {selected}
    {onSelect}
    {onOpenInspector}
    {onContextMenu}
    {onStartMove}
    {onStartResize}
  />
{/if}
