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

  const action = $derived(devices.Actions.find((a) => a.Id === widget.Target) ?? null);
  const keycaps = $derived(
    action?.Shortcut
      ? action.Shortcut.split("+")
          .map((s) => s.trim())
          .filter(Boolean)
      : []
  );

  async function handleRun(): Promise<void> {
    if (!action || busy) return;
    busy = true;
    try {
      await appStore.sendCommand("action.run", action.Id);
      appStore.showToast(`已触发「${action.Name}」`);
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "快捷操作执行失败", true);
    } finally {
      busy = false;
    }
  }
</script>

<TileFrame
  {widget}
  {editing}
  {selected}
  interactive={Boolean(action)}
  {busy}
  tooltip={action?.Target}
  onAction={handleRun}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  {#if action}
    <div class="primary-text">{action.Name}</div>
    {#if keycaps.length > 0}
      <div class="keycap-row">
        {#each keycaps as key}
          <span class="keycap">{key}</span>
        {/each}
      </div>
    {:else}
      <div class="sub-text mono">{action.Target}</div>
    {/if}
  {:else}
    <p class="notice-inline">快捷操作未选择或已删除</p>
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

  .mono {
    font-family: var(--font-mono);
    font-size: var(--type-micro);
  }

  .keycap-row {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 2px;
  }
</style>
