<script lang="ts">
  import type { DeckProfile, DeckWidget, DeviceState } from "$lib/api/types";
  import { pickerDevices, shortName, type StackedPlacement } from "$lib/deck/rules";
  import { hostError, isSystemWidgetTitle, t } from "$lib/i18n/index.svelte";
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

  let busyId = $state<string | null>(null);
  let stripEl: HTMLDivElement | undefined = $state();
  let layoutMode = $state<"equal" | "natural-fit" | "scroll">("equal");
  // Which ends of a scrolling strip hide more chips; drives the edge fades.
  let moreBefore = $state(false);
  let moreAfter = $state(false);

  interface PickerChip {
    id: string;
    label: string;
    active: boolean;
    title: string;
  }

  const POWER_IDS = ["efficiency", "balanced", "performance"] as const;

  const customTitle = $derived(
    isSystemWidgetTitle(widget.Title) ? "" : widget.Title.trim()
  );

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
        ariaLabel: customTitle || t("controls.picker.switchOutput"),
        chips,
        emptyText: devices.Audio.Error
          ? hostError(null, devices.Audio.Error)
          : t("controls.picker.noAudioOutput"),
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
        ariaLabel: customTitle || t("controls.picker.switchMic"),
        chips,
        emptyText: !input
          ? t("controls.picker.noMic")
          : input.Error
            ? hostError(null, input.Error)
            : t("controls.picker.noMic"),
        select: async (id: string) => {
          await appStore.sendCommand("audio.input.set", id);
        },
      };
    }

    // power-mode
    const currentMode = devices.Power?.Mode ?? null;
    const chips: PickerChip[] = POWER_IDS.map((id) => {
      const label = t(`controls.picker.power.${id}`);
      return {
        id,
        label,
        active: currentMode === id,
        title: t("controls.picker.powerModeTitle", { mode: label }),
      };
    });
    return {
      icon: widget.Icon || "power-mode",
      ariaLabel: customTitle || t("kinds.power-mode.label"),
      chips: devices.Power ? chips : [],
      emptyText: t("controls.picker.powerUnavailable"),
      select: async (id: string) => {
        await appStore.sendCommand("power.mode.set", id);
      },
    };
  });

  const customHeading = $derived(widget.ShowLabel !== false ? customTitle : "");

  function measureChips(): void {
    const strip = stripEl;
    if (!strip) return;
    const buttons = Array.from(strip.querySelectorAll<HTMLButtonElement>(".picker-chip"));
    const count = buttons.length;
    if (count === 0) {
      layoutMode = "equal";
      return;
    }

    const stripStyle = getComputedStyle(strip);
    const padX =
      (parseFloat(stripStyle.paddingLeft) || 0) +
      (parseFloat(stripStyle.paddingRight) || 0);
    const gap = parseFloat(stripStyle.columnGap || stripStyle.gap) || 4;
    const available = strip.clientWidth - padX;
    if (available <= 0) return;

    const totalGaps = Math.max(0, count - 1) * gap;
    const equalSlot = (available - totalGaps) / count;

    const naturalWidths = buttons.map((btn) => {
      const btnStyle = getComputedStyle(btn);
      const btnPadX =
        (parseFloat(btnStyle.paddingLeft) || 0) +
        (parseFloat(btnStyle.paddingRight) || 0);
      const labelEl = btn.querySelector<HTMLElement>(".picker-chip__label");
      const textW = labelEl ? Math.ceil(labelEl.scrollWidth) : 0;
      return textW + btnPadX + 2;
    });

    const maxNatural = Math.max(...naturalWidths);
    const sumNatural = naturalWidths.reduce((acc, w) => acc + w, 0);

    if (maxNatural <= equalSlot + 0.5) {
      layoutMode = "equal";
    } else if (sumNatural + totalGaps <= available + 0.5) {
      layoutMode = "natural-fit";
    } else {
      layoutMode = "scroll";
    }
  }

  $effect(() => {
    const signature = model.chips.map((c) => c.label).join("\0");
    void signature;
    const strip = stripEl;
    if (!strip) return;

    measureChips();
    const raf = requestAnimationFrame(measureChips);
    if (typeof ResizeObserver === "undefined") {
      return () => cancelAnimationFrame(raf);
    }
    const ro = new ResizeObserver(() => {
      measureChips();
      updateOverflow();
    });
    ro.observe(strip);
    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
    };
  });

  function updateOverflow(): void {
    const strip = stripEl;
    if (!strip || layoutMode !== "scroll") {
      moreBefore = moreAfter = false;
      return;
    }
    moreBefore = strip.scrollLeft > 1;
    moreAfter = strip.scrollLeft + strip.clientWidth < strip.scrollWidth - 1;
  }

  // Keep the current device visible when the strip scrolls, e.g. the third of
  // three outputs in the narrow tray panel.
  $effect(() => {
    const activeIndex = model.chips.findIndex((c) => c.active);
    const strip = stripEl;
    const scrolling = layoutMode === "scroll";
    // Wait a frame: the scroll-mode chip widths land after this effect runs.
    const raf = requestAnimationFrame(() => {
      const chip = strip?.querySelectorAll<HTMLElement>(".picker-chip")[activeIndex];
      if (strip && scrolling && chip) {
        const left =
          chip.getBoundingClientRect().left - strip.getBoundingClientRect().left + strip.scrollLeft;
        const right = left + chip.offsetWidth;
        if (left < strip.scrollLeft || right > strip.scrollLeft + strip.clientWidth) {
          strip.scrollLeft = Math.max(0, left - 24);
        }
      }
      updateOverflow();
    });
    return () => cancelAnimationFrame(raf);
  });

  /** A mouse wheel has no horizontal axis; let it move a scrolling strip. */
  function handleWheel(e: WheelEvent): void {
    const strip = stripEl;
    if (!strip || layoutMode !== "scroll" || Math.abs(e.deltaX) > Math.abs(e.deltaY)) return;
    const before = strip.scrollLeft;
    strip.scrollLeft += e.deltaY;
    if (strip.scrollLeft !== before) e.preventDefault();
  }

  // Attached by hand: preventDefault needs a non-passive wheel listener.
  $effect(() => {
    const strip = stripEl;
    if (!strip) return;
    strip.addEventListener("wheel", handleWheel, { passive: false });
    return () => strip.removeEventListener("wheel", handleWheel);
  });

  async function handleSelect(chip: PickerChip): Promise<void> {
    if (editing || chip.active || busyId !== null) return;
    busyId = chip.id;
    try {
      await model.select(chip.id);
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("controls.picker.switchFailed"),
        true
      );
    } finally {
      busyId = null;
    }
  }
</script>

<ControlFrame
  {widget}
  {profile}
  {stackedPlacement}
  {editing}
  {selected}
  disabled={!editing && model.chips.length === 0}
  ariaLabel={model.ariaLabel}
  {onSelect}
  {onOpenInspector}
  {onContextMenu}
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

        <div
          bind:this={stripEl}
          class={[
            "picker-strip",
            {
              "is-equal": layoutMode === "equal",
              "is-natural-fit": layoutMode === "natural-fit",
              "is-scroll": layoutMode === "scroll",
              "more-before": moreBefore,
              "more-after": moreAfter,
            },
          ]}
          role="radiogroup"
          aria-label={model.ariaLabel}
          onscroll={updateOverflow}
        >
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

  /* Fade the edge that hides more chips so a cut-off chip reads as "scroll". */
  .picker-strip.more-after {
    mask-image: linear-gradient(to right, #000 calc(100% - 28px), transparent);
  }

  .picker-strip.more-before {
    mask-image: linear-gradient(to left, #000 calc(100% - 28px), transparent);
  }

  .picker-strip.more-before.more-after {
    mask-image: linear-gradient(
      to right,
      transparent,
      #000 28px,
      #000 calc(100% - 28px),
      transparent
    );
  }

  .picker-chip {
    flex: 1 1 0%;
    min-width: 0;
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

  .picker-strip.is-equal .picker-chip {
    flex: 1 1 0%;
    min-width: 0;
    max-width: none;
  }

  .picker-strip.is-natural-fit .picker-chip {
    flex: 1 0 auto;
    min-width: 48px;
    max-width: none;
  }

  .picker-strip.is-scroll .picker-chip {
    flex: 0 0 auto;
    min-width: 56px;
    max-width: 180px;
  }

  .picker-chip:hover:not(:disabled):not(.is-active) {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .picker-chip.is-active {
    background: var(--ctrl-solid);
    color: var(--ctrl-on);
    font-weight: 600;
  }

  .picker-chip.is-active .picker-chip__label {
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
      padding: 0 7px;
    }

    .picker-strip.is-scroll .picker-chip {
      min-width: 48px;
    }
  }
</style>
