<script lang="ts">
  import { displayBrightnessPercent } from "$lib/deck/rules";
  import { appStore } from "$lib/state/app.svelte";
  import BrandMark from "$lib/icons/BrandMark.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import Fader from "$lib/components/Fader.svelte";

  let now = $state(new Date());

  $effect(() => {
    const timer = setInterval(() => {
      now = new Date();
    }, 10000);
    return () => clearInterval(timer);
  });

  const timeText = $derived.by(() => {
    const hh = String(now.getHours()).padStart(2, "0");
    const mm = String(now.getMinutes()).padStart(2, "0");
    return `${hh}:${mm}`;
  });

  const devices = $derived(appStore.devices);
  const defaultOut = $derived(devices?.Audio.Devices.find((d) => d.IsDefault) ?? null);
  const brightnessDisplays = $derived(
    devices?.Displays.filter((d) => d.BrightnessSupported) ?? []
  );

  async function toggleMute(): Promise<void> {
    if (!devices) return;
    try {
      await appStore.sendCommand("audio.mute.set", null, devices.Audio.Muted ? 0 : 1);
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "静音切换失败", true);
    }
  }
</script>

<svelte:head>
  <title>DeckHand · 快速控制</title>
</svelte:head>

<section class="flyout-stage" aria-label="托盘快速控制">
  <div class="flyout-panel" role="region" aria-label="快速控制">
    <header class="flyout-head">
      <div class="flyout-head__left">
        <BrandMark size={22} />
        <div>
          <div class="flyout-title">快速控制</div>
          <div class="flyout-time tabular">{timeText}</div>
        </div>
      </div>

      <div class="flyout-head__actions">
        <a
          href="/"
          class="btn btn--ghost btn--icon"
          title="打开控制面"
          aria-label="打开控制面"
        >
          <Icon name="scene" size="sm" />
        </a>
        <a
          href="/studio"
          class="btn btn--ghost btn--icon"
          title="打开工作室"
          aria-label="打开工作室"
        >
          <Icon name="studio" size="sm" />
        </a>
        <button
          type="button"
          class="btn btn--ghost btn--icon"
          title={appStore.theme === "dark" ? "切换到浅色主题" : "切换到深色主题"}
          aria-label="切换深浅主题"
          onclick={() => appStore.toggleTheme()}
        >
          <Icon name={appStore.theme === "dark" ? "sun" : "moon"} size="sm" />
        </button>
      </div>
    </header>

    {#if appStore.hostError}
      <div class="advisory advisory--danger" role="alert">
        <Icon name="alert" size="sm" />
        <span>{appStore.hostError}</span>
      </div>
    {:else if !devices}
      <p class="flyout-note">正在连接本地主机…</p>
    {:else}
      <div class="flyout-section">
        <div class="flyout-section__label">音频输出</div>
        {#if devices.Audio.Error || !defaultOut}
          <p class="notice-inline">{devices.Audio.Error ?? "没有默认输出设备"}</p>
        {:else}
          <div class="flyout-control">
            <div class="flyout-control__meta">
              <span class="flyout-control__name">{defaultOut.Name}</span>
              {#if devices.Audio.Muted}
                <span class="tag tag--danger">已静音</span>
              {/if}
            </div>
            <div class="flyout-fader-row">
              <Fader
                label="主音量"
                value={Math.round(devices.Audio.Volume * 100)}
                color="accent"
                muted={devices.Audio.Muted}
                onWrite={(v) => appStore.writeNumeric("audio.volume.set", null, v)}
              />
              <button
                type="button"
                class="btn btn--icon"
                class:btn--muted-active={devices.Audio.Muted}
                title={devices.Audio.Muted ? "取消静音" : "静音"}
                aria-label={devices.Audio.Muted ? "取消静音" : "静音"}
                aria-pressed={devices.Audio.Muted}
                onclick={() => void toggleMute()}
              >
                <Icon name={devices.Audio.Muted ? "mute" : "output-volume"} />
              </button>
            </div>
          </div>
        {/if}
      </div>

      <div class="flyout-section">
        <div class="flyout-section__label">显示器亮度</div>
        {#if brightnessDisplays.length === 0}
          <p class="notice-inline">没有可调节硬件亮度的屏幕。</p>
        {:else}
          {#each brightnessDisplays as disp (disp.Id)}
            <div class="flyout-control">
              <div class="flyout-control__meta">
                <span class="flyout-control__name">{disp.Name}</span>
                <span class="tag" class:tag--ochre={disp.Color.Mode === "HDR"}>
                  {disp.Color.Mode === "Unknown" ? "—" : disp.Color.Mode}
                </span>
              </div>
              <Fader
                label="{disp.Name} 硬件亮度"
                value={displayBrightnessPercent(disp)}
                color="ochre"
                onWrite={(v) => appStore.writeNumeric("display.brightness.set", disp.Id, v)}
              />
            </div>
          {/each}
        {/if}
      </div>
    {/if}
  </div>
</section>

<style>
  .flyout-stage {
    flex: 1;
    min-height: 0;
    width: 100%;
    display: flex;
    align-items: flex-end;
    justify-content: flex-end;
    padding: var(--sp-6);
    background: var(--bg-canvas);
    overflow-y: auto;
  }

  .flyout-panel {
    width: min(356px, 100%);
    max-width: 356px;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-panel);
    box-shadow: var(--elev-float), inset 0 1px 0 var(--edge-highlight);
    padding: 14px 16px 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    animation: flyoutRise var(--dur-panel) var(--ease-panel);
  }

  @keyframes flyoutRise {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .flyout-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
    min-width: 0;
  }

  .flyout-head__left {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .flyout-title {
    font-size: 14px;
    font-weight: 600;
    line-height: 1.2;
  }

  .flyout-time {
    font-size: var(--type-caption);
    color: var(--text-muted);
  }

  .flyout-head__actions {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }

  .flyout-note {
    margin: 0;
    font-size: var(--type-caption);
    color: var(--text-secondary);
  }

  .flyout-section {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding-top: 12px;
    border-top: 1px solid var(--border-subtle);
  }

  .flyout-section__label {
    font-size: var(--type-caption);
    font-weight: 600;
    color: var(--text-secondary);
  }

  .flyout-control {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .flyout-control__meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .flyout-control__name {
    font-size: var(--type-body);
    font-weight: 500;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .flyout-fader-row {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    min-width: 0;
  }

  @media (max-width: 540px) {
    .flyout-stage {
      padding: var(--sp-2);
      align-items: flex-start;
      justify-content: flex-start;
    }

    .flyout-panel {
      width: min(356px, 100%);
      max-width: 356px;
      padding: 12px 14px 14px;
      gap: 10px;
    }
  }

  @media (max-width: 380px) {
    .flyout-stage {
      padding: 6px;
    }

    .flyout-panel {
      padding: 10px 12px 12px;
      gap: 10px;
    }
  }

  @media (max-height: 360px) {
    .flyout-stage {
      padding: 6px;
    }

    .flyout-panel {
      padding: 10px 12px;
      gap: 8px;
    }

    .flyout-section {
      padding-top: 8px;
      gap: 8px;
    }
  }
</style>
