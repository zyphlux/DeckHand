<script lang="ts">
  import type { DeckPage } from "$lib/api/types";
  import { MAX_COLUMNS, MIN_COLUMNS } from "$lib/deck/rules";
  import { displayPageName, t } from "$lib/i18n/index.svelte";
  import { createInlineConfirm } from "$lib/ui/confirm.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    page: DeckPage;
    pageIndex: number;
    pageCount: number;
    defaultColumns: number;
    isHome: boolean;
    isFlyout: boolean;
    x: number;
    y: number;
    onRename: (name: string) => string | null;
    onSetColumns: (cols: number) => string | null;
    onReorder: (delta: -1 | 1) => void;
    onSetHome: () => void;
    onToggleFlyout: () => void;
    onDelete: () => void;
    onClose: () => void;
  }

  let {
    page,
    pageIndex,
    pageCount,
    defaultColumns,
    isHome,
    isFlyout,
    x,
    y,
    onRename,
    onSetColumns,
    onReorder,
    onSetHome,
    onToggleFlyout,
    onDelete,
    onClose,
  }: Props = $props();

  const COL_CHOICES = Array.from(
    { length: MAX_COLUMNS - MIN_COLUMNS + 1 },
    (_, i) => MIN_COLUMNS + i
  );

  let renaming = $state(false);
  let draftName = $state("");
  let errorText = $state("");
  const deleteConfirm = createInlineConfirm();

  const currentCols = $derived(page.Columns ?? defaultColumns);
  const canDelete = $derived(pageCount > 1);

  const posStyle = $derived.by(() => {
    const vw = typeof window !== "undefined" ? window.innerWidth : 1000;
    const vh = typeof window !== "undefined" ? window.innerHeight : 720;
    const menuW = 248;
    const menuH = 310;
    const left = Math.max(8, Math.min(x, vw - menuW - 8));
    const top = Math.max(8, Math.min(y, vh - menuH - 8));
    return `left: ${left}px; top: ${top}px;`;
  });

  function beginRename(): void {
    draftName = displayPageName(page.Name);
    errorText = "";
    renaming = true;
  }

  function submitRename(e: Event): void {
    e.preventDefault();
    const trimmed = draftName.trim();
    if (!trimmed) {
      errorText = t("pageSettings.pageNameRequired");
      return;
    }
    const err = onRename(trimmed);
    if (err) {
      errorText = err;
    } else {
      renaming = false;
      onClose();
    }
  }

  function pickCols(n: number): void {
    errorText = "";
    const err = onSetColumns(n);
    if (err) {
      errorText = err;
    }
  }
</script>

<button
  type="button"
  class="ctx-backdrop"
  aria-label={t("header.closeMenu")}
  onclick={onClose}
></button>

<div class="ctx-menu" style={posStyle} role="menu" aria-label={t("pageMenu.aria")}>
  <div class="ctx-header">{displayPageName(page.Name)}</div>

  {#if renaming}
    <form class="rename-form" onsubmit={submitRename}>
      <input
        class="rename-input"
        type="text"
        maxlength="40"
        placeholder={t("pageMenu.renamePlaceholder")}
        bind:value={draftName}
      />
      <div class="rename-actions">
        <button type="submit" class="rename-btn rename-btn--primary">{t("common.save")}</button>
        <button type="button" class="rename-btn" onclick={() => (renaming = false)}>
          {t("common.cancel")}
        </button>
      </div>
    </form>
  {:else}
    <button type="button" class="ctx-item" role="menuitem" onclick={beginRename}>
      <Icon name="edit" size="sm" />
      <span>{t("pageMenu.rename")}</span>
    </button>
  {/if}

  <div class="ctx-divider" role="separator"></div>

  <div class="ctx-section" role="group" aria-label={t("pageMenu.columns")}>
    <span class="ctx-section__label">{t("pageMenu.columns")}</span>
    <div class="col-strip">
      {#each COL_CHOICES as n (n)}
        <button
          type="button"
          class={["col-chip", { "is-active": currentCols === n }]}
          aria-pressed={currentCols === n}
          onclick={() => pickCols(n)}
        >
          {n}
        </button>
      {/each}
    </div>
  </div>

  {#if pageCount > 1}
    <div class="ctx-divider" role="separator"></div>
    <div class="reorder-row">
      <button
        type="button"
        class="reorder-btn"
        disabled={pageIndex <= 0}
        onclick={() => onReorder(-1)}
      >
        <Icon name="chevron-left" size="xs" />
        <span>{t("pageMenu.moveLeft")}</span>
      </button>
      <button
        type="button"
        class="reorder-btn"
        disabled={pageIndex >= pageCount - 1}
        onclick={() => onReorder(1)}
      >
        <span>{t("pageMenu.moveRight")}</span>
        <Icon name="chevron-right" size="xs" />
      </button>
    </div>
  {/if}

  <div class="ctx-divider" role="separator"></div>

  <button
    type="button"
    class="ctx-item"
    role="menuitemcheckbox"
    aria-checked={isHome}
    onclick={() => {
      onSetHome();
      onClose();
    }}
  >
    <Icon name="home" size="sm" />
    <span class="ctx-item__grow">{t("pageMenu.setAsHome")}</span>
    {#if isHome}
      <Icon name="check" size="xs" />
    {/if}
  </button>

  <button
    type="button"
    class="ctx-item"
    role="menuitemcheckbox"
    aria-checked={isFlyout}
    onclick={() => {
      onToggleFlyout();
      onClose();
    }}
  >
    <Icon name="flyout" size="sm" />
    <span class="ctx-item__grow">{t("pageMenu.useAsFlyout")}</span>
    {#if isFlyout}
      <Icon name="check" size="xs" />
    {/if}
  </button>

  {#if errorText}
    <p class="ctx-error" role="alert">{errorText}</p>
  {/if}

  {#if canDelete}
    <div class="ctx-divider" role="separator"></div>
    <button
      type="button"
      class={["ctx-item", "ctx-item--danger", { "is-armed": deleteConfirm.isArmed(page.Id) }]}
      role="menuitem"
      onclick={() => {
        deleteConfirm.trigger(page.Id, () => {
          onDelete();
          onClose();
        });
      }}
    >
      <Icon name="trash" size="sm" />
      <span>
        {deleteConfirm.isArmed(page.Id)
          ? t("pageMenu.confirmDelete")
          : t("pageMenu.delete")}
      </span>
    </button>
  {/if}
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
    width: 248px;
    max-width: calc(100vw - 16px);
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

  .ctx-header {
    padding: 4px 9px 3px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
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
  }

  .ctx-item:hover {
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

  .rename-form {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 4px 6px;
  }

  .rename-input {
    width: 100%;
    height: 32px;
    padding: 0 8px;
    border-radius: 5px;
    border: 1px solid var(--accent);
    background: var(--bg-inset);
    color: var(--text-primary);
    font-size: var(--type-caption);
  }

  .rename-actions {
    display: flex;
    gap: 4px;
  }

  .rename-btn {
    flex: 1;
    height: 28px;
    border-radius: 5px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-raised);
    color: var(--text-primary);
    font-size: 11px;
    font-weight: 500;
  }

  .rename-btn--primary {
    background: var(--accent-solid);
    border-color: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  .ctx-section {
    padding: 4px 6px 5px;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .ctx-section__label {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-muted);
  }

  .col-strip {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 3px;
  }

  .col-chip {
    height: 26px;
    border-radius: 4px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-inset);
    color: var(--text-secondary);
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-size: 12px;
    font-weight: 500;
  }

  .col-chip:hover {
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .col-chip.is-active {
    background: var(--accent-solid);
    border-color: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  .reorder-row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px;
    padding: 2px 4px;
  }

  .reorder-btn {
    height: 28px;
    border-radius: 5px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-inset);
    color: var(--text-secondary);
    font-size: 11px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
  }

  .reorder-btn:hover:not(:disabled) {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .reorder-btn:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }

  .ctx-error {
    margin: 2px 6px;
    font-size: 11px;
    color: var(--danger);
    line-height: 1.35;
  }
</style>
