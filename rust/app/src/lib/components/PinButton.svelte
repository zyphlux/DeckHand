<script lang="ts">
  import { evaluatePinPages, type PinPageOption } from "$lib/deck/pin";
  import { displayPageName, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    kind: string;
    target: string | null;
    items?: readonly string[] | null;
    displayTitle: string;
    label?: string;
    icon?: string;
    iconOnly?: boolean;
    disabled?: boolean;
  }

  let {
    kind,
    target,
    items = null,
    displayTitle,
    label = "",
    icon = "pin",
    iconOnly = false,
    disabled = false,
  }: Props = $props();

  let open = $state(false);
  let loadingDeck = $state(false);
  let triggerEl = $state<HTMLButtonElement | null>(null);
  let popoverEl = $state<HTMLDivElement | null>(null);
  let posStyle = $state("");

  const pageOptions = $derived.by<PinPageOption[]>(() => {
    const profile = appStore.deck;
    if (!profile) return [];
    return evaluatePinPages(profile, kind, target, items);
  });

  function updatePosition(): void {
    if (!triggerEl || typeof window === "undefined") return;
    const rect = triggerEl.getBoundingClientRect();
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const popW = Math.min(268, vw - 16);
    const estH = Math.min(320, 44 + Math.max(1, pageOptions.length) * 44);

    let left = rect.left;
    if (left + popW > vw - 8) {
      left = rect.right - popW;
    }
    left = Math.max(8, Math.min(left, vw - popW - 8));

    const spaceBelow = vh - rect.bottom - 8;
    const spaceAbove = rect.top - 8;
    let top: number;
    if (spaceBelow >= estH || spaceBelow >= spaceAbove) {
      top = Math.min(rect.bottom + 6, Math.max(8, vh - estH - 8));
    } else {
      top = Math.max(8, rect.top - estH - 6);
    }

    posStyle = `left: ${Math.round(left)}px; top: ${Math.round(top)}px; width: ${Math.round(popW)}px;`;
  }

  async function togglePopover(): Promise<void> {
    if (disabled || loadingDeck) return;
    if (open) {
      closePopover(false);
      return;
    }
    if (!appStore.deck) {
      loadingDeck = true;
      await appStore.loadDeck();
      loadingDeck = false;
      if (!appStore.deck) return;
    }
    updatePosition();
    open = true;
    queueMicrotask(() => {
      updatePosition();
      const firstEnabled =
        popoverEl?.querySelector<HTMLButtonElement>(".pin-row:not([disabled])") ??
        popoverEl;
      firstEnabled?.focus();
    });
  }

  function closePopover(restoreFocus = true): void {
    open = false;
    if (restoreFocus) {
      queueMicrotask(() => triggerEl?.focus());
    }
  }

  function handleKeyDown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      closePopover(true);
    }
  }

  async function handleSelectPage(opt: PinPageOption): Promise<void> {
    if (opt.disabled) return;
    open = false;
    await appStore.pinToPage(opt.page.Id, kind, target, {
      displayTitle,
      items,
    });
  }

  $effect(() => {
    if (!open || typeof window === "undefined") return;
    const onResize = () => updatePosition();
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  });
</script>

<button
  bind:this={triggerEl}
  type="button"
  class={["btn", "btn--ghost", { "btn--icon": iconOnly, "is-open": open }]}
  title={iconOnly ? label || t("common.pinToDeck") : undefined}
  aria-label={iconOnly ? label || t("common.pinNamedToDeck", { name: displayTitle }) : undefined}
  aria-haspopup="menu"
  aria-expanded={open}
  disabled={disabled || loadingDeck}
  onclick={() => void togglePopover()}
>
  <Icon name={icon} size="sm" />
  {#if !iconOnly}
    <span>{label || t("common.pinToDeck")}</span>
  {/if}
</button>

{#if open}
  <button
    type="button"
    class="pin-backdrop"
    aria-label={t("header.closeMenu")}
    onclick={() => closePopover(false)}
  ></button>

  <div
    bind:this={popoverEl}
    class="pin-popover"
    style={posStyle}
    role="menu"
    aria-label={t("addFlow.pinPopoverTitle")}
    tabindex="-1"
    onkeydown={handleKeyDown}
  >
    <div class="pin-popover__head">{t("addFlow.pinPopoverTitle")}</div>

    <div class="pin-popover__list">
      {#each pageOptions as opt (opt.page.Id)}
        <button
          type="button"
          class={[
            "pin-row",
            {
              "is-present": opt.status === "present",
              "is-full": opt.status === "full",
            },
          ]}
          role="menuitem"
          disabled={opt.disabled}
          onclick={() => void handleSelectPage(opt)}
        >
          <span class="pin-row__main">
            {#if opt.isHome}
              <span class="pin-badge pin-badge--home" title={t("pageSettings.homeBadge")}>
                <Icon name="home" size="xs" />
              </span>
            {/if}
            <span class="pin-row__name">{displayPageName(opt.page.Name)}</span>
            {#if opt.isFlyout}
              <span class="tag tag--violet pin-tray-tag">
                <Icon name="flyout" size="xs" />
                <span>{t("pageSettings.flyoutBadge")}</span>
              </span>
            {/if}
          </span>

          {#if opt.status === "present"}
            <span class="pin-status pin-status--present">
              <Icon name="check" size="xs" />
              <span>{t("addFlow.alreadyOnPage")}</span>
            </span>
          {:else if opt.status === "full"}
            <span class="pin-status pin-status--full">{t("addFlow.pageFull")}</span>
          {/if}
        </button>
      {/each}
    </div>
  </div>
{/if}

<style>
  .is-open {
    background: var(--bg-hover);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .pin-backdrop {
    position: fixed;
    inset: 0;
    z-index: 64;
    cursor: default;
  }

  .pin-popover {
    position: fixed;
    z-index: 65;
    max-height: min(320px, calc(100vh - 16px));
    display: flex;
    flex-direction: column;
    padding: 6px;
    border-radius: var(--radius-control);
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    box-shadow: var(--elev-float);
    outline: none;
    animation: pinPopIn var(--dur-snap) var(--ease-panel);
  }

  @keyframes pinPopIn {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .pin-popover__head {
    padding: 4px 8px 6px;
    font-size: var(--type-micro);
    font-weight: 600;
    color: var(--text-muted);
    border-bottom: 1px solid var(--border-subtle);
    margin-bottom: 4px;
  }

  .pin-popover__list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-y: auto;
  }

  .pin-row {
    width: 100%;
    min-height: var(--touch-min);
    padding: 6px 8px;
    border-radius: 5px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    color: var(--text-primary);
    font-size: var(--type-caption);
    font-weight: 500;
    text-align: left;
    transition: background-color var(--dur-snap) var(--ease-snap);
  }

  .pin-row:hover:not(:disabled) {
    background: var(--bg-hover);
  }

  .pin-row:disabled {
    cursor: default;
  }

  .pin-row.is-full {
    opacity: 0.55;
  }

  .pin-row.is-present {
    background: var(--bg-inset);
  }

  .pin-row__main {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    flex: 1 1 auto;
  }

  .pin-badge {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .pin-badge--home {
    color: var(--accent);
  }

  .pin-row__name {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }

  .pin-tray-tag {
    height: 20px;
    padding: 0 5px;
    font-size: 10px;
  }

  .pin-status {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
    flex-shrink: 0;
  }

  .pin-status--present {
    color: var(--sage);
  }

  .pin-status--full {
    color: var(--text-muted);
  }
</style>
