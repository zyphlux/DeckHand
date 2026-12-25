<script lang="ts">
  import type { DeckProfile, DeckWidget, DeviceState } from "$lib/api/types";
  import type { StackedPlacement } from "$lib/deck/rules";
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

  let busy = $state(false);

  const media = $derived(devices.Media ?? null);
  const showLabel = $derived(widget.ShowLabel !== false);
  const iconName = $derived(widget.Icon || "media");
  const trackText = $derived.by(() => {
    if (!media) return t("controls.media.nothingPlaying");
    if (media.Artist && media.Title) return `${media.Title} · ${media.Artist}`;
    return media.Title || media.App || t("controls.media.playingFallback");
  });

  async function sendMedia(cmd: "media.previous" | "media.playpause" | "media.next"): Promise<void> {
    if (editing || !media || busy) return;
    busy = true;
    try {
      await appStore.sendCommand(cmd);
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("controls.media.controlFailed"),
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
  disabled={!editing && !media}
  ariaLabel={(!isSystemWidgetTitle(widget.Title) && widget.Title.trim()) || t("kinds.media.label")}
  tooltip={media ? `${trackText}${media.App ? ` (${media.App})` : ""}` : t("controls.media.noControllableMedia")}
  {onSelect}
  {onOpenInspector}
  {onContextMenu}
  {onStartMove}
  {onStartResize}
>
  <div class="media-row">
    <span class={["media-icon", { "is-playing": Boolean(media?.Playing) }]} aria-hidden="true">
      <Icon name={iconName} size="md" />
    </span>

    {#if showLabel}
      <div class="media-info">
        <span class={["media-title", { "is-empty": !media }]}>{trackText}</span>
      </div>
    {/if}

    <div class="media-actions">
      <button
        type="button"
        class="media-btn"
        title={t("controls.media.previous")}
        aria-label={t("controls.media.previous")}
        disabled={editing || busy || !media || !media.CanPrevious}
        tabindex={editing ? -1 : 0}
        onclick={() => void sendMedia("media.previous")}
      >
        <Icon name="skip-back" size="sm" />
      </button>

      <button
        type="button"
        class={["media-btn", "media-btn--play", { "is-playing": Boolean(media?.Playing) }]}
        title={media?.Playing ? t("controls.media.pause") : t("controls.media.play")}
        aria-label={media?.Playing ? t("controls.media.pause") : t("controls.media.play")}
        disabled={editing || busy || !media}
        tabindex={editing ? -1 : 0}
        onclick={() => void sendMedia("media.playpause")}
      >
        <Icon name={media?.Playing ? "pause" : "play"} size="sm" />
      </button>

      <button
        type="button"
        class="media-btn"
        title={t("controls.media.next")}
        aria-label={t("controls.media.next")}
        disabled={editing || busy || !media || !media.CanNext}
        tabindex={editing ? -1 : 0}
        onclick={() => void sendMedia("media.next")}
      >
        <Icon name="skip-forward" size="sm" />
      </button>
    </div>
  </div>
</ControlFrame>

<style>
  .media-row {
    width: 100%;
    height: 100%;
    padding: 0 10px 0 12px;
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .media-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    flex-shrink: 0;
    transition: color var(--dur-state) var(--ease-snap);
  }

  .media-icon.is-playing {
    color: var(--ctrl-accent);
  }

  .media-info {
    flex: 1 1 0%;
    min-width: 0;
    display: flex;
    align-items: center;
  }

  .media-title {
    font-size: var(--type-body);
    font-weight: 500;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .media-title.is-empty {
    color: var(--text-muted);
    font-size: var(--type-caption);
  }

  .media-actions {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
    margin-left: auto;
  }

  .media-btn {
    width: 34px;
    height: 34px;
    border-radius: var(--radius-control);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-primary);
    background: transparent;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap),
      opacity var(--dur-state) var(--ease-snap);
  }

  .media-btn:hover:not(:disabled) {
    background: var(--bg-hover);
  }

  .media-btn:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }

  .media-btn--play {
    background: var(--bg-raised);
  }

  .media-btn--play.is-playing {
    background: var(--ctrl-solid);
    color: var(--ctrl-on);
  }

  .media-btn--play.is-playing:hover:not(:disabled) {
    filter: brightness(1.06);
  }

  @container (max-width: 220px) {
    .media-icon {
      display: none;
    }

    .media-row {
      padding: 0 8px;
      gap: 6px;
    }

    .media-btn {
      width: 30px;
      height: 30px;
    }
  }
</style>
