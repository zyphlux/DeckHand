<script lang="ts">
  import type { DeckWidget, DeviceState, PresetCommand } from "$lib/api/types";
  import {
    ACCENT_OPTIONS,
    DECK_KINDS,
    getKindMeta,
    getPresetCommandMeta,
    isValidLaunchTarget,
    MAX_ITEMS,
    MAX_ROWS,
    MAX_WIDGET_HEIGHT,
    PALETTE_GROUPS,
    PRESET_COMMANDS,
    shortName,
  } from "$lib/deck/rules";
  import { ICON_PICKER_OPTIONS } from "$lib/icons/catalog";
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
  let iconOverride = $state<string>("");
  let showLabel = $state(true);
  let showValue = $state(true);
  let items = $state<string[]>([]);
  let command = $state<PresetCommand>("audio.volume.set");
  let presetValue = $state<number>(50);
  let xVal = $state<number | string>(0);
  let yVal = $state<number | string>(0);
  let formError = $state("");
  let iconPickerOpen = $state(false);

  let syncedWidgetId = "";

  // Re-sync local inputs when switching widgets; also keep X/Y synced after grid drags.
  $effect(() => {
    if (!widget) {
      syncedWidgetId = "";
      formError = "";
      return;
    }

    xVal = widget.X;
    yVal = widget.Y;

    if (widget.Id === syncedWidgetId) return;
    syncedWidgetId = widget.Id;

    title = widget.Title;
    kind = widget.Kind;
    target = widget.Target ?? "";
    text = widget.Text ?? "";
    accent = widget.Accent;
    iconOverride = widget.Icon ?? "";
    showLabel = widget.ShowLabel !== false;
    showValue = widget.ShowValue !== false;
    command = (getPresetCommandMeta(widget.Command).command) as PresetCommand;
    presetValue =
      widget.Value !== undefined && widget.Value !== null && Number.isFinite(widget.Value)
        ? Math.max(0, Math.min(100, Math.round(widget.Value)))
        : 50;
    formError = "";
    iconPickerOpen = false;

    if (Array.isArray(widget.Items) && widget.Items.length > 0) {
      items = [...widget.Items];
    } else if (widget.Kind === "audio-cycle" && widget.Target) {
      items = widget.Target.split("|").filter(Boolean);
    } else {
      items = [];
    }
  });

  const kindGroups = $derived(
    PALETTE_GROUPS.map((g) => ({
      group: g,
      kinds: DECK_KINDS.filter((k) => getKindMeta(k).group === g.key),
    }))
  );

  const meta = $derived(getKindMeta(kind));
  const presetMeta = $derived(getPresetCommandMeta(command));

  const supportsItems = $derived(
    kind === "output-picker" || kind === "input-picker" || kind === "audio-cycle"
  );

  const supportsShowValue = $derived(
    meta.renderType === "slider" ||
      meta.renderType === "mixer" ||
      kind === "performance" ||
      kind === "preset"
  );

  const availableItemPool = $derived.by(() => {
    if (kind === "input-picker") {
      return (devices.Input?.Devices ?? []).map((d) => ({ id: d.Id, name: shortName(d.Name), raw: d.Name }));
    }
    return devices.Audio.Devices.map((d) => ({ id: d.Id, name: shortName(d.Name), raw: d.Name }));
  });

  const orderedSelectedItems = $derived(
    items.map((id) => {
      const found = availableItemPool.find((d) => d.id === id);
      return {
        id,
        name: found ? found.name : "离线设备",
        offline: !found,
      };
    })
  );

  const unselectedPoolItems = $derived(
    availableItemPool.filter((d) => !items.includes(d.id))
  );

  const targetChoices = $derived.by(() => {
    if (kind === "audio-device") {
      return devices.Audio.Devices.map((d) => ({ id: d.Id, name: shortName(d.Name) }));
    }
    if (kind === "display-brightness" || kind === "display-sdr" || kind === "hdr") {
      return devices.Displays.map((d) => ({ id: d.Id, name: shortName(d.Name) }));
    }
    if (kind === "app-volume") {
      return (devices.Apps ?? []).map((a) => ({ id: a.Id, name: a.Name }));
    }
    if (kind === "action") {
      return devices.Actions.map((a) => ({ id: a.Id, name: a.Name }));
    }
    if (kind === "scene") {
      return devices.Scenes.map((s) => ({ id: s.Id, name: s.Name }));
    }
    if (kind === "bluetooth") {
      return devices.Bluetooth.map((b) => ({ id: b.Id, name: shortName(b.Name) }));
    }
    if (kind === "preset") {
      if (presetMeta.targetType === "display") {
        return devices.Displays.map((d) => ({ id: d.Id, name: shortName(d.Name) }));
      }
      if (presetMeta.targetType === "app") {
        return (devices.Apps ?? []).map((a) => ({ id: a.Id, name: a.Name }));
      }
    }
    return [] as Array<{ id: string; name: string }>;
  });

  const showTargetSelect = $derived(
    kind === "audio-device" ||
      kind === "display-brightness" ||
      kind === "display-sdr" ||
      kind === "hdr" ||
      kind === "app-volume" ||
      kind === "action" ||
      kind === "scene" ||
      kind === "bluetooth" ||
      (kind === "preset" && presetMeta.targetType !== "none")
  );

  const hasOfflineSavedTarget = $derived(
    showTargetSelect && target.length > 0 && !targetChoices.some((c) => c.id === target)
  );

  const launchValidationError = $derived.by(() => {
    if (kind !== "launch") return "";
    const trimmed = target.trim();
    if (!trimmed) return "";
    return isValidLaunchTarget(trimmed)
      ? ""
      : "请输入绝对路径（如 C:\\...），或 http / https / ms-settings 链接";
  });

  const sizePresets = $derived.by(() => {
    const raw: Array<{ w: number; h: number }> = [
      { w: 1, h: 1 },
      { w: 2, h: 1 },
      { w: Math.min(4, columns), h: 1 },
      { w: Math.min(2, columns), h: 2 },
      { w: Math.min(4, columns), h: 2 },
      { w: Math.min(4, columns), h: 3 },
    ];
    if (columns > 4) {
      raw.push({ w: columns, h: 1 });
    }
    const seen = new Set<string>();
    const list: Array<{ w: number; h: number; label: string }> = [];
    for (const p of raw) {
      const w = Math.max(1, Math.min(columns, p.w));
      const h = Math.max(1, Math.min(MAX_WIDGET_HEIGHT, p.h));
      const key = `${w}x${h}`;
      if (!seen.has(key)) {
        seen.add(key);
        list.push({ w, h, label: `${w}×${h}` });
      }
    }
    return list;
  });

  function commitPatch(patch: Partial<DeckWidget>): void {
    if (!widget) return;
    formError = "";
    const err = onUpdateWidget({
      ...widget,
      ...patch,
    });
    if (err) {
      formError = err;
    }
  }

  function handleKindChange(nextKind: string): void {
    if (!widget) return;
    kind = nextKind;
    const nextMeta = getKindMeta(nextKind);
    accent = nextMeta.accent;
    target = "";
    items = [];
    iconOverride = "";
    formError = "";

    let nextCmd: PresetCommand | undefined = undefined;
    let nextVal: number | undefined = undefined;

    if (nextKind === "audio-device") {
      target = (devices.Audio.Devices.find((d) => !d.IsDefault) ?? devices.Audio.Devices[0])?.Id ?? "";
    } else if (nextKind === "display-brightness" || nextKind === "display-sdr" || nextKind === "hdr") {
      target = devices.Displays[0]?.Id ?? "";
    } else if (nextKind === "app-volume") {
      target = devices.Apps?.[0]?.Id ?? "";
    } else if (nextKind === "action") {
      target = devices.Actions[0]?.Id ?? "";
    } else if (nextKind === "scene") {
      target = devices.Scenes[0]?.Id ?? "";
    } else if (nextKind === "bluetooth") {
      target = devices.Bluetooth[0]?.Id ?? "";
    } else if (nextKind === "preset") {
      command = "audio.volume.set";
      presetValue = 50;
      nextCmd = "audio.volume.set";
      nextVal = 50;
    }

    commitPatch({
      Kind: nextKind,
      Title: "",
      Accent: accent,
      Icon: null,
      Target: target || null,
      Text: nextKind === "note" ? text : null,
      Items: null,
      Command: nextCmd ?? null,
      Value: nextVal ?? null,
    });
    title = "";
  }

  function handleTitleInput(): void {
    commitPatch({ Title: title });
  }

  function handleTargetSelectChange(nextTarget: string): void {
    target = nextTarget;
    commitPatch({ Target: nextTarget || null });
  }

  function handleLaunchTargetInput(): void {
    if (!widget) return;
    const trimmed = target.trim();
    if (trimmed && !isValidLaunchTarget(trimmed)) {
      return;
    }
    commitPatch({ Target: trimmed || null });
  }

  function handleNoteInput(): void {
    commitPatch({ Text: text });
  }

  function handlePresetCommandChange(nextCmd: string): void {
    command = nextCmd as PresetCommand;
    const pMeta = getPresetCommandMeta(nextCmd);
    let nextTarget: string | null = null;
    if (pMeta.targetType === "display") {
      nextTarget = devices.Displays[0]?.Id ?? null;
    } else if (pMeta.targetType === "app") {
      nextTarget = devices.Apps?.[0]?.Id ?? null;
    }
    target = nextTarget ?? "";
    commitPatch({ Command: command, Target: nextTarget, Value: presetValue });
  }

  function handlePresetValueChange(nextVal: number): void {
    const clamped = Math.max(0, Math.min(100, Math.round(nextVal)));
    presetValue = clamped;
    commitPatch({ Command: command, Value: clamped });
  }

  function handleIconSelect(nextIcon: string): void {
    iconOverride = nextIcon;
    commitPatch({ Icon: nextIcon || null });
  }

  function handleAccentSelect(nextAccent: string): void {
    accent = nextAccent;
    commitPatch({ Accent: nextAccent });
  }

  function handleToggleShowLabel(): void {
    showLabel = !showLabel;
    commitPatch({ ShowLabel: showLabel });
  }

  function handleToggleShowValue(): void {
    showValue = !showValue;
    commitPatch({ ShowValue: showValue });
  }

  function commitItems(nextItems: string[]): void {
    items = nextItems;
    commitPatch({
      Items: nextItems.length > 0 ? nextItems : null,
      Target: kind === "audio-cycle" ? null : widget?.Target ?? null,
    });
  }

  function addItem(id: string): void {
    if (items.includes(id) || items.length >= MAX_ITEMS) return;
    commitItems([...items, id]);
  }

  function removeItem(id: string): void {
    commitItems(items.filter((x) => x !== id));
  }

  function moveItem(index: number, delta: -1 | 1): void {
    const nextIdx = index + delta;
    if (nextIdx < 0 || nextIdx >= items.length) return;
    const copy = [...items];
    const [picked] = copy.splice(index, 1);
    copy.splice(nextIdx, 0, picked);
    commitItems(copy);
  }

  function applySizePreset(w: number, h: number): void {
    if (!widget) return;
    const nextW = Math.max(1, Math.min(columns, w));
    const nextH = Math.max(1, Math.min(MAX_WIDGET_HEIGHT, h));
    const nextX = Math.min(widget.X, Math.max(0, columns - nextW));
    const nextY = Math.min(widget.Y, Math.max(0, MAX_ROWS - nextH));
    commitPatch({ X: nextX, Y: nextY, Width: nextW, Height: nextH });
  }

  function handleResizeDelta(dw: number, dh: number): void {
    if (!widget) return;
    const nextW = Math.max(1, Math.min(columns - widget.X, widget.Width + dw));
    const nextH = Math.max(
      1,
      Math.min(MAX_WIDGET_HEIGHT, Math.min(MAX_ROWS - widget.Y, widget.Height + dh))
    );
    if (nextW === widget.Width && nextH === widget.Height) return;
    commitPatch({ Width: nextW, Height: nextH });
  }

  function handleApplyCoords(e: Event): void {
    e.preventDefault();
    if (!widget) return;
    const xStr = String(xVal ?? "").trim();
    const yStr = String(yVal ?? "").trim();
    const col = xStr === "" ? Number.NaN : Number(xStr);
    const row = yStr === "" ? Number.NaN : Number(yStr);
    if (!Number.isInteger(col) || !Number.isInteger(row)) {
      formError = "坐标请输入整数。";
      return;
    }
    commitPatch({ X: col, Y: row });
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

<aside class={["inspector", { "is-sheet-open": sheetOpen }]} aria-label="控件属性">
  <div class="inspector__head">
    <h2 class="inspector__title">控件属性</h2>
    <button
      type="button"
      class="icon-btn inspector__close"
      aria-label="关闭属性面板"
      onclick={onCloseSheet}
    >
      <Icon name="close" size="sm" />
    </button>
  </div>

  {#if !widget}
    <p class="inspector__empty">点选面板中的任意控件来调整名称、图标、目标或尺寸。</p>
  {:else}
    <div class="inspector-form">
      <!-- Kind -->
      <label class="field">
        <span class="field__label">控件类型</span>
        <select
          class="select"
          value={kind}
          onchange={(e) => handleKindChange((e.currentTarget as HTMLSelectElement).value)}
        >
          {#each kindGroups as g (g.group.key)}
            <optgroup label={g.group.label}>
              {#each g.kinds as k (k)}
                <option value={k}>{getKindMeta(k).label}</option>
              {/each}
            </optgroup>
          {/each}
        </select>
      </label>

      <!-- Title -->
      <label class="field">
        <span class="field__label">自定义标题</span>
        <input
          class="input"
          type="text"
          maxlength="60"
          placeholder="留空则自动使用简短名称"
          bind:value={title}
          oninput={handleTitleInput}
        />
      </label>

      <!-- Preset command & value -->
      {#if kind === "preset"}
        <label class="field">
          <span class="field__label">预设动作</span>
          <select
            class="select"
            value={command}
            onchange={(e) => handlePresetCommandChange((e.currentTarget as HTMLSelectElement).value)}
          >
            {#each PRESET_COMMANDS as opt (opt.command)}
              <option value={opt.command}>{opt.label}</option>
            {/each}
          </select>
        </label>

        <div class="field">
          <div class="field__row">
            <span class="field__label">目标数值</span>
            <span class="preset-num tabular">{presetValue}%</span>
          </div>
          <input
            class="range-input"
            type="range"
            min="0"
            max="100"
            step="1"
            value={presetValue}
            oninput={(e) =>
              handlePresetValueChange(Number((e.currentTarget as HTMLInputElement).value))
            }
          />
        </div>
      {/if}

      <!-- Target picker -->
      {#if showTargetSelect}
        <label class="field">
          <span class="field__label">绑定目标</span>
          <select
            class="select"
            value={target}
            onchange={(e) => handleTargetSelectChange((e.currentTarget as HTMLSelectElement).value)}
          >
            <option value="">请选择目标</option>
            {#each targetChoices as choice (choice.id)}
              <option value={choice.id}>{choice.name}</option>
            {/each}
            {#if hasOfflineSavedTarget}
              <option value={target}>已离线 / 未运行（{target}）</option>
            {/if}
          </select>
        </label>
      {/if}

      <!-- Launch target text input with inline validation -->
      {#if kind === "launch"}
        <label class="field">
          <span class="field__label">启动目标（路径或网址）</span>
          <input
            class={["input", "mono-input", { "is-invalid": Boolean(launchValidationError) }]}
            type="text"
            maxlength="2048"
            placeholder="C:\... 或 https://... 或 ms-settings:sound"
            bind:value={target}
            oninput={handleLaunchTargetInput}
          />
          {#if launchValidationError}
            <span class="field-error" role="alert">{launchValidationError}</span>
          {:else}
            <span class="field-hint">支持绝对路径、http/https 或 ms-settings 链接。</span>
          {/if}
        </label>
      {/if}

      <!-- Items multi-select with reorder -->
      {#if supportsItems}
        <div class="field">
          <div class="field__row">
            <span class="field__label">包含设备与顺序</span>
            <span class="field-count tabular">{items.length}/{MAX_ITEMS}</span>
          </div>

          {#if orderedSelectedItems.length > 0}
            <div class="ordered-list">
              {#each orderedSelectedItems as item, i (item.id)}
                <div class="ordered-row">
                  <span class={["ordered-name", { "is-offline": item.offline }]}>{item.name}</span>
                  <div class="ordered-btns">
                    <button
                      type="button"
                      class="mini-btn"
                      title="上移"
                      aria-label="上移 {item.name}"
                      disabled={i === 0}
                      onclick={() => moveItem(i, -1)}
                    >
                      <Icon name="arrow-up" size="xs" />
                    </button>
                    <button
                      type="button"
                      class="mini-btn"
                      title="下移"
                      aria-label="下移 {item.name}"
                      disabled={i === orderedSelectedItems.length - 1}
                      onclick={() => moveItem(i, 1)}
                    >
                      <Icon name="arrow-down" size="xs" />
                    </button>
                    <button
                      type="button"
                      class="mini-btn mini-btn--danger"
                      title="移除"
                      aria-label="移除 {item.name}"
                      onclick={() => removeItem(item.id)}
                    >
                      <Icon name="close" size="xs" />
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          {:else}
            <span class="field-hint">未指定时将自动包含全部在线设备。</span>
          {/if}

          {#if unselectedPoolItems.length > 0 && items.length < MAX_ITEMS}
            <div class="add-chip-list">
              {#each unselectedPoolItems as dev (dev.id)}
                <button
                  type="button"
                  class="add-chip"
                  title="添加到列表：{dev.raw}"
                  onclick={() => addItem(dev.id)}
                >
                  <Icon name="plus" size="xs" />
                  <span>{dev.name}</span>
                </button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}

      <!-- Note text -->
      {#if kind === "note"}
        <label class="field">
          <span class="field__label">文字内容</span>
          <textarea
            class="textarea"
            maxlength="500"
            bind:value={text}
            oninput={handleNoteInput}
          ></textarea>
        </label>
      {/if}

      <!-- Icon picker -->
      <div class="field">
        <div class="field__row">
          <span class="field__label">图标</span>
          <button
            type="button"
            class="link-btn"
            onclick={() => (iconPickerOpen = !iconPickerOpen)}
          >
            {iconPickerOpen ? "收起" : iconOverride ? "更改图标" : "选择图标"}
          </button>
        </div>

        {#if iconPickerOpen}
          <div class="icon-grid">
            <button
              type="button"
              class={["icon-cell", { "is-selected": iconOverride === "" }]}
              title="自动默认图标"
              aria-pressed={iconOverride === ""}
              onclick={() => handleIconSelect("")}
            >
              <span class="icon-cell__auto">自动</span>
            </button>
            {#each ICON_PICKER_OPTIONS as opt (opt.key)}
              <button
                type="button"
                class={["icon-cell", { "is-selected": iconOverride === opt.key }]}
                title={opt.label}
                aria-label={opt.label}
                aria-pressed={iconOverride === opt.key}
                onclick={() => handleIconSelect(opt.key)}
              >
                <Icon name={opt.key} size="sm" />
              </button>
            {/each}
          </div>
        {:else}
          <div class="icon-preview-row">
            <span class="icon-preview-box">
              <Icon name={iconOverride || kind} size="sm" />
            </span>
            <span class="field-hint">{iconOverride ? iconOverride : "跟随控件默认图标"}</span>
          </div>
        {/if}
      </div>

      <!-- Accent -->
      <div class="field">
        <span class="field__label">强调色</span>
        <div class="swatch-row">
          {#each ACCENT_OPTIONS as opt (opt.key)}
            <button
              type="button"
              class={["swatch", { "is-selected": accent === opt.key }]}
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

      <!-- ShowLabel / ShowValue -->
      <div class="toggle-group">
        <button
          type="button"
          class="toggle-row"
          role="switch"
          aria-checked={showLabel}
          onclick={handleToggleShowLabel}
        >
          <span>显示名称</span>
          <span class="switch" data-checked={showLabel} aria-hidden="true"></span>
        </button>

        {#if supportsShowValue}
          <button
            type="button"
            class="toggle-row"
            role="switch"
            aria-checked={showValue}
            onclick={handleToggleShowValue}
          >
            <span>显示数值</span>
            <span class="switch" data-checked={showValue} aria-hidden="true"></span>
          </button>
        {/if}
      </div>

      <!-- Size presets + fine steppers -->
      <div class="field">
        <span class="field__label">尺寸（当前 {widget.Width}×{widget.Height}）</span>
        <div class="preset-sizes">
          {#each sizePresets as p (p.label)}
            <button
              type="button"
              class={[
                "size-chip",
                { "is-active": widget.Width === p.w && widget.Height === p.h },
              ]}
              onclick={() => applySizePreset(p.w, p.h)}
            >
              {p.label}
            </button>
          {/each}
        </div>

        <div class="size-controls">
          <button
            type="button"
            class="size-btn"
            aria-label="减小宽度"
            disabled={widget.Width <= 1}
            onclick={() => handleResizeDelta(-1, 0)}
          >
            宽 −
          </button>
          <button
            type="button"
            class="size-btn"
            aria-label="增加宽度"
            disabled={widget.X + widget.Width >= columns}
            onclick={() => handleResizeDelta(1, 0)}
          >
            宽 +
          </button>
          <button
            type="button"
            class="size-btn"
            aria-label="减小高度"
            disabled={widget.Height <= 1}
            onclick={() => handleResizeDelta(0, -1)}
          >
            高 −
          </button>
          <button
            type="button"
            class="size-btn"
            aria-label="增加高度"
            disabled={widget.Height >= MAX_WIDGET_HEIGHT || widget.Y + widget.Height >= MAX_ROWS}
            onclick={() => handleResizeDelta(0, 1)}
          >
            高 +
          </button>
        </div>
      </div>

      <!-- Coordinates -->
      <details class="coord-details">
        <summary>网格坐标（列 {widget.X}，行 {widget.Y}）</summary>
        <form class="coord-form" onsubmit={handleApplyCoords}>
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
          <button type="submit" class="btn coord-apply">移动到此坐标</button>
        </form>
      </details>

      {#if formError}
        <p class="field-error" role="alert">{formError}</p>
      {/if}

      <button
        type="button"
        class="btn btn--danger remove-btn"
        onclick={() => widget && onRemoveWidget(widget.Id)}
      >
        <Icon name="trash" size="sm" />
        <span>移除控件</span>
      </button>
    </div>
  {/if}
</aside>

<style>
  .inspector {
    width: 296px;
    flex-shrink: 0;
    background: var(--bg-surface);
    border-left: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    padding: 12px 14px 16px;
    gap: 10px;
  }

  .inspector__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .inspector__title {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  .icon-btn {
    width: 30px;
    height: 30px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
  }

  .icon-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .inspector__close {
    display: none;
  }

  .inspector__empty {
    margin: 0;
    font-size: var(--type-caption);
    color: var(--text-muted);
    line-height: 1.5;
  }

  .inspector-form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .field__row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .field-hint {
    font-size: 11px;
    color: var(--text-muted);
    line-height: 1.4;
  }

  .field-count {
    font-size: 11px;
    color: var(--text-muted);
  }

  .field-error {
    margin: 0;
    font-size: 11px;
    color: var(--danger);
    line-height: 1.4;
  }

  .mono-input {
    font-family: var(--font-mono);
    font-size: var(--type-caption);
  }

  .input.is-invalid {
    border-color: var(--danger);
  }

  .preset-num {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .range-input {
    width: 100%;
    accent-color: var(--accent-solid);
  }

  .link-btn {
    font-size: 11px;
    font-weight: 500;
    color: var(--accent);
    padding: 2px 4px;
    border-radius: 4px;
  }

  .link-btn:hover {
    background: var(--accent-tint);
  }

  .icon-preview-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .icon-preview-box {
    width: 30px;
    height: 30px;
    border-radius: 6px;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-primary);
  }

  .icon-grid {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: 4px;
    padding: 6px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
  }

  .icon-cell {
    height: 32px;
    border-radius: 5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
    background: transparent;
    transition:
      background-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap);
  }

  .icon-cell:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .icon-cell.is-selected {
    background: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  .icon-cell__auto {
    font-size: 10px;
    font-weight: 600;
  }

  .ordered-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .ordered-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 5px 6px 5px 9px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
  }

  .ordered-name {
    font-size: var(--type-caption);
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }

  .ordered-name.is-offline {
    color: var(--text-muted);
  }

  .ordered-btns {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .mini-btn {
    width: 24px;
    height: 24px;
    border-radius: 4px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
  }

  .mini-btn:hover:not(:disabled) {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .mini-btn--danger:hover:not(:disabled) {
    background: var(--danger-tint);
    color: var(--danger);
  }

  .mini-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }

  .add-chip-list {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 2px;
  }

  .add-chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 26px;
    padding: 0 8px;
    border-radius: 5px;
    border: 1px dashed var(--border-strong);
    background: transparent;
    font-size: 11px;
    color: var(--text-secondary);
    max-width: 100%;
  }

  .add-chip:hover {
    border-color: var(--accent);
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .add-chip span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .swatch-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .swatch {
    width: 36px;
    height: 36px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-inset);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .swatch__dot {
    width: 16px;
    height: 16px;
    border-radius: 50%;
  }

  .swatch.is-selected {
    border-color: var(--text-primary);
    box-shadow: 0 0 0 1px var(--text-primary);
  }

  .toggle-group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .toggle-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 7px 10px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-primary);
  }

  .preset-sizes {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .size-chip {
    height: 28px;
    padding: 0 9px;
    border-radius: 5px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-inset);
    color: var(--text-secondary);
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-size: 12px;
  }

  .size-chip:hover {
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .size-chip.is-active {
    background: var(--accent-solid);
    border-color: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  .size-controls {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 5px;
  }

  .size-btn {
    height: 32px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-raised);
    color: var(--text-primary);
    font-size: 11px;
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
    opacity: 0.35;
    cursor: not-allowed;
  }

  .coord-details {
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    padding: 7px 9px;
  }

  .coord-details summary {
    cursor: pointer;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-secondary);
    list-style: none;
  }

  .coord-form {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: 8px;
  }

  .coord-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .coord-apply {
    min-height: 32px;
    font-size: var(--type-caption);
  }

  .remove-btn {
    width: 100%;
    margin-top: 2px;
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
      max-height: 76vh;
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
