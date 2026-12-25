<script lang="ts">
  /**
   * Signature tactile precision fader (40-44px recessed track, 10% scale ticks,
   * leading needle). Coalesces writes to at most one per 220ms matching
   * BrightnessControl.cs, shows unconfirmed styling until the host replies,
   * and displays Chinese error text if a write fails.
   */
  import { hostError, t } from "$lib/i18n/index.svelte";

  export type FaderColor = "accent" | "ochre" | "sage" | "violet";

  interface Props {
    label: string;
    value: number;
    color?: FaderColor;
    muted?: boolean;
    compact?: boolean;
    disabled?: boolean;
    onWrite: (nextValue: number) => Promise<number | void>;
  }

  let {
    label,
    value,
    color = "accent",
    muted = false,
    compact = false,
    disabled = false,
    onWrite,
  }: Props = $props();

  const COALESCE_MS = 220;

  let confirmed = $state(0);
  let displayValue = $state(0);
  let pending = $state(false);
  let executing = $state(false);
  let dragging = $state(false);
  let errorText = $state("");

  let revision = 0;
  let timer: ReturnType<typeof setTimeout> | null = null;
  let destroyed = false;
  let trackEl: HTMLDivElement | undefined = $state();

  const clampedProp = $derived(Math.max(0, Math.min(100, Math.round(value))));
  const unconfirmed = $derived(pending || executing);

  $effect(() => {
    const incoming = clampedProp;
    if (!pending && !executing && !dragging) {
      confirmed = incoming;
      displayValue = incoming;
    }
  });

  $effect(() => {
    destroyed = false;
    return () => {
      destroyed = true;
      pending = false;
      if (timer !== null) {
        clearTimeout(timer);
        timer = null;
      }
    };
  });

  function startTimer(): void {
    if (timer !== null) clearTimeout(timer);
    timer = setTimeout(() => {
      timer = null;
      void flush();
    }, COALESCE_MS);
  }

  function scheduleWrite(nextRaw: number): void {
    const next = Math.max(0, Math.min(100, Math.round(nextRaw)));
    if (next === displayValue && !errorText) return;
    revision += 1;
    displayValue = next;
    pending = true;
    errorText = "";
    startTimer();
  }

  async function flush(): Promise<void> {
    if (executing || !pending || destroyed) return;
    executing = true;
    pending = false;
    const version = revision;
    const targetValue = displayValue;

    try {
      const replyVal = await onWrite(targetValue);
      const nextConfirmed =
        typeof replyVal === "number" && Number.isFinite(replyVal)
          ? Math.max(0, Math.min(100, Math.round(replyVal)))
          : targetValue;
      confirmed = nextConfirmed;
      if (!destroyed && revision === version) {
        displayValue = nextConfirmed;
        errorText = "";
      }
    } catch (err) {
      if (!destroyed && revision === version) {
        const detail = err instanceof Error && err.message ? hostError(null, err.message) : "";
        errorText = detail
          ? t("controls.slider.faderUnwrittenWithDetail", { detail, value: confirmed })
          : t("controls.slider.faderUnwritten", { value: confirmed });
        displayValue = confirmed;
      }
    } finally {
      executing = false;
      if (pending && !destroyed) {
        startTimer();
      }
    }
  }

  function valueFromPointer(clientX: number): number {
    if (!trackEl) return displayValue;
    const rect = trackEl.getBoundingClientRect();
    if (rect.width <= 0) return displayValue;
    const ratio = (clientX - rect.left) / rect.width;
    return Math.max(0, Math.min(100, Math.round(ratio * 100)));
  }

  function handlePointerDown(e: PointerEvent): void {
    if (disabled || e.button !== 0) return;
    e.stopPropagation();
    dragging = true;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    (e.currentTarget as HTMLElement).focus();
    scheduleWrite(valueFromPointer(e.clientX));
  }

  function handlePointerMove(e: PointerEvent): void {
    if (!dragging || disabled) return;
    scheduleWrite(valueFromPointer(e.clientX));
  }

  function handlePointerUp(e: PointerEvent): void {
    if (!dragging) return;
    dragging = false;
    const target = e.currentTarget as HTMLElement;
    if (target.hasPointerCapture(e.pointerId)) {
      target.releasePointerCapture(e.pointerId);
    }
  }

  function handleKeyDown(e: KeyboardEvent): void {
    if (disabled) return;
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
    scheduleWrite(next);
  }
</script>

<div class="fader-wrap">
  <div
    class={[
      "fader",
      {
        "fader--ochre": color === "ochre",
        "fader--sage": color === "sage",
        "fader--violet": color === "violet",
        "fader--compact": compact,
        "is-muted": muted,
        "is-unconfirmed": unconfirmed,
        "is-disabled": disabled,
      },
    ]}
    style="--fader-value: {displayValue}"
  >
    <div
      bind:this={trackEl}
      class="fader__track"
      role="slider"
      tabindex={disabled ? -1 : 0}
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={displayValue}
      aria-valuetext="{displayValue}%"
      aria-disabled={disabled || undefined}
      onpointerdown={handlePointerDown}
      onpointermove={handlePointerMove}
      onpointerup={handlePointerUp}
      onpointercancel={handlePointerUp}
      onkeydown={handleKeyDown}
    >
      <div class="fader__fill"></div>
      <div class="fader__ticks" aria-hidden="true"></div>
      <div class="fader__needle" aria-hidden="true"></div>
    </div>

    <div class="fader__readout" aria-hidden="true">
      {displayValue}<span class="fader__unit">%</span>
    </div>
  </div>

  {#if errorText}
    <p class="fader__error" role="alert">{errorText}</p>
  {/if}
</div>

<style>
  .fader-wrap {
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex: 1 1 0%;
    min-width: 0;
    width: 100%;
  }

  .fader {
    --fader-fill: var(--fader-fill-accent);
    --fader-needle: var(--fader-needle-accent);
    --fader-glow: var(--fader-glow-accent);
    --fader-value: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-width: 0;
  }

  .fader--ochre {
    --fader-fill: var(--fader-fill-ochre);
    --fader-needle: var(--fader-needle-ochre);
    --fader-glow: var(--fader-glow-ochre);
  }

  .fader--sage {
    --fader-fill: var(--fader-fill-sage);
    --fader-needle: var(--fader-needle-sage);
    --fader-glow: var(--fader-glow-sage);
  }

  .fader--violet {
    --fader-fill: var(--fader-fill-violet);
    --fader-needle: var(--fader-needle-violet);
    --fader-glow: var(--fader-glow-violet);
  }

  .fader.is-muted {
    --fader-fill: var(--fader-fill-muted);
    --fader-needle: var(--fader-needle-muted);
    --fader-glow: var(--fader-glow-muted);
  }

  .fader__track {
    position: relative;
    flex: 1 1 0%;
    min-width: 48px;
    height: 42px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    box-shadow: var(--fader-well-shadow);
    overflow: hidden;
    cursor: ew-resize;
    touch-action: none;
    user-select: none;
    transition: border-color var(--dur-snap) var(--ease-snap);
  }

  .fader.is-disabled .fader__track {
    cursor: default;
  }

  .fader.is-unconfirmed .fader__track {
    border-style: dashed;
    border-color: var(--border-strong);
  }

  .fader__track:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
    border-color: var(--focus-ring);
  }

  .fader--compact {
    gap: 6px;
  }

  .fader--compact .fader__track {
    height: 40px;
    min-width: 40px;
  }

  .fader--compact .fader__readout {
    min-width: 36px;
    font-size: 19px;
  }

  .fader__ticks {
    position: absolute;
    inset: 0;
    z-index: 1;
    pointer-events: none;
    background-image: repeating-linear-gradient(
      to right,
      transparent 0,
      transparent calc(10% - 1px),
      var(--tick-color) calc(10% - 1px),
      var(--tick-color) 10%
    );
    background-size: 100% 8px;
    background-position: bottom;
    background-repeat: no-repeat;
  }

  .fader__fill {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    width: calc(var(--fader-value) * 1%);
    background: var(--fader-fill);
    pointer-events: none;
  }

  .fader.is-unconfirmed .fader__fill {
    opacity: 0.72;
  }

  .fader__needle {
    position: absolute;
    top: 3px;
    bottom: 3px;
    left: clamp(2px, calc(var(--fader-value) * 1% - 2px), calc(100% - 5px));
    width: 3px;
    border-radius: 2px;
    background: var(--fader-needle);
    box-shadow: 0 0 6px var(--fader-glow);
    z-index: 1;
    pointer-events: none;
  }

  .fader__readout {
    min-width: 48px;
    text-align: right;
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-size: var(--type-metric);
    font-weight: 400;
    line-height: 1;
    color: var(--text-primary);
    flex-shrink: 0;
    transition: opacity var(--dur-snap) var(--ease-snap);
  }

  .fader.is-unconfirmed .fader__readout {
    opacity: 0.56;
  }

  .fader__unit {
    font-size: 12px;
    color: var(--text-muted);
    margin-left: 1px;
  }

  .fader.is-muted .fader__readout {
    color: var(--text-muted);
  }

  .fader__error {
    margin: 0;
    font-size: var(--type-micro);
    line-height: 1.35;
    color: var(--danger);
  }

  @media (max-width: 540px) {
    .fader {
      gap: 8px;
    }

    .fader__track {
      min-width: 44px;
    }

    .fader__readout {
      min-width: 38px;
      font-size: 19px;
    }
  }
</style>
