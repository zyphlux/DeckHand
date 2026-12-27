<script lang="ts">
  import type { DeviceState, PresetCommand } from "$lib/api/types";
  import {
    getKindLabel,
    getKindMeta,
    PRESET_COMMANDS,
  } from "$lib/deck/rules";
  import {
    presetTargetSpec,
    type TargetCandidate,
    type TargetEmptyLink,
  } from "$lib/deck/targets";
  import { t, type MessageKey } from "$lib/i18n/index.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  export interface PresetChoice {
    command: PresetCommand;
    target: string | null;
    value: number;
  }

  interface Props {
    mode: "list" | "preset";
    kind: string;
    devices: DeviceState;
    candidates?: TargetCandidate[];
    emptyLink?: TargetEmptyLink | null;
    onPickTarget?: (targetId: string) => void;
    onConfirmPreset?: (choice: PresetChoice) => void;
    onNavigateEmpty?: (view: "devices" | "automate", section: string) => void;
    onCancel: () => void;
  }

  let {
    mode,
    kind,
    devices,
    candidates = [],
    emptyLink = null,
    onPickTarget,
    onConfirmPreset,
    onNavigateEmpty,
    onCancel,
  }: Props = $props();

  let dialogEl = $state<HTMLDivElement | null>(null);
  let presetCommand = $state<PresetCommand>("audio.volume.set");
  let presetTarget = $state<string>("");
  let presetValue = $state<number>(50);

  const kindLabel = $derived(getKindLabel(kind));
  const kindMeta = $derived(getKindMeta(kind));

  const pSpec = $derived(presetTargetSpec(presetCommand, devices));

  // Auto-select single candidate or clear invalid target when preset command changes.
  $effect(() => {
    if (mode !== "preset") return;
    if (!pSpec.needsTarget) {
      presetTarget = "";
      return;
    }
    if (pSpec.candidates.length === 1) {
      presetTarget = pSpec.candidates[0].id;
    } else if (!pSpec.candidates.some((c) => c.id === presetTarget)) {
      presetTarget = "";
    }
  });

  $effect(() => {
    queueMicrotask(() => {
      const firstFocusable =
        dialogEl?.querySelector<HTMLElement>(
          "button:not([disabled]), select:not([disabled]), input:not([disabled])"
        ) ?? dialogEl;
      firstFocusable?.focus();
    });
  });

  function emptyMessageKey(targetKind: string, link: TargetEmptyLink | null): MessageKey {
    switch (targetKind) {
      case "audio-device":
        return "addFlow.emptyAudio";
      case "display-brightness":
        return "addFlow.emptyDisplayBrightness";
      case "display-sdr":
      case "hdr":
        return "addFlow.emptyDisplay";
      case "app-volume":
        return "addFlow.emptyApp";
      case "scene":
        return "addFlow.emptyScene";
      case "action":
        return "addFlow.emptyAction";
      case "bluetooth":
        return "addFlow.emptyBluetooth";
      default:
        if (link?.view === "automate" && link.section === "scenes") return "addFlow.emptyScene";
        if (link?.view === "automate") return "addFlow.emptyAction";
        if (link?.section === "displays") return "addFlow.emptyDisplay";
        if (link?.section === "bluetooth") return "addFlow.emptyBluetooth";
        return "addFlow.emptyApp";
    }
  }

  function linkLabelKey(link: TargetEmptyLink): MessageKey {
    if (link.view === "automate") {
      return link.section === "scenes"
        ? "addFlow.goToAutomateScenes"
        : "addFlow.goToAutomateActions";
    }
    if (link.section === "displays") return "addFlow.goToDevicesDisplays";
    if (link.section === "bluetooth") return "addFlow.goToDevicesBluetooth";
    return "addFlow.goToDevicesAudio";
  }

  const presetEmptyDescKey = $derived.by<MessageKey>(() => {
    if (presetCommand === "display.brightness.set") return "addFlow.emptyDisplayBrightness";
    if (presetCommand === "display.sdrWhiteLevel.set") return "addFlow.emptyDisplay";
    return "addFlow.emptyApp";
  });

  const canConfirmPreset = $derived(
    !pSpec.needsTarget || (presetTarget.length > 0 && pSpec.candidates.some((c) => c.id === presetTarget))
  );

  function handleKeyDown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      onCancel();
    }
  }

  function handlePresetSubmit(e: Event): void {
    e.preventDefault();
    if (!canConfirmPreset) return;
    onConfirmPreset?.({
      command: presetCommand,
      target: pSpec.needsTarget ? presetTarget : null,
      value: Math.max(0, Math.min(100, Math.round(presetValue))),
    });
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="chooser-backdrop" onclick={onCancel} onkeydown={handleKeyDown}></div>

<div
  bind:this={dialogEl}
  class="chooser"
  role="dialog"
  aria-modal="true"
  aria-label={mode === "preset"
    ? t("addFlow.choosePresetTitle")
    : t("addFlow.chooseTargetTitle", { kind: kindLabel })}
  tabindex="-1"
  onkeydown={handleKeyDown}
>
  <header class="chooser__head">
    <div class="chooser__title-group">
      <span class="chooser__badge" data-accent={kindMeta.accent} aria-hidden="true">
        <Icon name={kind} size="sm" />
      </span>
      <h2 class="chooser__title">
        {mode === "preset"
          ? t("addFlow.choosePresetTitle")
          : t("addFlow.chooseTargetTitle", { kind: kindLabel })}
      </h2>
    </div>
    <button
      type="button"
      class="btn btn--ghost btn--icon chooser__close"
      title={t("common.close")}
      aria-label={t("common.close")}
      onclick={onCancel}
    >
      <Icon name="close" size="sm" />
    </button>
  </header>

  <div class="chooser__body">
    {#if mode === "list"}
      {#if candidates.length === 0}
        <div class="chooser-empty">
          <span class="chooser-empty__icon" aria-hidden="true">
            <Icon name={kind} size="lg" />
          </span>
          <p class="chooser-empty__title">
            {t("addFlow.emptyTitle", { kind: kindLabel })}
          </p>
          <p class="chooser-empty__desc">
            {t(emptyMessageKey(kind, emptyLink))}
          </p>
          <div class="chooser-empty__actions">
            {#if emptyLink && onNavigateEmpty}
              <button
                type="button"
                class="btn btn--primary"
                onclick={() => onNavigateEmpty(emptyLink.view, emptyLink.section)}
              >
                <span>{t(linkLabelKey(emptyLink))}</span>
                <Icon name="arrow-right" size="xs" />
              </button>
            {/if}
            <button type="button" class="btn" onclick={onCancel}>
              {t("common.cancel")}
            </button>
          </div>
        </div>
      {:else}
        <ul class="candidate-list">
          {#each candidates as item (item.id)}
            <li>
              <button
                type="button"
                class="candidate-row"
                title={item.rawName}
                onclick={() => onPickTarget?.(item.id)}
              >
                <span class="candidate-row__icon" data-accent={kindMeta.accent} aria-hidden="true">
                  <Icon name={item.icon} size="sm" />
                </span>
                <span class="candidate-row__name">{item.name}</span>
                <span class="candidate-row__chevron" aria-hidden="true">
                  <Icon name="chevron-right" size="xs" />
                </span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    {:else}
      <form class="preset-form" onsubmit={handlePresetSubmit}>
        <label class="field">
          <span class="field__label">{t("inspector.presetAction")}</span>
          <select
            class="select"
            value={presetCommand}
            onchange={(e) => (presetCommand = (e.currentTarget as HTMLSelectElement).value as PresetCommand)}
          >
            {#each PRESET_COMMANDS as opt (opt.command)}
              <option value={opt.command}>{t(opt.labelKey)}</option>
            {/each}
          </select>
        </label>

        {#if pSpec.needsTarget}
          {#if pSpec.candidates.length === 0}
            <div class="advisory" role="note">
              <Icon name="alert" size="sm" />
              <div class="preset-empty-note">
                <span>{t(presetEmptyDescKey)}</span>
                {#if onNavigateEmpty}
                  <button
                    type="button"
                    class="preset-empty-link"
                    onclick={() => onNavigateEmpty(pSpec.emptyLink.view, pSpec.emptyLink.section)}
                  >
                    {t(linkLabelKey(pSpec.emptyLink))}
                  </button>
                {/if}
              </div>
            </div>
          {:else}
            <label class="field">
              <span class="field__label">{t("inspector.target")}</span>
              <select
                class="select"
                value={presetTarget}
                onchange={(e) => (presetTarget = (e.currentTarget as HTMLSelectElement).value)}
              >
                <option value="">{t("inspector.selectTarget")}</option>
                {#each pSpec.candidates as choice (choice.id)}
                  <option value={choice.id}>{choice.name}</option>
                {/each}
              </select>
            </label>
          {/if}
        {/if}

        <div class="field">
          <div class="preset-val-head">
            <span class="field__label">{t("inspector.targetValue")}</span>
            <span class="preset-val-num tabular">{presetValue}%</span>
          </div>
          <input
            class="preset-range"
            type="range"
            min="0"
            max="100"
            step="1"
            aria-label={t("inspector.targetValue")}
            bind:value={presetValue}
          />
        </div>

        <div class="preset-actions">
          <button type="button" class="btn" onclick={onCancel}>
            {t("common.cancel")}
          </button>
          <button type="submit" class="btn btn--primary" disabled={!canConfirmPreset}>
            <Icon name="plus" size="sm" />
            <span>{t("addFlow.confirmAdd")}</span>
          </button>
        </div>
      </form>
    {/if}
  </div>
</div>

<style>
  .chooser-backdrop {
    position: fixed;
    inset: 0;
    z-index: 60;
    background: rgba(6, 8, 10, 0.52);
  }

  .chooser {
    position: fixed;
    z-index: 61;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: min(420px, calc(100vw - 24px));
    max-height: min(520px, calc(100vh - 48px));
    display: flex;
    flex-direction: column;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-panel);
    box-shadow:
      inset 0 1px 0 var(--edge-highlight),
      var(--elev-float);
    outline: none;
    overflow: hidden;
    animation: chooserIn var(--dur-panel) var(--ease-panel);
  }

  @keyframes chooserIn {
    from {
      opacity: 0;
      transform: translate(-50%, calc(-50% + 10px));
    }
    to {
      opacity: 1;
      transform: translate(-50%, -50%);
    }
  }

  .chooser__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 12px 12px 10px 16px;
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }

  .chooser__title-group {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
  }

  .chooser__badge {
    width: 28px;
    height: 28px;
    border-radius: 6px;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    color: var(--tile-blue);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .chooser__badge[data-accent="mint"] {
    color: var(--tile-mint);
  }

  .chooser__badge[data-accent="amber"] {
    color: var(--tile-amber);
  }

  .chooser__badge[data-accent="violet"] {
    color: var(--tile-violet);
  }

  .chooser__badge[data-accent="neutral"] {
    color: var(--text-muted);
  }

  .chooser__title {
    margin: 0;
    font-size: var(--type-heading);
    font-weight: 600;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .chooser__close {
    flex-shrink: 0;
  }

  .chooser__body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 12px 14px 16px;
  }

  .candidate-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .candidate-row {
    width: 100%;
    min-height: 44px;
    padding: 8px 10px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-nested);
    color: var(--text-primary);
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    transition:
      border-color var(--dur-snap) var(--ease-snap),
      background-color var(--dur-snap) var(--ease-snap);
  }

  .candidate-row:hover {
    border-color: var(--accent);
    background: var(--bg-hover);
  }

  .candidate-row__icon {
    width: 28px;
    height: 28px;
    border-radius: 6px;
    background: var(--bg-surface);
    color: var(--tile-blue);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .candidate-row__icon[data-accent="mint"] {
    color: var(--tile-mint);
  }

  .candidate-row__icon[data-accent="amber"] {
    color: var(--tile-amber);
  }

  .candidate-row__icon[data-accent="violet"] {
    color: var(--tile-violet);
  }

  .candidate-row__name {
    flex: 1;
    min-width: 0;
    font-size: var(--type-body);
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .candidate-row__chevron {
    color: var(--text-muted);
    flex-shrink: 0;
    display: inline-flex;
  }

  .chooser-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 8px;
    padding: 18px 10px 6px;
  }

  .chooser-empty__icon {
    width: 44px;
    height: 44px;
    border-radius: 10px;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .chooser-empty__title {
    margin: 4px 0 0;
    font-size: var(--type-heading);
    font-weight: 600;
    color: var(--text-primary);
  }

  .chooser-empty__desc {
    margin: 0;
    max-width: 36ch;
    font-size: var(--type-caption);
    color: var(--text-secondary);
    line-height: 1.5;
  }

  .chooser-empty__actions {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 8px;
  }

  .preset-form {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .preset-val-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
  }

  .preset-val-num {
    font-size: 18px;
    font-weight: 500;
    color: var(--text-primary);
  }

  .preset-range {
    width: 100%;
    height: 28px;
    accent-color: var(--accent-solid);
  }

  .preset-empty-note {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
  }

  .preset-empty-link {
    font-size: var(--type-caption);
    font-weight: 600;
    color: var(--accent);
    text-decoration: underline;
    text-underline-offset: 2px;
  }

  .preset-actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    padding-top: 4px;
  }

  @media (max-width: 559px) {
    .chooser {
      top: auto;
      left: 0;
      right: 0;
      bottom: 0;
      transform: none;
      width: 100vw;
      max-height: 76vh;
      border-radius: var(--radius-panel) var(--radius-panel) 0 0;
      animation: chooserSlideUp var(--dur-panel) var(--ease-panel);
    }

    @keyframes chooserSlideUp {
      from {
        opacity: 0;
        transform: translateY(16px);
      }
      to {
        opacity: 1;
        transform: translateY(0);
      }
    }
  }
</style>
