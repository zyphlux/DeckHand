<script lang="ts">
  import type { DeckWidget, DeviceState } from "$lib/api/types";
  import { pickerDevices, shortName } from "$lib/deck/rules";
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

  let busyId = $state<string | null>(null);

  interface PickerChip {
    id: string;
    label: string;
    active: boolean;
    title: string;
  }

  const POWER_CHIPS: readonly { id: string; label: string }[] = [
    { id: "efficiency", label: "节能" },
    { id: "balanced", label: "平衡" },
    { id: "performance", label: "性能" },
  ];

  const model = $derived.by(() => {
    const kind = widget.Kind;

    if (kind === "output-picker") {
      const list = pickerDevices(devices.Audio.Devices, widget.Items);
      const chips: PickerChip[] = list.map((d) => ({
        id: d.Id,
        label: shortName(d.Name),
        active: d.IsDefault,
        title: d.Name,
      }));
      return {
        icon: widget.Icon || "output-picker",
        ariaLabel: widget.Title.trim() || "切换音频输出",
        chips,
        emptyText: devices.Audio.Error ?? "无可用音频输出",
        select: async (id: string) => {
          await appStore.sendCommand("audio.output.set", id);
        },
      };
    }

    if (kind === "input-picker") {
      const input = devices.Input;
      const list = input ? pickerDevices(input.Devices, widget.Items) : [];
      const chips: PickerChip[] = list.map((d) => ({
        id: d.Id,
        label: shortName(d.Name),
        active: d.IsDefault,
        title: d.Name,
      }));
      return {
        icon: widget.Icon || "input-picker",
        ariaLabel: widget.Title.trim() || "切换麦克风",
        chips,
        emptyText: !input ? "无可用麦克风" : input.Error ?? "无可用麦克风",
        select: async (id: string) => {
          await appStore.sendCommand("audio.input.set", id);
        },
      };
    }

    // power-mode
    const currentMode = devices.Power?.Mode ?? null;
    const chips: PickerChip[] = POWER_CHIPS.map((opt) => ({
      id: opt.id,
      label: opt.label,
      active: currentMode === opt.id,
      title: `电源模式：${opt.label}`,
    }));
    return {
      icon: widget.Icon || "power-mode",
      ariaLabel: widget.Title.trim() || "电源模式",
      chips: devices.Power ? chips : [],
      emptyText: "无法读取电源模式",
      select: async (id: string) => {
        await appStore.sendCommand("power.mode.set", id);
      },
    };
  });

  const customHeading = $derived(
    widget.ShowLabel !== false && widget.Title.trim().length > 0
      ? widget.Title.trim()
      : ""
  );

  async function handleSelect(chip: PickerChip): Promise<void> {
    if (editing || chip.active || busyId !== null) return;
    busyId = chip.id;
    try {
      await model.select(chip.id);
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "切换失败", true);
    } finally {
      busyId = null;
    }
  }
</script>

<ControlFrame
  {widget}
  {editing}
  {selected}
  disabled={!editing && model.chips.length === 0}
  ariaLabel={model.ariaLabel}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  <div class={["picker-wrap", { "has-heading": customHeading.length > 0 }]}>
    {#if customHeading}
      <div class="picker-heading">{customHeading}</div>
    {/if}

    {#if model.chips.length === 0}
      <div class="picker-empty">{model.emptyText}</div>
    {:else}
      <div class="picker-row">
        {#if !customHeading}
          <span class="picker-icon" aria-hidden="true">
            <Icon name={model.icon} size="sm" />
          </span>
        {/if}

        <div class="picker-strip" role="radiogroup" aria-label={model.ariaLabel}>
          {#each model.chips as chip (chip.id)}
            <button
              type="button"
              class={["picker-chip", { "is-active": chip.active }]}
              role="radio"
              aria-checked={chip.active}
              title={chip.title}
              disabled={editing || busyId !== null}
              tabindex={editing ? -1 : 0}
              onclick={() => void handleSelect(chip)}
            >
              <span class="picker-chip__label">{chip.label}</span>
            </button>
          {/each}
        </div>
      </div>
    {/if}
  </div>
</ControlFrame>

<style>
  .picker-wrap {
    width: 100%;
    height: 100%;
    padding: 8px 8px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 4px;
    min-width: 0;
  }

  .picker-wrap.has-heading {
    padding: 6px 8px 7px;
  }

  .picker-heading {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-secondary);
    line-height: 1.1;
    padding: 0 2px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .picker-empty {
    font-size: var(--type-caption);
    color: var(--text-muted);
    padding: 0 4px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .picker-row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1;
    min-width: 0;
    min-height: 0;
  }

  .picker-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--ctrl-accent);
    padding-left: 4px;
    flex-shrink: 0;
  }

  .picker-strip {
    display: flex;
    align-items: stretch;
    gap: 4px;
    flex: 1 1 0%;
    min-width: 0;
    height: 100%;
    max-height: 40px;
    padding: 3px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    overflow-x: auto;
    scrollbar-width: none;
  }

  .picker-strip::-webkit-scrollbar {
    display: none;
  }

  .picker-chip {
    flex: 1 0 auto;
    min-width: 56px;
    max-width: 168px;
    padding: 0 10px;
    border-radius: 5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-secondary);
    background: transparent;
    white-space: nowrap;
    overflow: hidden;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .picker-chip:hover:not(:disabled):not(.is-active) {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .picker-chip.is-active {
    background: var(--ctrl-solid);
    color: var(--ctrl-on);
  }

  .picker-chip__label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @container (max-width: 240px) {
    .picker-icon {
      display: none;
    }

    .picker-chip {
      min-width: 48px;
      padding: 0 7px;
    }
  }
</style>
