<script lang="ts">
  import type { DeckProfile, DeckWidget, DeviceState } from "$lib/api/types";
  import {
    getPresetCommandMeta,
    isValidLaunchTarget,
    launchTargetShortName,
    resolveWidgetTitle,
    shortName,
    type StackedPlacement,
  } from "$lib/deck/rules";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import { runs, runScene } from "$lib/state/scene-run.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import ControlFrame from "./ControlFrame.svelte";
  import AppIcon from "$lib/components/launcher/AppIcon.svelte";
  import { systemTargetInfo } from "$lib/launcher/system-targets";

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
  let flashed = $state(false);
  let flashTimer: ReturnType<typeof setTimeout> | null = null;

  $effect(() => {
    return () => {
      if (flashTimer !== null) {
        clearTimeout(flashTimer);
        flashTimer = null;
      }
    };
  });

  /** Launch tiles show the target's own icon unless the user picked a glyph. */
  const shellIconTarget = $derived(
    widget.Kind === "launch" &&
      !widget.Icon &&
      isValidLaunchTarget(widget.Target) &&
      !/^(https?|ms-settings):/i.test(widget.Target?.trim() ?? "")
      ? (widget.Target?.trim() ?? null)
      : null
  );

  const model = $derived.by(() => {
    const kind = widget.Kind;

    if (kind === "scene") {
      const sc = devices.Scenes.find((s) => s.Id === widget.Target) ?? null;
      const autoName = sc ? sc.Name : t("kinds.scene.label");
      const label = resolveWidgetTitle(widget, autoName, sc?.Name);
      return {
        label,
        icon: widget.Icon || "scene",
        disabled: !sc || runs.busy,
        tooltip: sc ? sc.Name : t("controls.button.sceneMissing"),
        run: async () => {
          if (!sc) return;
          return runScene(sc);
        },
      };
    }

    if (kind === "action") {
      const act = devices.Actions.find((a) => a.Id === widget.Target) ?? null;
      const autoName = act ? act.Name : t("kinds.action.label");
      const label = resolveWidgetTitle(widget, autoName, act?.Name);
      return {
        label,
        icon: widget.Icon || "action",
        disabled: !act,
        tooltip: act ? act.Name : t("controls.button.actionMissing"),
        run: async () => {
          if (!act) return;
          await appStore.sendCommand("action.run", act.Id);
          appStore.showToast(t("controls.button.actionTriggered", { name: act.Name }));
        },
      };
    }

    if (kind === "lock") {
      const label = resolveWidgetTitle(widget, t("kinds.lock.label"));
      return {
        label,
        icon: widget.Icon || "lock",
        disabled: false,
        tooltip: label,
        run: async () => {
          await appStore.sendCommand("system.lock");
          appStore.showToast(t("controls.button.screenLocked"));
        },
      };
    }

    if (kind === "screen-off") {
      const label = resolveWidgetTitle(widget, t("kinds.screen-off.label"));
      return {
        label,
        icon: widget.Icon || "screen-off",
        disabled: false,
        tooltip: label,
        run: async () => {
          await appStore.sendCommand("system.display.off");
          appStore.showToast(t("controls.button.screenTurnedOff"));
        },
      };
    }

    if (kind === "launch") {
      const target = widget.Target?.trim() ?? "";
      const valid = isValidLaunchTarget(target);
      const autoName = launchTargetShortName(target);
      const label = resolveWidgetTitle(widget, autoName);
      return {
        label,
        icon: widget.Icon || systemTargetInfo(target)?.icon || "launch",
        disabled: !valid,
        tooltip: target || t("controls.button.launchNotSet"),
        run: async () => {
          if (!valid) return;
          await appStore.sendCommand("launch.run", target);
          appStore.showToast(t("controls.button.launched", { name: label }));
        },
      };
    }

    // preset
    const cmdMeta = getPresetCommandMeta(widget.Command);
    const val =
      widget.Value !== undefined && widget.Value !== null && Number.isFinite(widget.Value)
        ? Math.max(0, Math.min(100, Math.round(widget.Value)))
        : 50;
    const showVal = widget.ShowValue !== false;

    let resourceId: string | null = null;
    let targetLabel = t(cmdMeta.shortLabelKey);
    let disabled = false;

    if (cmdMeta.targetType === "display") {
      const disp =
        devices.Displays.find((d) => d.Id === widget.Target) ??
        (widget.Target ? null : devices.Displays[0] ?? null);
      if (!disp) {
        disabled = true;
      } else {
        targetLabel = shortName(disp.Name);
        if (cmdMeta.command === "display.sdrWhiteLevel.set") {
          resourceId = disp.Color.DevicePath ?? disp.Id;
        } else {
          resourceId = disp.Id;
        }
      }
    } else if (cmdMeta.targetType === "app") {
      const app = (devices.Apps ?? []).find((a) => a.Id === widget.Target) ?? null;
      if (!app) {
        disabled = true;
        if (widget.Target) targetLabel = widget.Target.replace(/\.exe$/i, "");
      } else {
        resourceId = app.Id;
        targetLabel = app.Name;
      }
    }

    const autoName = showVal ? `${targetLabel} ${val}%` : targetLabel;
    const label = resolveWidgetTitle(widget, autoName);
    return {
      label,
      icon: widget.Icon || "preset",
      disabled,
      tooltip: t("controls.button.presetTooltip", { label: t(cmdMeta.labelKey), value: val }),
      run: async () => {
        await appStore.sendCommand(cmdMeta.command, resourceId, val);
        appStore.showToast(t("controls.button.presetApplied", { label }));
      },
    };
  });

  const showLabel = $derived(widget.ShowLabel !== false);
  const effectiveWidth = $derived(stackedPlacement ? stackedPlacement.width : widget.Width);
  const effectiveHeight = $derived(stackedPlacement ? stackedPlacement.height : widget.Height);
  const wideRow = $derived(effectiveWidth >= 2 && effectiveHeight === 1);

  async function handleRun(): Promise<void> {
    if (model.disabled || busy) return;
    busy = true;
    try {
      if ((await model.run()) === false) return;
      flashed = true;
      if (flashTimer !== null) clearTimeout(flashTimer);
      flashTimer = setTimeout(() => {
        flashed = false;
        flashTimer = null;
      }, 280);
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("errors.operationFailed"),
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
  active={flashed}
  disabled={model.disabled}
  {busy}
  ariaLabel={model.label}
  tooltip={model.tooltip}
  onAction={() => void handleRun()}
  {onSelect}
  {onOpenInspector}
  {onContextMenu}
  {onStartMove}
  {onStartResize}
>
  <div class={["btn-body", { "is-wide": wideRow, "is-active": flashed }]}>
    {#if widget.Kind === "scene" && widget.Target && runs.badges[widget.Target] !== undefined}
      <span class={["badge", { "failed": !runs.badges[widget.Target] }]}>
        {runs.badges[widget.Target] ? "✓" : "⚠"}
      </span>
    {/if}
    <span class="btn-icon" aria-hidden="true">
      {#if shellIconTarget}
        <AppIcon target={shellIconTarget} size={showLabel ? 28 : 36} fallback={model.icon} />
      {:else}
        <Icon name={model.icon} size={showLabel ? "md" : "lg"} />
      {/if}
    </span>
    {#if showLabel}
      <span class="btn-label">{model.label}</span>
    {/if}
  </div>
</ControlFrame>

<style>
  .badge {
    position: absolute;
    top: 2px;
    right: 4px;
    color: var(--sage);
    font-weight: 700;
  }
  .badge.failed { color: var(--ochre); }
  .btn-body {
    position: relative;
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

  .btn-body.is-wide {
    flex-direction: row;
    padding: 0 12px;
    gap: 8px;
  }

  .btn-icon {
    display: inline-flex;
    color: var(--ctrl-accent);
    flex-shrink: 0;
    transition: color var(--dur-state) var(--ease-snap);
  }

  .btn-body.is-active .btn-icon {
    color: var(--ctrl-on);
  }

  .btn-label {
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

  .btn-body.is-wide .btn-label {
    font-size: var(--type-caption);
  }

  .btn-body.is-active .btn-label {
    color: var(--ctrl-on);
    font-weight: 600;
  }
</style>
