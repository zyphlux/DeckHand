<script lang="ts">
  import type { DeckWidget } from "$lib/api/types";
  import TileFrame from "./TileFrame.svelte";

  interface Props {
    widget: DeckWidget;
    now: Date;
    editing: boolean;
    selected: boolean;
    onSelect?: (id: string, viaKeyboard: boolean) => void;
    onStartMove?: (widget: DeckWidget, e: PointerEvent) => void;
    onStartResize?: (widget: DeckWidget, e: PointerEvent) => void;
  }

  let { widget, now, editing, selected, onSelect, onStartMove, onStartResize }: Props = $props();

  const WEEKDAYS = ["星期日", "星期一", "星期二", "星期三", "星期四", "星期五", "星期六"];

  const timeText = $derived.by(() => {
    const hh = String(now.getHours()).padStart(2, "0");
    const mm = String(now.getMinutes()).padStart(2, "0");
    return `${hh}:${mm}`;
  });

  const weekdayText = $derived(WEEKDAYS[now.getDay()] ?? "");
  const dateText = $derived(`${now.getMonth() + 1}月${now.getDate()}日`);
</script>

<TileFrame
  {widget}
  {editing}
  {selected}
  {onSelect}
  {onStartMove}
  {onStartResize}
>
  <div class="clock-display">
    <span class="clock-time">{timeText}</span>
    <span class="clock-date">
      <span>{weekdayText}</span>
      <span>{dateText}</span>
    </span>
  </div>
</TileFrame>

<style>
  .clock-display {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .clock-time {
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-size: var(--type-hero);
    font-weight: 300;
    line-height: 1;
    letter-spacing: -0.02em;
    color: var(--text-primary);
  }

  .clock-date {
    display: flex;
    flex-direction: column;
    font-size: var(--type-caption);
    line-height: 1.35;
    color: var(--text-secondary);
  }

  @media (max-width: 540px) {
    .clock-time {
      font-size: 28px;
    }
  }
</style>
