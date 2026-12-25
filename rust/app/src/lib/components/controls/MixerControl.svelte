<script lang="ts">
  import type { DeckProfile, DeckWidget, DeviceState } from "$lib/api/types";
  import type { StackedPlacement } from "$lib/deck/rules";
  import { isSystemWidgetTitle, t } from "$lib/i18n/index.svelte";
  import ControlFrame from "./ControlFrame.svelte";
  import MixerRow from "./MixerRow.svelte";

  interface Props {
    widget: DeckWidget;
    profile?: DeckProfile | null;
    stackedPlacement?: StackedPlacement | null;
    devices: DeviceState;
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
    editing,
    selected,
    onSelect,
    onOpenInspector,
    onContextMenu,
    onStartMove,
    onStartResize,
  }: Props = $props();

  const apps = $derived(devices.Apps ?? []);
  const showValue = $derived(widget.ShowValue !== false);
  const customTitle = $derived(
    isSystemWidgetTitle(widget.Title) ? "" : widget.Title.trim()
  );
  const customHeading = $derived(widget.ShowLabel !== false ? customTitle : "");
</script>

<ControlFrame
  {widget}
  {profile}
  {stackedPlacement}
  {editing}
  {selected}
  ariaLabel={customTitle || t("kinds.mixer.label")}
  {onSelect}
  {onOpenInspector}
  {onContextMenu}
  {onStartMove}
  {onStartResize}
>
  <div class="mixer-box">
    {#if customHeading}
      <div class="mixer-head">{customHeading}</div>
    {/if}

    {#if apps.length === 0}
      <div class="mixer-empty">{t("controls.mixer.empty")}</div>
    {:else}
      <div class="mixer-list">
        {#each apps as app (app.Id)}
          <MixerRow {app} {showValue} disabled={editing} />
        {/each}
      </div>
    {/if}
  </div>
</ControlFrame>

<style>
  .mixer-box {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  .mixer-head {
    padding: 6px 10px 4px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-secondary);
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .mixer-list {
    flex: 1 1 0%;
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: thin;
  }

  .mixer-empty {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 12px;
    font-size: var(--type-caption);
    color: var(--text-muted);
    text-align: center;
  }
</style>
