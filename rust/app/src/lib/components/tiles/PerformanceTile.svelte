<script lang="ts">
  import type { DeckWidget, MetricsSnapshot } from "$lib/api/types";
  import TileFrame from "./TileFrame.svelte";

  interface Props {
    widget: DeckWidget;
    metrics: MetricsSnapshot | null;
    metricsError: string | null;
    editing: boolean;
    selected: boolean;
    onSelect?: (id: string, viaKeyboard: boolean) => void;
    onStartMove?: (widget: DeckWidget, e: PointerEvent) => void;
    onStartResize?: (widget: DeckWidget, e: PointerEvent) => void;
  }

  let {
    widget,
    metrics,
    metricsError,
    editing,
    selected,
    onSelect,
    onStartMove,
    onStartResize,
  }: Props = $props();

  const cpuPct = $derived(
    metrics?.CpuPercent !== null && metrics?.CpuPercent !== undefined
      ? Math.max(0, Math.min(100, Math.round(metrics.CpuPercent)))
      : null
  );
  const memPct = $derived(
    metrics && metrics.MemoryTotal > 0
      ? Math.max(0, Math.min(100, Math.round((metrics.MemoryUsed / metrics.MemoryTotal) * 100)))
      : 0
  );
  const memGb = $derived(
    metrics ? (metrics.MemoryUsed / 1073741824).toFixed(1) : null
  );
</script>

<TileFrame
  {widget}
  {editing}
  {selected}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  {#if metricsError && !metrics}
    <p class="notice-inline notice-inline--danger">{metricsError}</p>
  {:else}
    <div class="meter-list">
      <div class="meter-row">
        <span class="meter-label">CPU</span>
        <div class="meter-track" aria-hidden="true">
          <div class="meter-fill" style="width: {cpuPct ?? 0}%"></div>
        </div>
        <span class="meter-val">{cpuPct !== null ? `${cpuPct}%` : "…"}</span>
      </div>

      <div class="meter-row">
        <span class="meter-label">内存</span>
        <div class="meter-track" aria-hidden="true">
          <div class="meter-fill meter-fill--mem" style="width: {memPct}%"></div>
        </div>
        <span class="meter-val">{memGb !== null ? `${memGb}G` : "…"}</span>
      </div>
    </div>
    {#if metricsError}
      <p class="notice-inline notice-inline--danger">{metricsError}</p>
    {/if}
  {/if}
</TileFrame>

<style>
  .meter-list {
    display: flex;
    flex-direction: column;
    gap: 9px;
  }

  .meter-row {
    display: grid;
    grid-template-columns: 32px minmax(0, 1fr) 46px;
    align-items: center;
    gap: 8px;
  }

  .meter-label {
    font-size: var(--type-micro);
    font-weight: 600;
    color: var(--text-secondary);
  }

  .meter-track {
    height: 7px;
    border-radius: 3px;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    overflow: hidden;
  }

  .meter-fill {
    height: 100%;
    border-radius: 2px;
    background: var(--accent);
    transition: width var(--dur-panel) var(--ease-panel);
  }

  .meter-fill--mem {
    background: var(--sage);
  }

  .meter-val {
    text-align: right;
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-size: 13px;
    color: var(--text-primary);
  }

  @media (max-width: 540px) {
    .meter-row {
      grid-template-columns: 28px minmax(0, 1fr) 42px;
      gap: 6px;
    }
  }
</style>
