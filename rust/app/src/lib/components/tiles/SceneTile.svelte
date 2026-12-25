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
  let statusText = $state("");
  let statusIsError = $state(false);

  const scene = $derived(devices.Scenes.find((s) => s.Id === widget.Target) ?? null);

  async function handleRun(): Promise<void> {
    if (!scene || busy) return;
    busy = true;
    statusIsError = false;
    statusText = "执行中…";
    try {
      const reply = await appStore.sendCommand("scene.run", scene.Id);
      const count = reply.Value !== null ? Math.round(reply.Value) : scene.Steps.length;
      statusText = `已完成 ${count} 步`;
      appStore.showToast(`场景「${scene.Name}」已执行`);
    } catch (err) {
      const msg = err instanceof Error ? err.message : "场景执行失败";
      statusText = msg;
      statusIsError = true;
      appStore.showToast(msg, true);
    } finally {
      busy = false;
    }
  }
</script>

<TileFrame
  {widget}
  {editing}
  {selected}
  interactive={Boolean(scene)}
  {busy}
  onAction={handleRun}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  {#snippet headerMeta()}
    {#if scene}
      <span class="tag tag--violet">{scene.Steps.length} 步</span>
    {/if}
  {/snippet}

  {#if scene}
    <div class="primary-text">{scene.Name}</div>
    <div class={["sub-text", { "is-error": statusIsError }]}>
      {statusText || "点按应用全部设备设置"}
    </div>
  {:else}
    <p class="notice-inline">场景未选择或已删除</p>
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

  .sub-text.is-error {
    color: var(--danger);
  }
</style>
