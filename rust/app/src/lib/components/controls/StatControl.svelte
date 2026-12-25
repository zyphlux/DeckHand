<script lang="ts">
  import type { DeckProfile, DeckWidget, MetricsSnapshot } from "$lib/api/types";
  import { accentOf, type StackedPlacement } from "$lib/deck/rules";
  import { formatDateShort, formatTimeShort, isSystemWidgetTitle, t } from "$lib/i18n/index.svelte";
  import ControlFrame from "./ControlFrame.svelte";

  interface Props {
    widget: DeckWidget;
    profile?: DeckProfile | null;
    stackedPlacement?: StackedPlacement | null;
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

  const resolvedAccent = $derived(accentOf(widget, profile));
  const isNeutral = $derived(resolvedAccent === "neutral");

  const showLabel = $derived(widget.ShowLabel !== false);
  const showValue = $derived(widget.ShowValue !== false);

  const timeText = $derived(formatTimeShort(now));
  const dateText = $derived(formatDateShort(now));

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

<ControlFrame
  {widget}
  {profile}
  {stackedPlacement}
  {editing}
  {selected}
  ariaLabel={
    (!isSystemWidgetTitle(widget.Title) && widget.Title.trim()) ||
    (widget.Kind === "clock" ? t("kinds.clock.label") : t("kinds.performance.label"))
  }
  {onSelect}
  {onOpenInspector}
  {onContextMenu}
  {onStartMove}
  {onStartResize}
>
  {#if widget.Kind === "clock"}
    <div class="stat-clock">
      <span class="stat-clock__time">{timeText}</span>
      {#if showLabel}
        <span class="stat-clock__date">{dateText}</span>
      {/if}
    </div>
  {:else}
    <div class={["stat-perf", { "is-neutral": isNeutral }]}>
      {#if metricsError && !metrics}
        <span class="stat-err">{metricsError}</span>
      {:else}
        <div class="bar-row">
          {#if showLabel}
            <span class="bar-label">{t("controls.stat.cpu")}</span>
          {/if}
          <div class="bar-track" aria-hidden="true">
            <div class="bar-fill bar-fill--cpu" style="width: {cpuPct ?? 0}%"></div>
          </div>
          {#if showValue}
            <span class="bar-val">{cpuPct !== null ? `${cpuPct}%` : "—"}</span>
          {/if}
        </div>

        <div class="bar-row">
          {#if showLabel}
            <span class="bar-label">{t("controls.stat.ram")}</span>
          {/if}
          <div class="bar-track" aria-hidden="true">
            <div class="bar-fill bar-fill--mem" style="width: {memPct}%"></div>
          </div>
          {#if showValue}
            <span class="bar-val">{memGb !== null ? `${memGb}G` : "—"}</span>
          {/if}
        </div>
      {/if}
    </div>
  {/if}
</ControlFrame>

<style>
  .stat-clock {
    width: 100%;
    height: 100%;
    padding: 6px 8px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    min-width: 0;
  }

  .stat-clock__time {
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-size: 20px;
    font-weight: 500;
    line-height: 1;
    color: var(--text-primary);
  }

  .stat-clock__date {
    font-size: 11px;
    color: var(--text-muted);
    line-height: 1.15;
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .stat-perf {
    width: 100%;
    height: 100%;
    padding: 8px 10px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 8px;
    min-width: 0;
  }

  .bar-row {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
  }

  .bar-label {
    width: 30px;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    flex-shrink: 0;
  }

  .bar-track {
    flex: 1 1 0%;
    min-width: 20px;
    height: 6px;
    border-radius: 999px;
    background: var(--bg-inset);
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    border-radius: 999px;
    transition: width var(--dur-state) var(--ease-snap);
  }

  .bar-fill--cpu {
    background: var(--ctrl-solid);
  }

  .bar-fill--mem {
    background: color-mix(in srgb, var(--ctrl-solid) 62%, var(--text-secondary));
  }

  .stat-perf.is-neutral .bar-fill--cpu {
    background: var(--text-secondary);
  }

  .stat-perf.is-neutral .bar-fill--mem {
    background: var(--text-muted);
  }

  .bar-val {
    min-width: 34px;
    text-align: right;
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-size: 12px;
    color: var(--text-primary);
    flex-shrink: 0;
  }

  .stat-err {
    font-size: var(--type-micro);
    color: var(--danger);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  @container (max-width: 120px) {
    .stat-perf {
      padding: 8px 7px;
    }

    .bar-label {
      display: none;
    }

    .bar-val {
      min-width: 28px;
      font-size: 11px;
    }
  }
</style>
