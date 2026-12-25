<script lang="ts">
  import type { DeckWidget, DeviceState } from "$lib/api/types";
  import {
    ACCENT_OPTIONS,
    DECK_KINDS,
    getKindMeta,
    MAX_ROWS,
    MAX_WIDGET_HEIGHT,
  } from "$lib/deck/rules";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    widget: DeckWidget | null;
    columns: number;
    devices: DeviceState;
    sheetOpen: boolean;
    onCloseSheet: () => void;
    onUpdateWidget: (next: DeckWidget) => string | null;
    onRemoveWidget: (id: string) => void;
  }

  let {
    widget,
    columns,
    devices,
    sheetOpen,
    onCloseSheet,
    onUpdateWidget,
    onRemoveWidget,
  }: Props = $props();

  let title = $state("");
  let kind = $state("note");
  let target = $state("");
  let text = $state("");
  let accent = $state("blue");
  let xVal = $state<number | string>(0);
  let yVal = $state<number | string>(0);
  let selectedCycleIds = $state<string[]>([]);
  let formError = $state("");

  // Sync local draft fields whenever the selected widget or its geometry changes.
  $effect(() => {
    if (!widget) {
      formError = "";
      return;
    }
    title = widget.Title;
    kind = widget.Kind;
    target = widget.Target ?? "";
    text = widget.Text ?? "";
    accent = widget.Accent;
    xVal = widget.X;
    yVal = widget.Y;
    formError = "";

    if (widget.Kind === "audio-cycle") {
      if (!widget.Target) {
        selectedCycleIds = devices.Audio.Devices.map((d) => d.Id);
      } else {
        const chosen = new Set(widget.Target.split("|").filter(Boolean));
        selectedCycleIds = devices.Audio.Devices.filter((d) => chosen.has(d.Id)).map((d) => d.Id);
      }
    } else {
      selectedCycleIds = devices.Audio.Devices.map((d) => d.Id);
    }
  });

  const targetChoices = $derived.by(() => {
    if (kind === "audio-device") {
      return devices.Audio.Devices.map((d) => ({ id: d.Id, name: d.Name }));
    }
    if (kind === "display-brightness" || kind === "display-sdr") {
      return devices.Displays.map((d) => ({ id: d.Id, name: d.Name }));
    }
    if (kind === "action") {
      return devices.Actions.map((a) => ({ id: a.Id, name: a.Name }));
    }
    if (kind === "scene") {
      return devices.Scenes.map((s) => ({ id: s.Id, name: s.Name }));
    }
    if (kind === "bluetooth") {
      return devices.Bluetooth.map((b) => ({ id: b.Id, name: b.Name }));
    }
    return [] as Array<{ id: string; name: string }>;
  });

  const requiresTarget = $derived(
    kind === "audio-device" ||
      kind === "display-brightness" ||
      kind === "display-sdr" ||
      kind === "action" ||
      kind === "scene" ||
      kind === "bluetooth"
  );

  const hasOfflineSavedTarget = $derived(
    requiresTarget && target.length > 0 && !targetChoices.some((c) => c.id === target)
  );

  function handleKindChange(nextKind: string): void {
    kind = nextKind;
    const meta = getKindMeta(nextKind);
    title = meta.label;
    accent = meta.accent;
    target = "";
    formError = "";

    if (nextKind === "audio-cycle") {
      selectedCycleIds = devices.Audio.Devices.map((d) => d.Id);
    } else if (nextKind === "audio-device") {
      target = (devices.Audio.Devices.find((d) => !d.IsDefault) ?? devices.Audio.Devices[0])?.Id ?? "";
    } else if (nextKind === "display-brightness" || nextKind === "display-sdr") {
      target = devices.Displays[0]?.Id ?? "";
    } else if (nextKind === "action") {
      target = devices.Actions[0]?.Id ?? "";
    } else if (nextKind === "scene") {
      target = devices.Scenes[0]?.Id ?? "";
    } else if (nextKind === "bluetooth") {
      target = devices.Bluetooth[0]?.Id ?? "";
    }

    if (widget) {
      const err = onUpdateWidget({
        ...widget,
        Kind: nextKind,
        Title: title,
        Accent: accent,
        Target: nextKind === "audio-cycle" ? null : target || null,
        Text: nextKind === "note" ? text : null,
      });
      if (err) formError = err;
    }
  }

  function handleAccentSelect(nextAccent: string): void {
    accent = nextAccent;
    if (!widget) return;
    const err = onUpdateWidget({ ...widget, Accent: nextAccent });
    if (err) formError = err;
  }

  function handleResize(dw: number, dh: number): void {
    if (!widget) return;
    const nextW = Math.max(1, Math.min(columns - widget.X, widget.Width + dw));
    const nextH = Math.max(
      1,
      Math.min(MAX_WIDGET_HEIGHT, Math.min(MAX_ROWS - widget.Y, widget.Height + dh))
    );
    if (nextW === widget.Width && nextH === widget.Height) return;
    const err = onUpdateWidget({ ...widget, Width: nextW, Height: nextH });
    formError = err ?? "";
  }

  function toggleCycleDevice(id: string): void {
    if (selectedCycleIds.includes(id)) {
      selectedCycleIds = selectedCycleIds.filter((item) => item !== id);
    } else {
      selectedCycleIds = [...selectedCycleIds, id];
    }
  }

  function handleApply(e: Event): void {
    e.preventDefault();
    if (!widget) return;
    formError = "";

    const cleanTitle = title.trim();
    if (!cleanTitle) {
      formError = "显示名称不能为空。";
      return;
    }

    const xStr = String(xVal ?? "").trim();
    const yStr = String(yVal ?? "").trim();
    const col = xStr === "" ? Number.NaN : Number(xStr);
    const row = yStr === "" ? Number.NaN : Number(yStr);
    if (!Number.isInteger(col) || !Number.isInteger(row)) {
      formError = "坐标请输入整数。";
      return;
    }

    let boundTarget: string | null = target.trim() ? target.trim() : null;
    if (kind === "audio-cycle") {
      if (selectedCycleIds.length < 2) {
        formError = "循环输出至少选择两个设备。";
        return;
      }
      // Selecting every device stores null so newly connected devices join the cycle automatically.
      boundTarget =
        selectedCycleIds.length === devices.Audio.Devices.length
          ? null
          : selectedCycleIds.join("|");
    }

    const err = onUpdateWidget({
      ...widget,
      Kind: kind,
      Title: cleanTitle,
      X: col,
      Y: row,
      Target: boundTarget,
      Text: kind === "note" ? text : null,
      Accent: accent,
    });
    if (err) {
      formError = err;
    }
  }

  function handleRemove(): void {
    if (!widget) return;
    onRemoveWidget(widget.Id);
  }
</script>

{#if sheetOpen}
  <button
    type="button"
    class="inspector-backdrop"
    aria-label="关闭属性面板"
    onclick={onCloseSheet}
  ></button>
{/if}

<aside class="inspector" class:is-sheet-open={sheetOpen} aria-label="模块属性">
  <div class="inspector__head">
    <h2 class="inspector__title">模块属性</h2>
    <button
      type="button"
      class="btn btn--ghost btn--icon inspector__close"
      aria-label="关闭属性面板"
      onclick={onCloseSheet}
    >
      <Icon name="close" />
    </button>
  </div>

  {#if !widget}
    <p class="inspector__empty">点选画布中的任意模块，或从下方模块库添加新模块。</p>
  {:else}
    <form class="inspector-form" onsubmit={handleApply}>
      <label class="field">
        <span class="field__label">显示名称</span>
        <input class="input" type="text" maxlength="60" bind:value={title} />
      </label>

      <label class="field">
        <span class="field__label">模块类型</span>
        <select
          class="select"
          value={kind}
          onchange={(e) => handleKindChange((e.currentTarget as HTMLSelectElement).value)}
        >
          {#each DECK_KINDS as k}
            <option value={k}>{getKindMeta(k).label}</option>
          {/each}
        </select>
      </label>

      {#if kind === "audio-cycle"}
        <div class="field">
          <span class="field__label">循环输出范围</span>
          <div class="cycle-checklist">
            {#each devices.Audio.Devices as dev (dev.Id)}
              <label class="check-row">
                <input
                  type="checkbox"
                  checked={selectedCycleIds.includes(dev.Id)}
                  onchange={() => toggleCycleDevice(dev.Id)}
                />
                <span>{dev.Name}</span>
              </label>
            {/each}
          </div>
          <span class="field-hint">全选时新接入的设备也会自动加入循环。</span>
        </div>
      {:else if requiresTarget}
        <label class="field">
          <span class="field__label">绑定设备或操作</span>
          <select class="select" bind:value={target}>
            <option value="">请选择绑定对象</option>
            {#each targetChoices as choice (choice.id)}
              <option value={choice.id}>{choice.name}</option>
            {/each}
            {#if hasOfflineSavedTarget}
              <option value={target}>已离线 / 已删除的原目标</option>
            {/if}
          </select>
        </label>
      {:else}
        <div class="field">
          <span class="field__label">绑定设备</span>
          <div class="auto-bind-note">
            {kind === "output-volume" || kind === "input-volume"
              ? "自动跟随系统默认设备"
              : "无需绑定设备"}
          </div>
        </div>
      {/if}

      {#if kind === "note"}
        <label class="field">
          <span class="field__label">文字内容</span>
          <textarea class="textarea" maxlength="500" bind:value={text}></textarea>
        </label>
      {/if}

      <div class="field">
        <span class="field__label">强调色</span>
        <div class="swatch-row">
          {#each ACCENT_OPTIONS as opt (opt.key)}
            <button
              type="button"
              class="swatch"
              class:is-selected={accent === opt.key}
              title={opt.label}
              aria-label={opt.label}
              aria-pressed={accent === opt.key}
              onclick={() => handleAccentSelect(opt.key)}
            >
              <span class="swatch__dot" style="background: {opt.cssVar}"></span>
            </button>
          {/each}
        </div>
      </div>

      <div class="field">
        <span class="field__label">尺寸（当前 {widget.Width} × {widget.Height} 格）</span>
        <div class="size-controls">
          <button
            type="button"
            class="size-btn"
            aria-label="减小宽度"
            disabled={widget.Width <= 1}
            onclick={() => handleResize(-1, 0)}
          >
            宽 −
          </button>
          <button
            type="button"
            class="size-btn"
            aria-label="增加宽度"
            disabled={widget.X + widget.Width >= columns}
            onclick={() => handleResize(1, 0)}
          >
            宽 +
          </button>
          <button
            type="button"
            class="size-btn"
            aria-label="减小高度"
            disabled={widget.Height <= 1}
            onclick={() => handleResize(0, -1)}
          >
            高 −
          </button>
          <button
            type="button"
            class="size-btn"
            aria-label="增加高度"
            disabled={widget.Height >= MAX_WIDGET_HEIGHT || widget.Y + widget.Height >= MAX_ROWS}
            onclick={() => handleResize(0, 1)}
          >
            高 +
          </button>
        </div>
      </div>

      <details class="coord-details">
        <summary>坐标位置（列 {widget.X}，行 {widget.Y}）</summary>
        <div class="coord-grid">
          <label class="field">
            <span class="field__label">列 X</span>
            <input
              class="input"
              type="number"
              min="0"
              max={Math.max(0, columns - widget.Width)}
              bind:value={xVal}
            />
          </label>
          <label class="field">
            <span class="field__label">行 Y</span>
            <input
              class="input"
              type="number"
              min="0"
              max={Math.max(0, MAX_ROWS - widget.Height)}
              bind:value={yVal}
            />
          </label>
        </div>
      </details>

      {#if formError}
        <p class="form-error" role="alert">{formError}</p>
      {/if}

      <div class="inspector__actions">
        <button type="submit" class="btn btn--primary">应用修改</button>
        <button type="button" class="btn btn--danger" onclick={handleRemove}>
          移除模块
        </button>
      </div>
    </form>
  {/if}
</aside>

<style>
  .inspector {
    width: 300px;
    flex-shrink: 0;
    background: var(--bg-surface);
    border-left: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    padding: var(--sp-4);
    gap: var(--sp-3);
  }

  .inspector__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding-bottom: var(--sp-2);
    border-bottom: 1px solid var(--border-subtle);
  }

  .inspector__title {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }

  .inspector__close {
    display: none;
  }

  .inspector__empty {
    margin: 0;
    font-size: var(--type-body);
    color: var(--text-secondary);
    line-height: 1.55;
  }

  .inspector-form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .auto-bind-note,
  .field-hint {
    font-size: var(--type-caption);
    color: var(--text-muted);
    line-height: 1.45;
  }

  .swatch-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .swatch {
    width: var(--touch-min);
    height: var(--touch-min);
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-inset);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: border-color var(--dur-snap) var(--ease-snap);
  }

  .swatch__dot {
    width: 18px;
    height: 18px;
    border-radius: 50%;
  }

  .swatch.is-selected {
    border-color: var(--text-primary);
    box-shadow: 0 0 0 1px var(--text-primary);
  }

  .size-controls {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 6px;
  }

  .size-btn {
    min-height: var(--touch-min);
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-raised);
    color: var(--text-primary);
    font-size: var(--type-caption);
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .size-btn:hover:not(:disabled) {
    border-color: var(--border-strong);
    background: var(--bg-hover);
  }

  .size-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .cycle-checklist {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .check-row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: var(--touch-min);
    padding: 6px 10px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    font-size: var(--type-caption);
    cursor: pointer;
  }

  .check-row input {
    width: 16px;
    height: 16px;
    accent-color: var(--accent-solid);
  }

  .coord-details {
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    padding: 8px 10px;
  }

  .coord-details summary {
    cursor: pointer;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-secondary);
    list-style: none;
    min-height: 28px;
    display: flex;
    align-items: center;
  }

  .coord-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-top: 8px;
  }

  .form-error {
    margin: 0;
    font-size: var(--type-caption);
    color: var(--danger);
    line-height: 1.45;
  }

  .inspector__actions {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-top: var(--sp-1);
  }

  .inspector-backdrop {
    display: none;
  }

  @media (max-width: 859px) {
    .inspector {
      display: none;
      position: fixed;
      left: 0;
      right: 0;
      bottom: 0;
      width: 100%;
      max-height: 78vh;
      z-index: 40;
      border-left: none;
      border-top: 1px solid var(--border-strong);
      border-radius: var(--radius-panel) var(--radius-panel) 0 0;
      box-shadow: var(--elev-float);
    }

    .inspector.is-sheet-open {
      display: flex;
    }

    .inspector-backdrop {
      display: block;
      position: fixed;
      inset: 0;
      background: rgba(0, 0, 0, 0.45);
      z-index: 35;
    }

    .inspector__close {
      display: inline-flex;
    }
  }
</style>
