<script lang="ts">
  import type { DeckPage, DeckWidget, DeviceState } from "$lib/api/types";
  import {
    ACCENT_OPTIONS,
    accentCssVar,
    getPresetCommandMeta,
    kindAccent,
    shortName,
  } from "$lib/deck/rules";
  import { displayPageName, t } from "$lib/i18n/index.svelte";
  import { createInlineConfirm } from "$lib/ui/confirm.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    widget: DeckWidget;
    x: number;
    y: number;
    pages: DeckPage[];
    currentPageId: string;
    devices: DeviceState;
    onEdit: () => void;
    onChangeAccent: (accent: string) => void;
    onChangeTarget: (targetId: string) => void;
    onMoveToPage: (targetPageId: string) => void;
    onRemove: () => void;
    onClose: () => void;
  }

  let {
    widget,
    x,
    y,
    pages,
    currentPageId,
    devices,
    onEdit,
    onChangeAccent,
    onChangeTarget,
    onMoveToPage,
    onRemove,
    onClose,
  }: Props = $props();

  let subPanel = $state<"none" | "target" | "move">("none");
  const removeConfirm = createInlineConfirm();

  const resolvedAuto = $derived(kindAccent(widget.Kind));
  const currentAccent = $derived(widget.Accent || "auto");
  const otherPages = $derived(pages.filter((p) => p.Id !== currentPageId));

  const targetChoices = $derived.by(() => {
    const kind = widget.Kind;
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
      const pMeta = getPresetCommandMeta(widget.Command);
      if (pMeta.targetType === "display") {
        return devices.Displays.map((d) => ({ id: d.Id, name: shortName(d.Name) }));
      }
      if (pMeta.targetType === "app") {
        return (devices.Apps ?? []).map((a) => ({ id: a.Id, name: a.Name }));
      }
    }
    return [] as Array<{ id: string; name: string }>;
  });

  const supportsTarget = $derived(
    widget.Kind === "audio-device" ||
      widget.Kind === "display-brightness" ||
      widget.Kind === "display-sdr" ||
      widget.Kind === "hdr" ||
      widget.Kind === "app-volume" ||
      widget.Kind === "action" ||
      widget.Kind === "scene" ||
      widget.Kind === "bluetooth" ||
      (widget.Kind === "preset" && getPresetCommandMeta(widget.Command).targetType !== "none")
  );

  // Clamp coordinates so the menu never clips outside the viewport.
  const posStyle = $derived.by(() => {
    const vw = typeof window !== "undefined" ? window.innerWidth : 1000;
    const vh = typeof window !== "undefined" ? window.innerHeight : 720;
    const menuW = 236;
    const menuH = 290;
    const left = Math.max(8, Math.min(x, vw - menuW - 8));
    const top = Math.max(8, Math.min(y, vh - menuH - 8));
    return `left: ${left}px; top: ${top}px;`;
  });
</script>

<button
  type="button"
  class="ctx-backdrop"
  aria-label={t("header.closeMenu")}
  onclick={onClose}
></button>

<div class="ctx-menu" style={posStyle} role="menu" aria-label={t("contextMenu.aria")}>
  <button
    type="button"
    class="ctx-item"
    role="menuitem"
    onclick={() => {
      onClose();
      onEdit();
    }}
  >
    <Icon name="edit" size="sm" />
    <span>{t("contextMenu.edit")}</span>
  </button>

  <div class="ctx-divider" role="separator"></div>

  <!-- Inline colour picker -->
  <div class="ctx-section" role="group" aria-label={t("contextMenu.color")}>
    <div class="ctx-section__label">
      <Icon name="palette" size="xs" />
      <span>{t("contextMenu.color")}</span>
    </div>
    <div class="ctx-swatches">
      <button
        type="button"
        class={["ctx-swatch-auto", { "is-selected": currentAccent === "auto" }]}
        title={t("accents.auto")}
        aria-pressed={currentAccent === "auto"}
        onclick={() => {
          onChangeAccent("auto");
          onClose();
        }}
      >
        <span
          class="ctx-dot ctx-dot--sm"
          style="background: {accentCssVar(resolvedAuto)}"
          aria-hidden="true"
        ></span>
        <span>{t("accents.auto")}</span>
      </button>

      {#each ACCENT_OPTIONS as opt (opt.key)}
        <button
          type="button"
          class={["ctx-swatch", { "is-selected": currentAccent === opt.key }]}
          title={t(opt.labelKey)}
          aria-label={t(opt.labelKey)}
          aria-pressed={currentAccent === opt.key}
          onclick={() => {
            onChangeAccent(opt.key);
            onClose();
          }}
        >
          <span class="ctx-dot" style="background: {opt.cssVar}"></span>
        </button>
      {/each}
    </div>
  </div>

  {#if supportsTarget}
    <div class="ctx-divider" role="separator"></div>

    <button
      type="button"
      class={["ctx-item", { "is-expanded": subPanel === "target" }]}
      role="menuitem"
      aria-expanded={subPanel === "target"}
      onclick={() => (subPanel = subPanel === "target" ? "none" : "target")}
    >
      <Icon name="target" size="sm" />
      <span class="ctx-item__grow">{t("contextMenu.changeTarget")}</span>
      <Icon name={subPanel === "target" ? "chevron-up" : "chevron-down"} size="xs" />
    </button>

    {#if subPanel === "target"}
      <div class="ctx-sublist">
        {#if targetChoices.length === 0}
          <div class="ctx-empty">{t("contextMenu.noTargets")}</div>
        {:else}
          {#each targetChoices as choice (choice.id)}
            <button
              type="button"
              class={["ctx-subitem", { "is-active": widget.Target === choice.id }]}
              onclick={() => {
                onChangeTarget(choice.id);
                onClose();
              }}
            >
              <span class="ctx-subitem__name">{choice.name}</span>
              {#if widget.Target === choice.id}
                <Icon name="check" size="xs" />
              {/if}
            </button>
          {/each}
        {/if}
      </div>
    {/if}
  {/if}

  {#if otherPages.length > 0}
    <button
      type="button"
      class={["ctx-item", { "is-expanded": subPanel === "move" }]}
      role="menuitem"
      aria-expanded={subPanel === "move"}
      onclick={() => (subPanel = subPanel === "move" ? "none" : "move")}
    >
      <Icon name="arrow-right" size="sm" />
      <span class="ctx-item__grow">{t("contextMenu.moveToPage")}</span>
      <Icon name={subPanel === "move" ? "chevron-up" : "chevron-down"} size="xs" />
    </button>

    {#if subPanel === "move"}
      <div class="ctx-sublist">
        {#each otherPages as p (p.Id)}
          <button
            type="button"
            class="ctx-subitem"
            onclick={() => {
              onMoveToPage(p.Id);
              onClose();
            }}
          >
            <span class="ctx-subitem__name">{displayPageName(p.Name)}</span>
          </button>
        {/each}
      </div>
    {/if}
  {/if}

  <div class="ctx-divider" role="separator"></div>

  <button
    type="button"
    class={["ctx-item", "ctx-item--danger", { "is-armed": removeConfirm.isArmed(widget.Id) }]}
    role="menuitem"
    onclick={() => {
      removeConfirm.trigger(widget.Id, () => {
        onRemove();
        onClose();
      });
    }}
  >
    <Icon name="trash" size="sm" />
    <span>
      {removeConfirm.isArmed(widget.Id)
        ? t("contextMenu.confirmRemove")
        : t("contextMenu.remove")}
    </span>
  </button>
</div>

<style>
  .ctx-backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    cursor: default;
  }

  .ctx-menu {
    position: fixed;
    width: 236px;
    max-width: calc(100vw - 16px);
    max-height: calc(100vh - 16px);
    overflow-y: auto;
    padding: 5px;
    border-radius: var(--radius-control);
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    box-shadow: var(--elev-float);
    display: flex;
    flex-direction: column;
    gap: 2px;
    z-index: 55;
  }

  .ctx-item {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 34px;
    padding: 0 9px;
    border-radius: 5px;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-primary);
    text-align: left;
    transition: background-color var(--dur-state) var(--ease-snap);
  }

  .ctx-item:hover,
  .ctx-item.is-expanded {
    background: var(--bg-hover);
  }

  .ctx-item__grow {
    flex: 1 1 auto;
    min-width: 0;
  }

  .ctx-item--danger {
    color: var(--danger);
  }

  .ctx-item--danger:hover {
    background: var(--danger-tint);
  }

  .ctx-item--danger.is-armed {
    background: var(--danger);
    color: #FFFFFF;
  }

  .ctx-divider {
    height: 1px;
    margin: 3px 6px;
    background: var(--border-subtle);
  }

  .ctx-section {
    padding: 4px 6px 5px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .ctx-section__label {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-muted);
  }

  .ctx-swatches {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .ctx-swatch-auto {
    height: 28px;
    padding: 0 8px;
    border-radius: 5px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-inset);
    color: var(--text-secondary);
    font-size: 11px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }

  .ctx-swatch-auto:hover {
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .ctx-swatch-auto.is-selected {
    border-color: var(--text-primary);
    color: var(--text-primary);
  }

  .ctx-swatch {
    width: 28px;
    height: 28px;
    border-radius: 5px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-inset);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .ctx-swatch:hover {
    border-color: var(--border-strong);
  }

  .ctx-swatch.is-selected {
    border-color: var(--text-primary);
    box-shadow: 0 0 0 1px var(--text-primary);
  }

  .ctx-dot {
    width: 13px;
    height: 13px;
    border-radius: 50%;
  }

  .ctx-dot--sm {
    width: 9px;
    height: 9px;
  }

  .ctx-sublist {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 3px 4px;
    margin: 2px 4px;
    border-radius: 5px;
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    max-height: 150px;
    overflow-y: auto;
  }

  .ctx-subitem {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    min-height: 28px;
    padding: 0 7px;
    border-radius: 4px;
    font-size: 12px;
    color: var(--text-secondary);
    text-align: left;
  }

  .ctx-subitem:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .ctx-subitem.is-active {
    color: var(--accent);
    font-weight: 600;
  }

  .ctx-subitem__name {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }

  .ctx-empty {
    padding: 6px 8px;
    font-size: 11px;
    color: var(--text-muted);
  }
</style>
