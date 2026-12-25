<script lang="ts">
  import type { DeckProfile, DeckWidget } from "$lib/api/types";
  import type { StackedPlacement } from "$lib/deck/rules";
  import { isSystemWidgetTitle, t } from "$lib/i18n/index.svelte";
  import ControlFrame from "./ControlFrame.svelte";

  interface Props {
    widget: DeckWidget;
    profile?: DeckProfile | null;
    stackedPlacement?: StackedPlacement | null;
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
    editing,
    selected,
    onSelect,
    onOpenInspector,
    onContextMenu,
    onStartMove,
    onStartResize,
  }: Props = $props();

  const text = $derived(widget.Text?.trim() ?? "");
  const title = $derived(
    widget.ShowLabel !== false && !isSystemWidgetTitle(widget.Title)
      ? widget.Title.trim()
      : ""
  );
  const effectiveHeight = $derived(stackedPlacement ? stackedPlacement.height : widget.Height);
  const multiLine = $derived(effectiveHeight >= 2);
</script>

<ControlFrame
  {widget}
  {profile}
  {stackedPlacement}
  {editing}
  {selected}
  ariaLabel={title || t("kinds.note.label")}
  tooltip={text || undefined}
  {onSelect}
  {onOpenInspector}
  {onContextMenu}
  {onStartMove}
  {onStartResize}
>
  <div class={["note-box", { "is-multi": multiLine }]}>
    {#if title && multiLine}
      <div class="note-title">{title}</div>
    {/if}
    <p class={["note-text", { "is-empty": !text, "is-multi": multiLine }]}>
      {text || title || t("controls.note.empty")}
    </p>
  </div>
</ControlFrame>

<style>
  .note-box {
    width: 100%;
    height: 100%;
    padding: 0 12px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 4px;
    min-width: 0;
  }

  .note-box.is-multi {
    justify-content: flex-start;
    padding: 10px 12px;
  }

  .note-title {
    font-size: 11px;
    font-weight: 600;
    color: var(--ctrl-accent);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    flex-shrink: 0;
  }

  .note-text {
    margin: 0;
    font-size: var(--type-body);
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .note-text.is-multi {
    white-space: pre-wrap;
    word-break: break-word;
    line-height: 1.45;
    display: -webkit-box;
    line-clamp: 6;
    -webkit-line-clamp: 6;
    -webkit-box-orient: vertical;
  }

  .note-text.is-empty {
    color: var(--text-muted);
  }
</style>
