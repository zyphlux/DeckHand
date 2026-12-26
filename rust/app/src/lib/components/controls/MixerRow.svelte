<script lang="ts">
  import { untrack } from "svelte";
  import type { AppAudioItem } from "$lib/api/types";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import {
    clampPercent,
    createIdleSnapshot,
    type CoalescedWriteSnapshot,
    type CoalescedWriter,
  } from "$lib/ui/coalesced-write";
  import { createNumericWriter } from "$lib/ui/numeric-write-registry";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    app: AppAudioItem;
    showValue: boolean;
    disabled: boolean;
  }

  let { app, showValue, disabled }: Props = $props();

  const appId = $derived(app.Id);
  const clampedProp = $derived(clampPercent(app.Volume));

  let writer: CoalescedWriter | null = null;
  let view = $state<CoalescedWriteSnapshot>(createIdleSnapshot(0));
  let muteBusy = $state(false);
  let trackEl: HTMLDivElement | undefined = $state();

  const displayValue = $derived(view.displayValue);
  const unconfirmed = $derived(view.unconfirmed);

  $effect(() => {
    const instance = createNumericWriter({
      command: "audio.app.volume.set",
      resourceId: appId,
      initialValue: untrack(() => clampedProp),
      onChange: (next) => {
        view = next;
      },
      onError: (err) => {
        appStore.showToast(
          err instanceof Error
            ? hostError(null, err.message)
            : t("controls.mixer.volumeWriteFailed"),
          true
        );
      },
    });
    writer = instance;
    view = instance.snapshot;
    return () => {
      if (writer === instance) {
        writer = null;
      }
      instance.destroy();
    };
  });

  $effect(() => {
    writer?.syncExternal(clampedProp);
  });

  function valueFromPointer(clientX: number): number {
    if (!trackEl) return displayValue;
    const rect = trackEl.getBoundingClientRect();
    if (rect.width <= 0) return displayValue;
    const ratio = (clientX - rect.left) / rect.width;
    return Math.max(0, Math.min(100, Math.round(ratio * 100)));
  }

  function handlePointerDown(e: PointerEvent): void {
    if (disabled || e.button !== 0 || !writer) return;
    e.stopPropagation();
    writer.beginDrag();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    (e.currentTarget as HTMLElement).focus();
    writer.schedule(valueFromPointer(e.clientX));
  }

  function handlePointerMove(e: PointerEvent): void {
    if (!view.dragging || disabled || !writer) return;
    writer.schedule(valueFromPointer(e.clientX));
  }

  function handlePointerUp(e: PointerEvent): void {
    if (!view.dragging) return;
    const target = e.currentTarget as HTMLElement;
    if (target.hasPointerCapture(e.pointerId)) {
      target.releasePointerCapture(e.pointerId);
    }
    writer?.endDrag();
  }

  function handleBlur(): void {
    writer?.flush();
  }

  function handleKeyDown(e: KeyboardEvent): void {
    if (disabled || !writer) return;
    let delta: number | null = null;
    let absolute: number | null = null;
    switch (e.key) {
      case "ArrowRight":
      case "ArrowUp":
        delta = 1;
        break;
      case "ArrowLeft":
      case "ArrowDown":
        delta = -1;
        break;
      case "PageUp":
        delta = 10;
        break;
      case "PageDown":
        delta = -10;
        break;
      case "Home":
        absolute = 0;
        break;
      case "End":
        absolute = 100;
        break;
      default:
        return;
    }
    e.preventDefault();
    e.stopPropagation();
    writer.schedule(absolute !== null ? absolute : displayValue + (delta ?? 0));
  }

  async function toggleMute(e: MouseEvent): Promise<void> {
    e.stopPropagation();
    if (disabled || muteBusy) return;
    muteBusy = true;
    try {
      await appStore.sendCommand("audio.app.mute.set", app.Id, app.Muted ? 0 : 1);
    } catch (err) {
      appStore.showToast(
        err instanceof Error
          ? hostError(null, err.message)
          : t("controls.slider.muteToggleFailed"),
        true
      );
    } finally {
      muteBusy = false;
    }
  }
</script>

<div class={["mixer-row", { "is-muted": app.Muted }]}>
  <button
    type="button"
    class={["mixer-mute", { "is-muted": app.Muted }]}
    title={
      app.Muted
        ? t("controls.slider.unmuteNamed", { name: app.Name })
        : t("controls.slider.muteNamed", { name: app.Name })
    }
    aria-label={
      app.Muted
        ? t("controls.slider.unmuteNamed", { name: app.Name })
        : t("controls.slider.muteNamed", { name: app.Name })
    }
    aria-pressed={app.Muted}
    disabled={disabled || muteBusy}
    tabindex={disabled ? -1 : 0}
    onclick={toggleMute}
  >
    <Icon name={app.Muted ? "mute" : "output-volume"} size="sm" />
  </button>

  <div class="mixer-main">
    <span class="mixer-name">{app.Name}</span>
    <div
      bind:this={trackEl}
      class={["mixer-track", { "is-unconfirmed": unconfirmed, "is-disabled": disabled }]}
      style="--val: {displayValue}"
      role="slider"
      tabindex={disabled ? -1 : 0}
      aria-label={t("controls.mixer.appVolumeAria", { name: app.Name })}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={displayValue}
      aria-valuetext="{displayValue}%"
      aria-disabled={disabled || undefined}
      onpointerdown={handlePointerDown}
      onpointermove={handlePointerMove}
      onpointerup={handlePointerUp}
      onpointercancel={handlePointerUp}
      onblur={handleBlur}
      onkeydown={handleKeyDown}
    >
      <div class="mixer-rail">
        <div class="mixer-fill"></div>
      </div>
    </div>
  </div>

  {#if showValue}
    <span class={["mixer-val", { "is-unconfirmed": unconfirmed }]} aria-hidden="true">
      {displayValue}%
    </span>
  {/if}
</div>

<style>
  .mixer-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px 6px 6px;
    min-height: 44px;
    border-bottom: 1px solid var(--border-subtle);
    min-width: 0;
  }

  .mixer-row:last-child {
    border-bottom: none;
  }

  .mixer-mute {
    width: 32px;
    height: 32px;
    border-radius: var(--radius-control);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--ctrl-accent);
    flex-shrink: 0;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .mixer-mute:hover:not(:disabled) {
    background: var(--bg-hover);
  }

  .mixer-mute.is-muted {
    background: var(--danger-tint);
    color: var(--danger);
  }

  .mixer-main {
    flex: 1 1 0%;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .mixer-name {
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-primary);
    line-height: 1.1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .mixer-row.is-muted .mixer-name {
    color: var(--text-muted);
  }

  .mixer-track {
    --val: 0;
    padding: 5px 0;
    margin: -5px 0;
    cursor: ew-resize;
    touch-action: none;
    user-select: none;
    border-radius: 4px;
  }

  .mixer-track.is-disabled {
    cursor: default;
  }

  .mixer-track:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .mixer-rail {
    position: relative;
    height: 7px;
    border-radius: 999px;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    overflow: hidden;
  }

  .mixer-track.is-unconfirmed .mixer-rail {
    border-style: dashed;
    border-color: var(--border-strong);
  }

  .mixer-fill {
    position: absolute;
    inset: 0 auto 0 0;
    width: calc(var(--val) * 1%);
    border-radius: 999px;
    background: var(--ctrl-solid);
    pointer-events: none;
  }

  .mixer-row.is-muted .mixer-fill {
    background: var(--text-muted);
    opacity: 0.4;
  }

  .mixer-val {
    min-width: 34px;
    text-align: right;
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-size: 14px;
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .mixer-val.is-unconfirmed {
    opacity: 0.55;
  }
</style>
