<script lang="ts">
  import type { DeckPage, DeckWidget, DeviceState, PresetCommand } from "$lib/api/types";
  import {
    ACCENT_OPTIONS,
    accentCssVar,
    DECK_KINDS,
    getKindLabel,
    getKindMeta,
    getPresetCommandMeta,
    isValidLaunchTarget,
    kindAccent,
    launchTargetShortName,
    MAX_ITEMS,
    MAX_ROWS,
    MAX_WIDGET_HEIGHT,
    PALETTE_GROUPS,
    PRESET_COMMANDS,
    shortName,
  } from "$lib/deck/rules";
  import {
    presetTargetSpec,
    resolveTargetChoices,
    targetSpec,
  } from "$lib/deck/targets";
  import type { ApplyOptions } from "$lib/deck/session.svelte";
  import { displayPageName, isSystemWidgetTitle, t } from "$lib/i18n/index.svelte";
  import { ICON_PICKER_OPTIONS } from "$lib/icons/catalog";
  import Icon from "$lib/icons/Icon.svelte";
  import { pickLaunchTarget, type InstalledApp, type PickerTab } from "$lib/api/launcher";
  import { systemTargetInfo } from "$lib/launcher/system-targets";
  import AppIcon from "$lib/components/launcher/AppIcon.svelte";
  import LaunchPicker from "$lib/components/launcher/LaunchPicker.svelte";

  interface Props {
    widget: DeckWidget | null;
    columns: number;
    devices: DeviceState;
    pages?: DeckPage[];
    currentPageId?: string;
    homePageId?: string;
    flyoutPageId?: string | null;
    editing?: boolean;
    docked?: boolean;
    sheetOpen: boolean;
    onCloseSheet: () => void;
    onUpdateWidget: (next: DeckWidget, opts?: ApplyOptions) => string | null;
    onMoveToPage?: (targetPageId: string) => void;
    onRemoveWidget: (id: string) => void;
  }

  let {
    widget,
    columns,
    devices,
    pages = [],
    currentPageId = "",
    homePageId = "",
    flyoutPageId = null,
    editing = false,
    docked = false,
    sheetOpen,
    onCloseSheet,
    onUpdateWidget,
    onMoveToPage,
    onRemoveWidget,
  }: Props = $props();

  let title = $state("");
  let kind = $state("note");
  let target = $state("");
  let text = $state("");
  let accent = $state("auto");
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
  let appPickerOpen = $state(false);
  let pickerTab = $state<PickerTab | null>(null);
  let manualLaunchOpen = $state(false);
  let pickingPath = $state(false);

  let syncedWidgetId = "";
  let lastSynced = {
    title: "",
    kind: "note",
    target: "",
    text: "",
    accent: "auto",
    icon: "",
    showLabel: true,
    showValue: true,
    command: "audio.volume.set" as PresetCommand,
    presetValue: 50,
    itemsKey: "",
  };

  function resolveWidgetItems(w: DeckWidget): string[] {
    if (Array.isArray(w.Items) && w.Items.length > 0) {
      return [...w.Items];
    }
    if (w.Kind === "audio-cycle" && w.Target) {
      return w.Target.split("|").filter(Boolean);
    }
    return [];
  }

  // Re-sync local inputs when switching widgets or when Undo/Redo/Rollback changes them.
  $effect(() => {
    if (!widget) {
      syncedWidgetId = "";
      formError = "";
      return;
    }

    xVal = widget.X;
    yVal = widget.Y;

    const nextTitle = isSystemWidgetTitle(widget.Title) ? "" : widget.Title;
    const nextKind = widget.Kind;
    const nextTarget = widget.Target ?? "";
    const nextText = widget.Text ?? "";
    const nextAccent = widget.Accent || "auto";
    const nextIcon = widget.Icon ?? "";
    const nextShowLabel = widget.ShowLabel !== false;
    const nextShowValue = widget.ShowValue !== false;
    const nextCommand = getPresetCommandMeta(widget.Command).command as PresetCommand;
    const nextPresetValue =
      widget.Value !== undefined && widget.Value !== null && Number.isFinite(widget.Value)
        ? Math.max(0, Math.min(100, Math.round(widget.Value)))
        : 50;
    const nextItems = resolveWidgetItems(widget);
    const nextItemsKey = JSON.stringify(nextItems);

    if (widget.Id !== syncedWidgetId) {
      syncedWidgetId = widget.Id;
      title = nextTitle;
      kind = nextKind;
      target = nextTarget;
      text = nextText;
      accent = nextAccent;
      iconOverride = nextIcon;
      showLabel = nextShowLabel;
      showValue = nextShowValue;
      command = nextCommand;
      presetValue = nextPresetValue;
      items = nextItems;
      formError = "";
      iconPickerOpen = false;
      appPickerOpen = false;
      // URLs and settings pages can only be typed, so show the text field for them.
      manualLaunchOpen = /^(https?|ms-settings):/i.test(nextTarget);
    } else {
      if (nextTitle !== lastSynced.title) title = nextTitle;
      if (nextKind !== lastSynced.kind) kind = nextKind;
      if (nextTarget !== lastSynced.target) target = nextTarget;
      if (nextText !== lastSynced.text) text = nextText;
      if (nextAccent !== lastSynced.accent) accent = nextAccent;
      if (nextIcon !== lastSynced.icon) iconOverride = nextIcon;
      if (nextShowLabel !== lastSynced.showLabel) showLabel = nextShowLabel;
      if (nextShowValue !== lastSynced.showValue) showValue = nextShowValue;
      if (nextCommand !== lastSynced.command) command = nextCommand;
      if (nextPresetValue !== lastSynced.presetValue) presetValue = nextPresetValue;
      if (nextItemsKey !== lastSynced.itemsKey) items = nextItems;
    }

    lastSynced = {
      title: nextTitle,
      kind: nextKind,
      target: nextTarget,
      text: nextText,
      accent: nextAccent,
      icon: nextIcon,
      showLabel: nextShowLabel,
      showValue: nextShowValue,
      command: nextCommand,
      presetValue: nextPresetValue,
      itemsKey: nextItemsKey,
    };
  });

  const kindGroups = $derived(
    PALETTE_GROUPS.map((g) => ({
      group: g,
      kinds: DECK_KINDS.filter((k) => getKindMeta(k).group === g.key),
    }))
  );

  const meta = $derived(getKindMeta(kind));
  const resolvedAutoAccent = $derived(kindAccent(kind));
  const autoAccentLabel = $derived(t(`accents.${resolvedAutoAccent}`));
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
        name: found ? found.name : t("inspector.offlineDevice"),
        offline: !found,
      };
    })
  );

  const unselectedPoolItems = $derived(
    availableItemPool.filter((d) => !items.includes(d.id))
  );

  const targetResolution = $derived(resolveTargetChoices(kind, devices, command));
  const targetChoices = $derived(targetResolution.candidates);
  const showTargetSelect = $derived(targetResolution.supportsTarget);

  const otherPages = $derived(pages.filter((p) => p.Id !== currentPageId));

  function formatMovePageLabel(page: DeckPage): string {
    const label = displayPageName(page.Name);
    const isHome = page.Id === homePageId;
    const isFlyout = Boolean(flyoutPageId && page.Id === flyoutPageId);
    if (isHome && isFlyout) return t("header.homeTraySuffix", { name: label });
    if (isHome) return t("header.homeSuffix", { name: label });
    if (isFlyout) return t("header.traySuffix", { name: label });
    return label;
  }

  const hasOfflineSavedTarget = $derived(
    showTargetSelect && target.length > 0 && !targetChoices.some((c) => c.id === target)
  );

  const launchValidationError = $derived.by(() => {
    if (kind !== "launch") return "";
    const trimmed = target.trim();
    if (!trimmed) return manualLaunchOpen ? t("inspector.launchTargetInvalid") : "";
    return isValidLaunchTarget(trimmed)
      ? ""
      : t("inspector.launchTargetInvalid");
  });

  const selectedIconOption = $derived(
    iconOverride ? ICON_PICKER_OPTIONS.find((opt) => opt.key === iconOverride) ?? null : null
  );

  const sizePresets = $derived.by(() => {
    const sW = 1;
    const sH = 1;
    const mW = Math.max(1, Math.min(2, columns));
    const mH = 1;
    const lW = columns > 2 ? Math.min(4, columns) : mW;
    const lH = columns > 2 ? 1 : 2;
    return [
      { key: "S", label: t("addFlow.sizeSmall"), w: sW, h: sH, dim: `${sW}×${sH}` },
      { key: "M", label: t("addFlow.sizeMedium"), w: mW, h: mH, dim: `${mW}×${mH}` },
      { key: "L", label: t("addFlow.sizeLarge"), w: lW, h: lH, dim: `${lW}×${lH}` },
    ];
  });

  function commitPatch(patch: Partial<DeckWidget>, opts?: ApplyOptions): void {
    if (!widget) return;
    formError = "";
    const err = onUpdateWidget(
      {
        ...widget,
        ...patch,
      },
      opts
    );
    if (err) {
      formError = err;
    }
  }

  function handleKindChange(nextKind: string): void {
    if (!widget) return;
    kind = nextKind;
    accent = "auto";
    target = "";
    items = [];
    iconOverride = "";
    formError = "";

    let nextCmd: PresetCommand | undefined = undefined;
    let nextVal: number | undefined = undefined;

    const spec = targetSpec(nextKind, devices);
    if (spec.mode === "list") {
      target = spec.candidates.length === 1 ? spec.candidates[0].id : "";
    } else if (spec.mode === "launch") {
      target = "ms-settings:sound";
      manualLaunchOpen = true;
    } else if (spec.mode === "preset") {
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
    if (!widget) return;
    lastSynced.title = isSystemWidgetTitle(title) ? "" : title;
    commitPatch(
      { Title: title },
      { coalesceKey: `widget:${widget.Id}:title`, coalesceMs: 400 }
    );
  }

  function handleTargetSelectChange(nextTarget: string): void {
    target = nextTarget;
    commitPatch({ Target: nextTarget || null });
  }

  function handleLaunchTargetInput(): void {
    if (!widget) return;
    const trimmed = target.trim();
    if (!isValidLaunchTarget(trimmed)) {
      return;
    }
    lastSynced.target = trimmed;
    commitPatch(
      { Target: trimmed },
      { coalesceKey: `widget:${widget.Id}:launch`, coalesceMs: 400 }
    );
  }

  function openPicker(tab: PickerTab): void {
    // Reopen on the tab matching the current target unless a specific one was asked for.
    const info = systemTargetInfo(target);
    pickerTab = tab === "settings" && info ? null : tab;
    appPickerOpen = true;
  }

  function handleAppPick(app: InstalledApp): void {
    appPickerOpen = false;
    target = app.Target;
    // Settings pages and tools get a localized automatic name; apps keep their own.
    title = systemTargetInfo(app.Target) ? "" : app.Name.slice(0, 60);
    commitPatch({ Target: app.Target, Title: title });
  }

  async function handlePickPath(folder: boolean): Promise<void> {
    if (pickingPath) return;
    pickingPath = true;
    formError = "";
    try {
      const path = await pickLaunchTarget(
        folder,
        folder ? t("launcher.pickFolderTitle") : t("launcher.pickFileTitle")
      );
      if (!path) return;
      target = path;
      // A new file or folder takes its own name instead of the previous app's.
      title = "";
      commitPatch({ Target: path, Title: "" });
    } catch (err) {
      formError = err instanceof Error ? err.message : String(err);
    } finally {
      pickingPath = false;
    }
  }

  function handleNoteInput(): void {
    if (!widget) return;
    lastSynced.text = text;
    commitPatch(
      { Text: text },
      { coalesceKey: `widget:${widget.Id}:note`, coalesceMs: 400 }
    );
  }

  function handlePresetCommandChange(nextCmd: string): void {
    command = nextCmd as PresetCommand;
    const pSpec = presetTargetSpec(nextCmd, devices);
    const nextTarget =
      pSpec.needsTarget && pSpec.candidates.length === 1 ? pSpec.candidates[0].id : null;
    target = nextTarget ?? "";
    commitPatch({ Command: command, Target: nextTarget, Value: presetValue });
  }

  function handlePresetValueChange(nextVal: number): void {
    if (!widget) return;
    const clamped = Math.max(0, Math.min(100, Math.round(nextVal)));
    presetValue = clamped;
    lastSynced.presetValue = clamped;
    commitPatch(
      { Command: command, Value: clamped },
      { coalesceKey: `widget:${widget.Id}:presetValue`, coalesceMs: 400 }
    );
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
      formError = t("inspector.coordsIntError");
      return;
    }
    commitPatch({ X: col, Y: row });
  }
</script>

{#if sheetOpen}
  {#if !docked && !editing}
    <button
      type="button"
      class="inspector-backdrop"
      aria-label={t("inspector.closeAria")}
      onclick={onCloseSheet}
    ></button>
  {/if}

  <aside
    class={[
      "inspector",
      {
        "is-docked": docked,
        "is-bottom-sheet": !docked && editing,
      },
    ]}
    aria-label={t("inspector.title")}
  >
    <div class="inspector__head">
      <h2 class="inspector__title">{t("inspector.title")}</h2>
      <button
        type="button"
        class="icon-btn"
        aria-label={t("inspector.closeAria")}
        onclick={onCloseSheet}
      >
        <Icon name="close" size="sm" />
      </button>
    </div>

  {#if !widget}
    <p class="inspector__empty">{t("inspector.empty")}</p>
  {:else}
    <div class="inspector-form">
      <!-- Kind -->
      <label class="field">
        <span class="field__label">{t("inspector.kind")}</span>
        <select
          class="select"
          value={kind}
          onchange={(e) => handleKindChange((e.currentTarget as HTMLSelectElement).value)}
        >
          {#each kindGroups as g (g.group.key)}
            <optgroup label={t(g.group.labelKey)}>
              {#each g.kinds as k (k)}
                <option value={k}>{getKindLabel(k)}</option>
              {/each}
            </optgroup>
          {/each}
        </select>
      </label>

      <!-- Title -->
      <label class="field">
        <span class="field__label">{t("inspector.customTitle")}</span>
        <input
          class="input"
          type="text"
          maxlength="60"
          placeholder={t("inspector.customTitlePlaceholder")}
          bind:value={title}
          oninput={handleTitleInput}
        />
      </label>

      <!-- Preset command & value -->
      {#if kind === "preset"}
        <label class="field">
          <span class="field__label">{t("inspector.presetAction")}</span>
          <select
            class="select"
            value={command}
            onchange={(e) => handlePresetCommandChange((e.currentTarget as HTMLSelectElement).value)}
          >
            {#each PRESET_COMMANDS as opt (opt.command)}
              <option value={opt.command}>{t(opt.labelKey)}</option>
            {/each}
          </select>
        </label>

        <div class="field">
          <div class="field__row">
            <span class="field__label">{t("inspector.targetValue")}</span>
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
          <span class="field__label">{t("inspector.target")}</span>
          <select
            class="select"
            value={target}
            onchange={(e) => handleTargetSelectChange((e.currentTarget as HTMLSelectElement).value)}
          >
            <option value="">{t("inspector.selectTarget")}</option>
            {#each targetChoices as choice (choice.id)}
              <option value={choice.id}>{choice.name}</option>
            {/each}
            {#if hasOfflineSavedTarget}
              <option value={target}>{t("inspector.offlineSavedTarget", { target })}</option>
            {/if}
          </select>
        </label>
      {/if}

      <!-- Launch target: installed app, file or folder; manual entry for URLs -->
      {#if kind === "launch"}
        <div class="field">
          <span class="field__label">{t("inspector.launchTarget")}</span>
          <div class={["launch-card", { "is-empty": !target }]}>
            <span class="launch-card__icon">
              {#if /^ms-settings:/i.test(target)}
                <Icon name={systemTargetInfo(target)?.icon ?? "settings"} size="md" />
              {:else}
                <AppIcon {target} size={32} fallback={target ? "launch" : "plus"} />
              {/if}
            </span>
            <span class="launch-card__text">
              <span class="launch-card__name">
                {target ? title.trim() || launchTargetShortName(target) : t("launcher.notSet")}
              </span>
              {#if target}
                <span class="launch-card__path" title={target}>{target}</span>
              {/if}
            </span>
          </div>
          <div class="launch-actions">
            <button
              type="button"
              class="btn btn--primary launch-actions__main"
              onclick={() => openPicker("apps")}
            >
              <Icon name="gamepad" size="sm" />
              <span>{t("launcher.chooseApp")}</span>
            </button>
            <button
              type="button"
              class="btn launch-actions__main"
              onclick={() => openPicker("settings")}
            >
              <Icon name="settings" size="sm" />
              <span>{t("launcher.chooseSystem")}</span>
            </button>
            <button
              type="button"
              class="btn"
              disabled={pickingPath}
              onclick={() => void handlePickPath(false)}
            >
              <Icon name="note" size="sm" />
              <span>{t("launcher.chooseFile")}</span>
            </button>
            <button
              type="button"
              class="btn"
              disabled={pickingPath}
              onclick={() => void handlePickPath(true)}
            >
              <Icon name="folder" size="sm" />
              <span>{t("launcher.chooseFolder")}</span>
            </button>
          </div>
          <button
            type="button"
            class="link-btn launch-manual-toggle"
            aria-expanded={manualLaunchOpen}
            onclick={() => (manualLaunchOpen = !manualLaunchOpen)}
          >
            {manualLaunchOpen ? t("inspector.collapse") : t("launcher.manualEntry")}
          </button>
          {#if manualLaunchOpen}
            <input
              class={["input", "mono-input", { "is-invalid": Boolean(launchValidationError) }]}
              type="text"
              maxlength="2048"
              aria-label={t("launcher.manualEntry")}
              placeholder={t("inspector.launchTargetPlaceholder")}
              bind:value={target}
              oninput={handleLaunchTargetInput}
            />
            {#if launchValidationError}
              <span class="field-error" role="alert">{launchValidationError}</span>
            {:else}
              <span class="field-hint">{t("inspector.launchTargetHint")}</span>
            {/if}
          {/if}
        </div>
      {/if}

      <!-- Items multi-select with reorder -->
      {#if supportsItems}
        <div class="field">
          <div class="field__row">
            <span class="field__label">{t("inspector.itemsLabel")}</span>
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
                      title={t("common.moveUp")}
                      aria-label={t("inspector.moveUpNamed", { name: item.name })}
                      disabled={i === 0}
                      onclick={() => moveItem(i, -1)}
                    >
                      <Icon name="arrow-up" size="xs" />
                    </button>
                    <button
                      type="button"
                      class="mini-btn"
                      title={t("common.moveDown")}
                      aria-label={t("inspector.moveDownNamed", { name: item.name })}
                      disabled={i === orderedSelectedItems.length - 1}
                      onclick={() => moveItem(i, 1)}
                    >
                      <Icon name="arrow-down" size="xs" />
                    </button>
                    <button
                      type="button"
                      class="mini-btn mini-btn--danger"
                      title={t("common.remove")}
                      aria-label={t("inspector.removeNamed", { name: item.name })}
                      onclick={() => removeItem(item.id)}
                    >
                      <Icon name="close" size="xs" />
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          {:else}
            <span class="field-hint">{t("inspector.itemsEmptyHint")}</span>
          {/if}

          {#if unselectedPoolItems.length > 0 && items.length < MAX_ITEMS}
            <div class="add-chip-list">
              {#each unselectedPoolItems as dev (dev.id)}
                <button
                  type="button"
                  class="add-chip"
                  title={t("inspector.addItemTitle", { name: dev.raw })}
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
          <span class="field__label">{t("inspector.noteText")}</span>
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
          <span class="field__label">{t("inspector.icon")}</span>
          <button
            type="button"
            class="link-btn"
            onclick={() => (iconPickerOpen = !iconPickerOpen)}
          >
            {iconPickerOpen
              ? t("inspector.collapse")
              : iconOverride
                ? t("inspector.changeIcon")
                : t("inspector.chooseIcon")}
          </button>
        </div>

        {#if iconPickerOpen}
          <div class="icon-grid">
            <button
              type="button"
              class={["icon-cell", { "is-selected": iconOverride === "" }]}
              title={t("inspector.autoIconTitle")}
              aria-pressed={iconOverride === ""}
              onclick={() => handleIconSelect("")}
            >
              <span class="icon-cell__auto">{t("common.auto")}</span>
            </button>
            {#each ICON_PICKER_OPTIONS as opt (opt.key)}
              <button
                type="button"
                class={["icon-cell", { "is-selected": iconOverride === opt.key }]}
                title={t(opt.labelKey)}
                aria-label={t(opt.labelKey)}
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
            <span class="field-hint">
              {selectedIconOption
                ? t(selectedIconOption.labelKey)
                : iconOverride || t("inspector.autoIconHint")}
            </span>
          </div>
        {/if}
      </div>

      <!-- Accent -->
      <div class="field">
        <span class="field__label">{t("inspector.accent")}</span>
        <div class="swatch-row">
          <button
            type="button"
            class={["swatch-auto", { "is-selected": accent === "auto" }]}
            title={t("inspector.autoAccentTitle", { color: autoAccentLabel })}
            aria-label={t("inspector.autoAccentTitle", { color: autoAccentLabel })}
            aria-pressed={accent === "auto"}
            onclick={() => handleAccentSelect("auto")}
          >
            <span
              class={[
                "swatch__dot",
                "swatch__dot--sm",
                { "is-neutral": resolvedAutoAccent === "neutral" },
              ]}
              style="background: {accentCssVar(resolvedAutoAccent)}"
              aria-hidden="true"
            ></span>
            <span>{t("accents.auto")}</span>
          </button>

          {#each ACCENT_OPTIONS as opt (opt.key)}
            <button
              type="button"
              class={["swatch", { "is-selected": accent === opt.key }]}
              title={t(opt.labelKey)}
              aria-label={t(opt.labelKey)}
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
          <span>{t("inspector.showLabel")}</span>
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
            <span>{t("inspector.showValue")}</span>
            <span class="switch" data-checked={showValue} aria-hidden="true"></span>
          </button>
        {/if}
      </div>

      <!-- Size chips (S/M/L) + fine steppers -->
      <div class="field">
        <span class="field__label">
          {t("inspector.sizeLabel", { w: widget.Width, h: widget.Height })}
        </span>
        <div class="preset-sizes">
          {#each sizePresets as p (p.key)}
            <button
              type="button"
              class={[
                "size-chip",
                { "is-active": widget.Width === p.w && widget.Height === p.h },
              ]}
              aria-pressed={widget.Width === p.w && widget.Height === p.h}
              onclick={() => applySizePreset(p.w, p.h)}
            >
              <span class="size-chip__label">{p.label}</span>
              <span class="size-chip__dim tabular">{p.dim}</span>
            </button>
          {/each}
        </div>

        <div class="size-controls">
          <button
            type="button"
            class="size-btn"
            aria-label={t("inspector.shrinkWidth")}
            disabled={widget.Width <= 1}
            onclick={() => handleResizeDelta(-1, 0)}
          >
            {t("inspector.widthMinus")}
          </button>
          <button
            type="button"
            class="size-btn"
            aria-label={t("inspector.growWidth")}
            disabled={widget.X + widget.Width >= columns}
            onclick={() => handleResizeDelta(1, 0)}
          >
            {t("inspector.widthPlus")}
          </button>
          <button
            type="button"
            class="size-btn"
            aria-label={t("inspector.shrinkHeight")}
            disabled={widget.Height <= 1}
            onclick={() => handleResizeDelta(0, -1)}
          >
            {t("inspector.heightMinus")}
          </button>
          <button
            type="button"
            class="size-btn"
            aria-label={t("inspector.growHeight")}
            disabled={widget.Height >= MAX_WIDGET_HEIGHT || widget.Y + widget.Height >= MAX_ROWS}
            onclick={() => handleResizeDelta(0, 1)}
          >
            {t("inspector.heightPlus")}
          </button>
        </div>
      </div>

      <!-- Move to page -->
      {#if otherPages.length > 0 && onMoveToPage}
        <label class="field">
          <span class="field__label">{t("addFlow.moveToPage")}</span>
          <select
            class="select"
            value=""
            onchange={(e) => {
              const sel = e.currentTarget as HTMLSelectElement;
              const destId = sel.value;
              sel.value = "";
              if (destId) onMoveToPage(destId);
            }}
          >
            <option value="">{t("addFlow.moveToPagePlaceholder")}</option>
            {#each otherPages as p (p.Id)}
              <option value={p.Id}>{formatMovePageLabel(p)}</option>
            {/each}
          </select>
        </label>
      {/if}

      <!-- Advanced (collapsed by default): grid coordinates -->
      <details class="coord-details">
        <summary class="coord-summary">
          <span>{t("addFlow.advanced")}</span>
          <span class="coord-summary__pos tabular">({widget.X}, {widget.Y})</span>
        </summary>
        <form class="coord-form" onsubmit={handleApplyCoords}>
          <span class="field-hint">{t("inspector.gridCoords", { x: widget.X, y: widget.Y })}</span>
          <div class="coord-grid">
            <label class="field">
              <span class="field__label">{t("inspector.colX")}</span>
              <input
                class="input"
                type="number"
                min="0"
                max={Math.max(0, columns - widget.Width)}
                bind:value={xVal}
              />
            </label>
            <label class="field">
              <span class="field__label">{t("inspector.rowY")}</span>
              <input
                class="input"
                type="number"
                min="0"
                max={Math.max(0, MAX_ROWS - widget.Height)}
                bind:value={yVal}
              />
            </label>
          </div>
          <button type="submit" class="btn coord-apply">{t("inspector.moveToCoords")}</button>
        </form>
      </details>

      {#if formError}
        <p class="field-error" role="alert">{formError}</p>
      {/if}

      <button
        type="button"
        class="btn btn--danger remove-btn"
        onclick={() => {
          if (!widget) return;
          onRemoveWidget(widget.Id);
        }}
      >
        <Icon name="trash" size="sm" />
        <span>{t("inspector.removeControl")}</span>
      </button>
    </div>
  {/if}
  </aside>
{/if}

{#if appPickerOpen && kind === "launch"}
  <LaunchPicker
    current={target}
    initialTab={pickerTab}
    onPick={handleAppPick}
    onClose={() => (appPickerOpen = false)}
  />
{/if}

<style>
  .inspector-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.36);
    z-index: 40;
    cursor: default;
  }

  .inspector {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    width: min(328px, 100vw);
    background: var(--bg-surface);
    border-left: 1px solid var(--border-strong);
    box-shadow: var(--elev-float);
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    padding: 12px 14px 18px;
    gap: 10px;
    z-index: 45;
    animation: inspectorSlideIn var(--dur-panel) var(--ease-panel);
  }

  .inspector.is-docked {
    position: relative;
    top: auto;
    right: auto;
    bottom: auto;
    width: 312px;
    flex-shrink: 0;
    height: 100%;
    border-left: 1px solid var(--border-subtle);
    box-shadow: none;
    z-index: 5;
    animation: none;
  }

  .inspector.is-bottom-sheet {
    top: auto;
    left: 0;
    right: 0;
    bottom: 0;
    width: 100%;
    max-height: 52vh;
    border-left: none;
    border-top: 1px solid var(--border-strong);
    border-radius: var(--radius-panel) var(--radius-panel) 0 0;
    box-shadow: 0 -10px 28px rgba(0, 0, 0, 0.36);
    animation: inspectorSlideUp var(--dur-panel) var(--ease-panel);
  }

  @keyframes inspectorSlideUp {
    from {
      opacity: 0;
      transform: translateY(18px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @keyframes inspectorSlideIn {
    from {
      opacity: 0;
      transform: translateX(18px);
    }
    to {
      opacity: 1;
      transform: translateX(0);
    }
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

  .launch-card {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    border-radius: 8px;
    min-width: 0;
  }

  .launch-card.is-empty {
    border-style: dashed;
    color: var(--text-muted);
  }

  .launch-card__icon {
    width: 40px;
    height: 40px;
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 8px;
    background: var(--bg-raised);
    color: var(--violet);
  }

  .launch-card__text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .launch-card__name {
    font-size: var(--type-body);
    font-weight: 600;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .launch-card.is-empty .launch-card__name {
    font-weight: 500;
    color: var(--text-muted);
  }

  .launch-card__path {
    font-family: var(--font-mono);
    font-size: var(--type-micro);
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .launch-actions {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }

  .launch-actions .btn {
    gap: 6px;
    min-height: 36px;
  }

  .launch-actions__main {
    grid-column: 1 / -1;
  }

  .launch-manual-toggle {
    align-self: flex-start;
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
    flex-wrap: wrap;
    gap: 6px;
  }

  .swatch-auto {
    height: 36px;
    padding: 0 10px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-nested);
    color: var(--text-secondary);
    font-size: var(--type-caption);
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    white-space: nowrap;
    transition:
      border-color var(--dur-state) var(--ease-snap),
      color var(--dur-state) var(--ease-snap),
      background-color var(--dur-state) var(--ease-snap);
  }

  .swatch-auto:hover {
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .swatch-auto.is-selected {
    border-color: var(--text-primary);
    box-shadow: 0 0 0 1px var(--text-primary);
    color: var(--text-primary);
  }

  .swatch {
    width: 36px;
    height: 36px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-nested);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .swatch:hover {
    border-color: var(--border-strong);
  }

  .swatch__dot {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .swatch__dot--sm {
    width: 10px;
    height: 10px;
  }

  .swatch__dot--sm.is-neutral {
    opacity: 0.65;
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
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }

  .size-chip {
    min-height: var(--touch-min);
    padding: 4px 8px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-subtle);
    background: var(--bg-nested);
    color: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    transition:
      border-color var(--dur-snap) var(--ease-snap),
      background-color var(--dur-snap) var(--ease-snap),
      color var(--dur-snap) var(--ease-snap);
  }

  .size-chip__label {
    font-size: var(--type-body);
    font-weight: 600;
  }

  .size-chip__dim {
    font-size: 11px;
    opacity: 0.78;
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
    min-height: 36px;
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
    background: var(--bg-nested);
    padding: 8px 10px;
  }

  .coord-summary {
    cursor: pointer;
    min-height: 24px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-secondary);
    list-style: none;
  }

  .coord-summary::-webkit-details-marker {
    display: none;
  }

  .coord-summary__pos {
    font-size: 11px;
    color: var(--text-muted);
  }

  .coord-form {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: 10px;
  }

  .coord-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .coord-apply {
    min-height: var(--touch-min);
    font-size: var(--type-caption);
  }

  .remove-btn {
    width: 100%;
    margin-top: 2px;
  }

  @media (max-width: 859px) {
    .inspector:not(.is-docked) {
      top: auto;
      left: 0;
      right: 0;
      bottom: 0;
      width: 100%;
      max-height: 54vh;
      border-left: none;
      border-top: 1px solid var(--border-strong);
      border-radius: var(--radius-panel) var(--radius-panel) 0 0;
    }
  }
</style>
