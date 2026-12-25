<script lang="ts">
  import { appStore } from "$lib/state/app.svelte";
  import { formatTimeLong, t } from "$lib/i18n/index.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  $effect(() => {
    void appStore.sampleMetrics();
    const timer = setInterval(() => {
      void appStore.sampleMetrics();
    }, 2000);
    return () => clearInterval(timer);
  });

  const m = $derived(appStore.metrics);
  const cpuPct = $derived(
    m?.CpuPercent !== null && m?.CpuPercent !== undefined
      ? Math.max(0, Math.min(100, m.CpuPercent))
      : null
  );
  const memUsedGb = $derived(m ? (m.MemoryUsed / 1073741824).toFixed(1) : null);
  const memTotalGb = $derived(m ? (m.MemoryTotal / 1073741824).toFixed(0) : null);
  const memPct = $derived(
    m && m.MemoryTotal > 0 ? Math.max(0, Math.min(100, (m.MemoryUsed / m.MemoryTotal) * 100)) : 0
  );
  const rxKb = $derived(
    m?.ReceiveBytesPerSecond !== null && m?.ReceiveBytesPerSecond !== undefined
      ? (m.ReceiveBytesPerSecond / 1024).toFixed(1)
      : null
  );
  const txKb = $derived(
    m?.SendBytesPerSecond !== null && m?.SendBytesPerSecond !== undefined
      ? (m.SendBytesPerSecond / 1024).toFixed(1)
      : null
  );
  const sampledTime = $derived.by(() => {
    if (!m?.ObservedAt) return t("studio.performance.sampling");
    const d = new Date(m.ObservedAt);
    if (Number.isNaN(d.getTime())) return t("studio.performance.sampling");
    return t("studio.performance.sampledAt", { time: formatTimeLong(d) });
  });
</script>

<article class="panel">
  <div class="panel__head">
    <div class="panel__title-group">
      <span class="panel__icon">
        <Icon name="performance" />
      </span>
      <h3 class="panel__title">{t("studio.performance.title")}</h3>
    </div>
    <span class="tag tabular">{sampledTime}</span>
  </div>

  {#if appStore.metricsError}
    <div class="advisory advisory--danger" role="alert">
      <Icon name="alert" size="sm" />
      <span>{appStore.metricsError}</span>
    </div>
  {/if}

  <div class="metric-grid">
    <div class="metric-box">
      <span class="metric-box__label">{t("studio.performance.cpu")}</span>
      <div class="metric-box__readout">
        <span class="metric-box__val tabular">{cpuPct !== null ? cpuPct.toFixed(1) : "—"}</span>
        <span class="metric-box__unit">%</span>
      </div>
      <div class="meter-track" aria-hidden="true">
        <div class="meter-fill" style="width: {cpuPct ?? 0}%"></div>
      </div>
    </div>

    <div class="metric-box">
      <span class="metric-box__label">{t("studio.performance.memory")}</span>
      <div class="metric-box__readout">
        <span class="metric-box__val tabular">{memUsedGb ?? "—"}</span>
        <span class="metric-box__unit">{memTotalGb ? `/ ${memTotalGb} GB` : "GB"}</span>
      </div>
      <div class="meter-track" aria-hidden="true">
        <div class="meter-fill meter-fill--sage" style="width: {memPct}%"></div>
      </div>
    </div>

    <div class="metric-box">
      <span class="metric-box__label">{t("studio.performance.netDown")}</span>
      <div class="metric-box__readout">
        <span class="metric-box__val tabular">{rxKb ?? "—"}</span>
        <span class="metric-box__unit">KB/s</span>
      </div>
    </div>

    <div class="metric-box">
      <span class="metric-box__label">{t("studio.performance.netUp")}</span>
      <div class="metric-box__readout">
        <span class="metric-box__val tabular">{txKb ?? "—"}</span>
        <span class="metric-box__unit">KB/s</span>
      </div>
    </div>
  </div>

  <div class="panel__foot">
    <p class="panel__prose">{t("studio.performance.footerNote")}</p>
    <button
      type="button"
      class="btn btn--ghost"
      onclick={() => void appStore.pinToDeck("performance", null, t("kinds.performance.label"))}
    >
      <Icon name="pin" size="sm" />
      <span>{t("common.pinToDeck")}</span>
    </button>
  </div>
</article>

<style>
  .panel {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-panel);
    box-shadow: inset 0 1px 0 var(--edge-highlight);
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
  }

  .panel__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
  }

  .panel__title-group {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .panel__icon {
    display: inline-flex;
    color: var(--sage);
  }

  .panel__title {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }

  .metric-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sp-3);
  }

  .metric-box {
    padding: 14px 16px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .metric-box__label {
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-secondary);
  }

  .metric-box__readout {
    display: flex;
    align-items: baseline;
    gap: 5px;
  }

  .metric-box__val {
    font-size: var(--type-hero);
    font-weight: 300;
    line-height: 1;
    color: var(--text-primary);
  }

  .metric-box__unit {
    font-size: var(--type-caption);
    color: var(--text-muted);
  }

  .meter-track {
    height: 7px;
    border-radius: 3px;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    overflow: hidden;
  }

  .meter-fill {
    height: 100%;
    border-radius: 2px;
    background: var(--accent);
    transition: width var(--dur-panel) var(--ease-panel);
  }

  .meter-fill--sage {
    background: var(--sage);
  }

  .panel__foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
    flex-wrap: wrap;
  }

  .panel__prose {
    margin: 0;
    font-size: var(--type-caption);
    color: var(--text-muted);
  }

  @media (max-width: 540px) {
    .panel {
      padding: 14px;
    }

    .metric-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
