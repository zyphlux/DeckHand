<script lang="ts">
  import type { DeckProfile, DeckWidget, DeviceState } from "$lib/api/types";
  import {
    cycleSet,
    isDisplayHdrSupported,
    nextInCycle,
    resolveWidgetTitle,
    shortName,
    type StackedPlacement,
  } from "$lib/deck/rules";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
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

  let busy = $state(false);

  const model = $derived.by(() => {
    const kind = widget.Kind;

    if (kind === "audio-device") {
      const dev = devices.Audio.Devices.find((d) => d.Id === widget.Target) ?? null;
      const autoName = dev ? shortName(dev.Name) : t("controls.toggle.audioOutput");
      const label = resolveWidgetTitle(widget, autoName, dev?.Name);
      const active = Boolean(dev?.IsDefault);
      return {
        label,
        icon: widget.Icon || "audio-device",
        active,
        disabled: !dev,
        tooltip: dev ? dev.Name : t("controls.toggle.deviceOffline"),
        run: async () => {
          if (!dev || dev.IsDefault) return;
          await appStore.sendCommand("audio.output.set", dev.Id);
        },
      };
    }

    if (kind === "audio-cycle") {
      const ring = cycleSet(devices.Audio, widget.Target, widget.Items);
      const current = ring.find((d) => d.IsDefault);
      const autoName = current ? shortName(current.Name) : t("kinds.audio-cycle.label");
      const label = resolveWidgetTitle(widget, autoName, current?.Name);
      const upcoming = ring.length >= 2 ? nextInCycle(ring, current) : null;
      const disabled = Boolean(devices.Audio.Error) || ring.length < 2;
      return {
        label,
        icon: widget.Icon || "audio-cycle",
        active: Boolean(current) && !disabled,
        disabled,
        tooltip: upcoming
          ? t("controls.toggle.switchTo", { name: shortName(upcoming.Name) })
          : t("kinds.audio-cycle.label"),
        run: async () => {
          const latestAudio = appStore.devices?.Audio ?? devices.Audio;
          const latestRing = cycleSet(latestAudio, widget.Target, widget.Items);
          if (latestRing.length < 2) return;
          const next = nextInCycle(latestRing, latestRing.find((d) => d.IsDefault));
          await appStore.sendCommand("audio.output.set", next.Id);
        },
      };
    }

    if (kind === "bluetooth") {
      const phone = devices.Bluetooth.find((b) => b.Id === widget.Target) ?? null;
      const autoName = phone ? shortName(phone.Name) : t("kinds.bluetooth.label");
      const label = resolveWidgetTitle(widget, autoName, phone?.Name);
      const active = Boolean(phone && devices.ConnectedBluetoothId === phone.Id);
      return {
        label,
        icon: widget.Icon || "bluetooth",
        active,
        disabled: !phone,
        tooltip: phone ? phone.Name : t("controls.toggle.phoneOffline"),
        run: async () => {
          if (!phone) return;
          if (active) {
            await appStore.sendCommand("bluetooth.disconnect");
          } else {
            await appStore.sendCommand("bluetooth.connect", phone.Id);
          }
        },
      };
    }

    if (kind === "hdr") {
      const disp =
        devices.Displays.find((d) => d.Id === widget.Target) ??
        (widget.Target ? null : devices.Displays[0] ?? null);
      const supported = disp ? isDisplayHdrSupported(disp) : false;
      const active = Boolean(disp && disp.Color.Mode === "HDR");
      const autoName =
        disp && devices.Displays.length > 1
          ? `${shortName(disp.Name)} HDR`
          : "HDR";
      const label = resolveWidgetTitle(widget, autoName, disp?.Name);
      return {
        label,
        icon: widget.Icon || "hdr",
        active,
        disabled: !disp || !supported,
        tooltip: !disp
          ? t("controls.slider.displayOffline")
          : !supported
            ? t("controls.toggle.hdrUnsupported", { name: disp.Name })
            : `${disp.Name} · ${active ? "HDR" : "SDR"}`,
        run: async () => {
          if (!disp || !supported) return;
          await appStore.sendCommand("display.hdr.set", disp.Id, active ? 0 : 1);
        },
      };
    }

    // keep-awake
    const active = Boolean(devices.KeepAwake);
    const label = resolveWidgetTitle(widget, t("kinds.keep-awake.label"));
    return {
      label,
      icon: widget.Icon || "keep-awake",
      active,
      disabled: false,
      tooltip: active ? t("controls.toggle.keepAwakeActive") : t("kinds.keep-awake.label"),
      run: async () => {
        await appStore.sendCommand("system.awake.set", null, active ? 0 : 1);
      },
    };
  });

  const showLabel = $derived(widget.ShowLabel !== false);
  const effectiveWidth = $derived(stackedPlacement ? stackedPlacement.width : widget.Width);
  const effectiveHeight = $derived(stackedPlacement ? stackedPlacement.height : widget.Height);
  const wideRow = $derived(effectiveWidth >= 2 && effectiveHeight === 1);

  async function handleToggle(): Promise<void> {
    if (model.disabled || busy) return;
    busy = true;
    try {
      await model.run();
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("controls.toggle.toggleFailed"),
        true
      );
    } finally {
      busy = false;
    }
  }
</script>

<ControlFrame
  {widget}
  {profile}
  {stackedPlacement}
  {editing}
  {selected}
  interactive={true}
  active={model.active}
  disabled={model.disabled}
  {busy}
  pressed={model.active}
  ariaLabel={model.label}
  tooltip={model.tooltip}
  onAction={() => void handleToggle()}
  {onSelect}
  {onOpenInspector}
  {onContextMenu}
  {onStartMove}
  {onStartResize}
>
  <div class={["toggle-body", { "is-wide": wideRow, "is-active": model.active }]}>
    <span class="toggle-icon" aria-hidden="true">
      <Icon name={model.icon} size={showLabel ? "md" : "lg"} />
    </span>
    {#if showLabel}
      <span class="toggle-label">{model.label}</span>
    {/if}
  </div>
</ControlFrame>

<style>
  .toggle-body {
    width: 100%;
    height: 100%;
    padding: 6px 6px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 5px;
    min-width: 0;
  }

  .toggle-body.is-wide {
    flex-direction: row;
    padding: 0 12px;
    gap: 8px;
  }

  .toggle-icon {
    display: inline-flex;
    color: var(--text-secondary);
    flex-shrink: 0;
    transition: color var(--dur-state) var(--ease-snap);
  }

  .toggle-body.is-active .toggle-icon {
    color: var(--ctrl-on);
  }

  .toggle-label {
    font-size: 11px;
    font-weight: 500;
    line-height: 1.15;
    color: var(--text-primary);
    min-width: 0;
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .toggle-body.is-wide .toggle-label {
    font-size: var(--type-caption);
  }

  .toggle-body.is-active .toggle-label {
    color: var(--ctrl-on);
    font-weight: 600;
  }
</style>
