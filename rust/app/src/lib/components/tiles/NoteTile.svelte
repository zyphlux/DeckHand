<script lang="ts">
  import type { DeckWidget } from "$lib/api/types";
  import TileFrame from "./TileFrame.svelte";

  interface Props {
    widget: DeckWidget;
    editing: boolean;
    selected: boolean;
    onSelect?: (id: string, viaKeyboard: boolean) => void;
    onStartMove?: (widget: DeckWidget, e: PointerEvent) => void;
    onStartResize?: (widget: DeckWidget, e: PointerEvent) => void;
  }

  let { widget, editing, selected, onSelect, onStartMove, onStartResize }: Props = $props();

  const hasText = $derived(Boolean(widget.Text && widget.Text.trim().length > 0));
</script>

<TileFrame
  {widget}
  {editing}
  {selected}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  <p class={["note-text", { "is-empty": !hasText }]}>
    {hasText ? widget.Text : "在编辑模式中输入备注内容。"}
  </p>
</TileFrame>

<style>
  .note-text {
    margin: 0;
    font-size: var(--type-body);
    line-height: 1.5;
    color: var(--text-secondary);
    white-space: pre-wrap;
    word-break: break-word;
    display: -webkit-box;
    line-clamp: 4;
    -webkit-line-clamp: 4;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .note-text.is-empty {
    color: var(--text-muted);
  }
</style>
