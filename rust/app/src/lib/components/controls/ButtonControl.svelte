<script lang="ts">
  import type { DeckWidget, DeviceState } from "$lib/api/types";
  import {
    getPresetCommandMeta,
    isValidLaunchTarget,
    launchTargetShortName,
    resolveWidgetTitle,
    shortName,
  } from "$lib/deck/rules";
  import { appStore } from "$lib/state/app.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import ControlFrame from "./ControlFrame.svelte";

  interface Props {
    widget: DeckWidget;
    devices: DeviceState;
    editing: boolean;
    selected: boolean;
    onSelect?: (id: string, viaKeyboard: boolean) => void;
    onStartMove?: (widget: DeckWidget, e: PointerEvent) => void;
    onStartResize?: (widget: DeckWidget, e: PointerEvent) => void;
  }

  let {
    widget,
    devices,
    editing,
    selected,
    onSelect,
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

  const model = $derived.by(() => {
    const kind = widget.Kind;

    if (kind === "scene") {
      const sc = devices.Scenes.find((s) => s.Id === widget.Target) ?? null;
      const autoName = sc ? sc.Name : "场景";
      const label = resolveWidgetTitle(widget, autoName, sc?.Name);
      return {
        label,
        icon: widget.Icon || "scene",
        disabled: !sc,
        tooltip: sc ? sc.Name : "场景未选择或已删除",
        run: async () => {
          if (!sc) return;
          await appStore.sendCommand("scene.run", sc.Id);
          appStore.showToast(`已应用「${sc.Name}」`);
        },
      };
    }

    if (kind === "action") {
      const act = devices.Actions.find((a) => a.Id === widget.Target) ?? null;
      const autoName = act ? act.Name : "快捷操作";
      const label = resolveWidgetTitle(widget, autoName, act?.Name);
      return {
        label,
        icon: widget.Icon || "action",
        disabled: !act,
        tooltip: act ? act.Name : "快捷操作未选择或已删除",
        run: async () => {
          if (!act) return;
          await appStore.sendCommand("action.run", act.Id);
          appStore.showToast(`已触发「${act.Name}」`);
        },
      };
    }

    if (kind === "lock") {
      const label = resolveWidgetTitle(widget, "锁屏");
      return {
        label,
        icon: widget.Icon || "lock",
        disabled: false,
        tooltip: label,
        run: async () => {
          await appStore.sendCommand("system.lock");
          appStore.showToast("已锁定屏幕");
        },
      };
    }

    if (kind === "screen-off") {
      const label = resolveWidgetTitle(widget, "关闭屏幕");
      return {
        label,
        icon: widget.Icon || "screen-off",
        disabled: false,
        tooltip: label,
        run: async () => {
          await appStore.sendCommand("system.display.off");
          appStore.showToast("已关闭屏幕");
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
        icon: widget.Icon || "launch",
        disabled: !valid,
        tooltip: target || "未设置启动目标",
        run: async () => {
          if (!valid) return;
          await appStore.sendCommand("launch.run", target);
          appStore.showToast(`已启动「${label}」`);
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
    let targetLabel = cmdMeta.shortLabel;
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
      tooltip: `${cmdMeta.label} → ${val}%`,
      run: async () => {
        await appStore.sendCommand(cmdMeta.command, resourceId, val);
        appStore.showToast(`${label} 已应用`);
      },
    };
  });

  const showLabel = $derived(widget.ShowLabel !== false);
  const wideRow = $derived(widget.Width >= 2 && widget.Height === 1);

  async function handleRun(): Promise<void> {
    if (model.disabled || busy) return;
    busy = true;
    try {
      await model.run();
      flashed = true;
      if (flashTimer !== null) clearTimeout(flashTimer);
      flashTimer = setTimeout(() => {
        flashed = false;
        flashTimer = null;
      }, 280);
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "操作失败", true);
    } finally {
      busy = false;
    }
  }
</script>

<ControlFrame
  {widget}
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
  {onStartMove}
  {onStartResize}
>
  <div class={["btn-body", { "is-wide": wideRow, "is-active": flashed }]}>
    <span class="btn-icon" aria-hidden="true">
      <Icon name={model.icon} size={showLabel ? "md" : "lg"} />
    </span>
    {#if showLabel}
      <span class="btn-label">{model.label}</span>
    {/if}
  </div>
</ControlFrame>

<style>
  .btn-body {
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
  }
</style>
