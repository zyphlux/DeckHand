<script lang="ts">
  import { untrack } from "svelte";
  import type { DeckProfile, DeckWidget, DeviceState } from "$lib/api/types";
  import {
    displayBrightnessPercent,
    resolveWidgetTitle,
    shortName,
    type StackedPlacement,
  } from "$lib/deck/rules";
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
  import ControlFrame from "./ControlFrame.svelte";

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

  const model = $derived.by(() => {
    const kind = widget.Kind;

    if (kind === "output-volume") {
      const audio = devices.Audio;
      const defaultOut = audio.Devices.find((d) => d.IsDefault) ?? null;
      const autoName = defaultOut ? shortName(defaultOut.Name) : t("kinds.output-volume.label");
      const label = resolveWidgetTitle(widget, autoName, defaultOut?.Name);
      const icon = widget.Icon || (audio.Muted ? "mute" : "output-volume");
      const unavailable = audio.Error
        ? hostError(null, audio.Error)
        : !defaultOut
          ? t("controls.slider.noDefaultOutput")
          : null;
      return {
        label,
        icon,
        value: Math.round(audio.Volume * 100),
        muted: audio.Muted,
        muteable: true,
        unavailable,
        writeCommand: "audio.volume.set" as string | null,
        writeResourceId: null as string | null,
        toggleMute: async () => {
          await appStore.sendCommand("audio.mute.set", null, audio.Muted ? 0 : 1);
        },
      };
    }

    if (kind === "input-volume") {
      const input = devices.Input;
      const defaultMic = input?.Devices.find((d) => d.IsDefault) ?? null;
      const autoName = defaultMic ? shortName(defaultMic.Name) : t("kinds.input-volume.label");
      const label = resolveWidgetTitle(widget, autoName, defaultMic?.Name);
      const muted = Boolean(input?.Muted);
      const icon = widget.Icon || (muted ? "mic-off" : "input-volume");
      const unavailable = !input
        ? t("controls.slider.noMicrophone")
        : input.Error
          ? hostError(null, input.Error)
          : !defaultMic
            ? t("controls.slider.noDefaultMicrophone")
            : null;
      return {
        label,
        icon,
        value: input ? Math.round(input.Volume * 100) : 0,
        muted,
        muteable: true,
        unavailable,
        writeCommand: "audio.input.volume.set" as string | null,
        writeResourceId: null as string | null,
        toggleMute: async () => {
          if (!input) return;
          await appStore.sendCommand("audio.input.mute.set", null, input.Muted ? 0 : 1);
        },
      };
    }

    if (kind === "display-brightness") {
      const disp =
        devices.Displays.find((d) => d.Id === widget.Target) ??
        (widget.Target ? null : devices.Displays[0] ?? null);
      const autoName = disp ? shortName(disp.Name) : t("kinds.display-brightness.label");
      const label = resolveWidgetTitle(widget, autoName, disp?.Name);
      const unavailable = !disp
        ? t("controls.slider.displayOffline")
        : !disp.BrightnessSupported
          ? disp.Error
            ? hostError(null, disp.Error)
            : t("controls.slider.brightnessUnsupported")
          : null;
      return {
        label,
        icon: widget.Icon || "display-brightness",
        value: disp ? displayBrightnessPercent(disp) : 0,
        muted: false,
        muteable: false,
        unavailable,
        writeCommand: disp ? ("display.brightness.set" as string | null) : null,
        writeResourceId: disp ? disp.Id : null,
        toggleMute: null,
      };
    }

    if (kind === "display-sdr") {
      const disp =
        devices.Displays.find((d) => d.Id === widget.Target) ??
        (widget.Target ? null : devices.Displays[0] ?? null);
      const autoName = disp ? `${shortName(disp.Name)} SDR` : t("kinds.display-sdr.label");
      const rawName = disp ? `${disp.Name} SDR` : null;
      const label = resolveWidgetTitle(widget, autoName, rawName);
      const canAdjust = Boolean(
        disp &&
          disp.Color.Mode === "HDR" &&
          disp.Color.SdrPercent !== null &&
          disp.Color.DevicePath
      );
      const unavailable = !disp
        ? t("controls.slider.displayOffline")
        : !canAdjust
          ? t("controls.slider.hdrOff")
          : null;
      return {
        label,
        icon: widget.Icon || "display-sdr",
        value: Math.round(disp?.Color.SdrPercent ?? 0),
        muted: false,
        muteable: false,
        unavailable,
        writeCommand:
          disp && disp.Color.DevicePath ? ("display.sdrWhiteLevel.set" as string | null) : null,
        writeResourceId: disp?.Color.DevicePath ?? null,
        toggleMute: null,
      };
    }

    // app-volume
    const app = (devices.Apps ?? []).find((a) => a.Id === widget.Target) ?? null;
    const fallbackName = widget.Target
      ? widget.Target.replace(/\.exe$/i, "")
      : t("kinds.app-volume.label");
    const autoName = app ? app.Name : fallbackName;
    const label = resolveWidgetTitle(widget, autoName, app?.Name);
    const muted = Boolean(app?.Muted);
    const icon = widget.Icon || (muted ? "mute" : "app-volume");
    return {
      label,
      icon,
      value: app ? Math.round(app.Volume) : 0,
      muted,
      muteable: true,
      unavailable: !app ? t("controls.slider.noAudioSession") : null,
      writeCommand: app ? ("audio.app.volume.set" as string | null) : null,
      writeResourceId: app ? app.Id : null,
      toggleMute: async () => {
        if (!app) return;
        await appStore.sendCommand("audio.app.mute.set", app.Id, app.Muted ? 0 : 1);
      },
    };
  });

  const showLabel = $derived(widget.ShowLabel !== false);
  const showValue = $derived(widget.ShowValue !== false);
  const isDisabled = $derived(editing || Boolean(model.unavailable));
  const writeCommand = $derived(model.writeCommand);
  const writeResourceId = $derived(model.writeResourceId);

  let writer: CoalescedWriter | null = null;
  let view = $state<CoalescedWriteSnapshot>(createIdleSnapshot(0));
  let muteBusy = $state(false);
  let trackEl: HTMLDivElement | undefined = $state();

  const clampedProp = $derived(clampPercent(model.value));
  const displayValue = $derived(view.displayValue);
  const unconfirmed = $derived(view.unconfirmed);

  $effect(() => {
    const cmd = writeCommand;
    const resId = writeResourceId;
    if (!cmd) {
      writer = null;
      view = createIdleSnapshot(untrack(() => clampedProp));
      return;
    }
    const instance = createNumericWriter({
      command: cmd,
      resourceId: resId,
      initialValue: untrack(() => clampedProp),
      onChange: (next) => {
        view = next;
      },
      onError: (err) => {
        const detail =
          err instanceof Error && err.message
            ? hostError(null, err.message)
            : t("controls.slider.writeFailed");
        appStore.showToast(detail, true);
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
    const incoming = clampedProp;
    if (writer) {
      writer.syncExternal(incoming);
    } else {
      view = createIdleSnapshot(incoming);
    }
  });

  function valueFromPointer(clientX: number): number {
    if (!trackEl) return displayValue;
    const rect = trackEl.getBoundingClientRect();
    if (rect.width <= 0) return displayValue;
    const ratio = (clientX - rect.left) / rect.width;
    return Math.max(0, Math.min(100, Math.round(ratio * 100)));
  }

  function handlePointerDown(e: PointerEvent): void {
    if (isDisabled || e.button !== 0 || !writer) return;
    e.stopPropagation();
    writer.beginDrag();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    (e.currentTarget as HTMLElement).focus();
    writer.schedule(valueFromPointer(e.clientX));
  }

  function handlePointerMove(e: PointerEvent): void {
    if (!view.dragging || isDisabled || !writer) return;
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
    if (isDisabled || !writer) return;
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
    const next = absolute !== null ? absolute : displayValue + (delta ?? 0);
    writer.schedule(next);
  }

  async function handleMuteClick(e: MouseEvent): Promise<void> {
    e.stopPropagation();
    if (!model.toggleMute || isDisabled || muteBusy) return;
    muteBusy = true;
    try {
      await model.toggleMute();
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

<ControlFrame
  {widget}
  {profile}
  {stackedPlacement}
  {editing}
  {selected}
  muted={model.muted}
  disabled={!editing && Boolean(model.unavailable)}
  tooltip={model.unavailable ? `${model.label} · ${model.unavailable}` : model.label}
  ariaLabel={model.label}
  {onSelect}
  {onOpenInspector}
  {onContextMenu}
  {onStartMove}
  {onStartResize}
>
  <div class={["slider-row", { "is-muted": model.muted }]}>
    {#if model.muteable}
      <button
        type="button"
        class={["slider-icon-btn", { "is-muted": model.muted }]}
        title={model.muted ? t("controls.slider.unmute") : t("controls.slider.mute")}
        aria-label={
          model.muted
            ? t("controls.slider.unmuteNamed", { name: model.label })
            : t("controls.slider.muteNamed", { name: model.label })
        }
        aria-pressed={model.muted}
        disabled={isDisabled || muteBusy}
        tabindex={editing ? -1 : 0}
        onclick={handleMuteClick}
      >
        <Icon name={model.icon} size="md" />
      </button>
    {:else}
      <span class="slider-icon-static" aria-hidden="true">
        <Icon name={model.icon} size="md" />
      </span>
    {/if}

    <div class="slider-main">
      {#if showLabel}
        <div class="slider-label">
          <span class="slider-label__text">{model.label}</span>
          {#if model.unavailable}
            <span class="slider-label__status">{model.unavailable}</span>
          {/if}
        </div>
      {/if}

      <div
        bind:this={trackEl}
        class={[
          "slider-track",
          {
            "is-tall": !showLabel,
            "is-unconfirmed": unconfirmed,
            "is-disabled": isDisabled,
          },
        ]}
        style="--val: {displayValue}"
        role="slider"
        tabindex={isDisabled ? -1 : 0}
        aria-label={model.label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={displayValue}
        aria-valuetext="{displayValue}%"
        aria-disabled={isDisabled || undefined}
        onpointerdown={handlePointerDown}
        onpointermove={handlePointerMove}
        onpointerup={handlePointerUp}
        onpointercancel={handlePointerUp}
        onblur={handleBlur}
        onkeydown={handleKeyDown}
      >
        <div class="slider-rail">
          <div class="slider-fill"></div>
          <div class="slider-thumb" aria-hidden="true"></div>
        </div>
      </div>
    </div>

    {#if showValue}
      <div class={["slider-val", { "is-unconfirmed": unconfirmed }]} aria-hidden="true">
        {model.unavailable ? "—" : `${displayValue}%`}
      </div>
    {/if}
  </div>
</ControlFrame>

<style>
  .slider-row {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 100%;
    padding: 0 12px 0 8px;
    min-width: 0;
  }

  .slider-icon-btn,
  .slider-icon-static {
    width: 38px;
    height: 38px;
    border-radius: var(--radius-control);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    color: var(--ctrl-accent);
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .slider-icon-btn {
    background: transparent;
  }

  .slider-icon-btn:hover:not(:disabled) {
    background: var(--bg-hover);
  }

  .slider-icon-btn.is-muted {
    background: var(--danger-tint);
    color: var(--danger);
  }

  .slider-main {
    flex: 1 1 0%;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 6px;
  }

  .slider-label {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 6px;
    min-width: 0;
    line-height: 1.15;
  }

  .slider-label__text {
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }

  .slider-label__status {
    font-size: var(--type-micro);
    color: var(--text-muted);
    max-width: 55%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    flex-shrink: 0;
  }

  .slider-track {
    --val: 0;
    position: relative;
    width: 100%;
    padding: 7px 0;
    margin: -7px 0;
    cursor: ew-resize;
    touch-action: none;
    user-select: none;
    border-radius: 6px;
  }

  .slider-track.is-disabled {
    cursor: default;
  }

  .slider-track:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .slider-rail {
    position: relative;
    width: 100%;
    height: 10px;
    border-radius: 999px;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    overflow: visible;
    transition: border-color var(--dur-state) var(--ease-snap);
  }

  .slider-track.is-tall .slider-rail {
    height: 14px;
  }

  .slider-track.is-unconfirmed .slider-rail {
    border-style: dashed;
    border-color: var(--border-strong);
  }

  .slider-fill {
    position: absolute;
    inset: -1px auto -1px -1px;
    width: calc(var(--val) * 1% + 1px);
    max-width: calc(100% + 2px);
    border-radius: 999px;
    background: var(--ctrl-solid);
    pointer-events: none;
    transition: opacity var(--dur-state) var(--ease-snap);
  }

  .slider-row.is-muted .slider-fill {
    background: var(--text-muted);
    opacity: 0.4;
  }

  .slider-track.is-unconfirmed .slider-fill {
    opacity: 0.65;
  }

  .slider-thumb {
    position: absolute;
    top: 50%;
    left: clamp(6px, calc(var(--val) * 1%), calc(100% - 6px));
    width: 14px;
    height: 14px;
    border-radius: 50%;
    transform: translate(-50%, -50%);
    background: var(--text-primary);
    border: 2px solid var(--bg-surface);
    pointer-events: none;
    transition: transform var(--dur-state) var(--ease-snap);
  }

  .slider-track:hover:not(.is-disabled) .slider-thumb {
    transform: translate(-50%, -50%) scale(1.12);
  }

  .slider-row.is-muted .slider-thumb {
    background: var(--text-muted);
  }

  .slider-val {
    min-width: 38px;
    text-align: right;
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-size: 16px;
    font-weight: 500;
    line-height: 1;
    color: var(--text-primary);
    flex-shrink: 0;
    transition: opacity var(--dur-state) var(--ease-snap);
  }

  .slider-val.is-unconfirmed {
    opacity: 0.55;
  }

  .slider-row.is-muted .slider-val {
    color: var(--text-muted);
  }

  @container (max-width: 150px) {
    .slider-row {
      padding: 0 8px 0 6px;
      gap: 6px;
    }

    .slider-icon-btn,
    .slider-icon-static {
      width: 30px;
      height: 30px;
    }

    .slider-val {
      display: none;
    }
  }
</style>
