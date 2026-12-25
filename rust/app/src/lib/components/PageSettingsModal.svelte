<script lang="ts">
  import type { DeckPage } from "$lib/api/types";
  import { MAX_COLUMNS, MIN_COLUMNS } from "$lib/deck/rules";
  import { t } from "$lib/i18n/index.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    page: DeckPage;
    pages: DeckPage[];
    defaultColumns: number;
    homePageId: string;
    flyoutPageId?: string | null;
    onApply: (patch: {
      name: string;
      columns: number;
      setAsHome: boolean;
      useAsFlyout: boolean;
    }) => string | null;
    onAddPage: () => void;
    onReorderPage: (pageId: string, delta: -1 | 1) => void;
    onSelectPage: (pageId: string) => void;
    onDelete: () => void;
    onClose: () => void;
  }

  let {
    page,
    pages,
    defaultColumns,
    homePageId,
    flyoutPageId = null,
    onApply,
    onAddPage,
    onReorderPage,
    onSelectPage,
    onDelete,
    onClose,
  }: Props = $props();

  const COL_CHOICES = Array.from(
    { length: MAX_COLUMNS - MIN_COLUMNS + 1 },
    (_, i) => MIN_COLUMNS + i
  );

  let name = $state("");
  let cols = $state(4);
  let setAsHome = $state(false);
  let useAsFlyout = $state(false);
  let errorText = $state("");

  const canDelete = $derived(pages.length > 1);

  $effect(() => {
    name = page.Name;
    cols = page.Columns ?? defaultColumns;
    setAsHome = page.Id === homePageId;
    useAsFlyout = Boolean(flyoutPageId && page.Id === flyoutPageId);
    errorText = "";
  });

  function handleSubmit(e: Event): void {
    e.preventDefault();
    const trimmed = name.trim();
    if (!trimmed) {
      errorText = t("pageSettings.pageNameRequired");
      return;
    }
    const err = onApply({
      name: trimmed,
      columns: cols,
      setAsHome,
      useAsFlyout,
    });
    if (err) {
      errorText = err;
    } else {
      onClose();
    }
  }

  function handleKeyDown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      onClose();
    }
  }
</script>

<svelte:window onkeydown={handleKeyDown} />

<div class="modal-backdrop">
  <button
    type="button"
    class="modal-dismiss"
    aria-label={t("pageSettings.closeAria")}
    onclick={onClose}
  ></button>

  <div class="modal" role="dialog" aria-modal="true" aria-labelledby="page-settings-title">
    <div class="modal__head">
      <h2 id="page-settings-title" class="modal__title">{t("pageSettings.title")}</h2>
      <button
        type="button"
        class="icon-close"
        aria-label={t("common.close")}
        onclick={onClose}
      >
        <Icon name="close" size="sm" />
      </button>
    </div>

    <form class="modal__form" onsubmit={handleSubmit}>
      <label class="field">
        <span class="field__label">{t("pageSettings.pageName")}</span>
        <input class="input" type="text" maxlength="40" bind:value={name} />
      </label>

      <div class="field">
        <span class="field__label">
          {t("pageSettings.columnsLabel", { min: MIN_COLUMNS, max: MAX_COLUMNS })}
        </span>
        <div class="col-picker" role="radiogroup" aria-label={t("pageSettings.columnsAria")}>
          {#each COL_CHOICES as n (n)}
            <button
              type="button"
              role="radio"
              aria-checked={cols === n}
              class={["col-btn", { "is-active": cols === n }]}
              onclick={() => (cols = n)}
            >
              {n}
            </button>
          {/each}
        </div>
        <span class="hint">{t("pageSettings.columnsHint")}</span>
      </div>

      <button
        type="button"
        class="home-toggle"
        role="switch"
        aria-checked={setAsHome}
        onclick={() => (setAsHome = !setAsHome)}
      >
        <span>{t("pageSettings.setAsHome")}</span>
        <span class="switch" data-checked={setAsHome} aria-hidden="true"></span>
      </button>

      <button
        type="button"
        class="home-toggle"
        role="switch"
        aria-checked={useAsFlyout}
        onclick={() => (useAsFlyout = !useAsFlyout)}
      >
        <span>{t("pageSettings.useAsFlyout")}</span>
        <span class="switch" data-checked={useAsFlyout} aria-hidden="true"></span>
      </button>

      {#if errorText}
        <p class="form-error" role="alert">{errorText}</p>
      {/if}

      <div class="modal__actions">
        <button type="submit" class="btn btn--primary">{t("common.apply")}</button>
        {#if canDelete}
          <button type="button" class="btn btn--danger" onclick={onDelete}>
            {t("pageSettings.deletePage")}
          </button>
        {/if}
      </div>
    </form>

    <div class="page-manager">
      <div class="page-manager__head">
        <span class="field__label">{t("pageSettings.allPagesOrder")}</span>
        <button type="button" class="add-page-btn" onclick={onAddPage}>
          <Icon name="plus" size="xs" />
          <span>{t("pageSettings.newPage")}</span>
        </button>
      </div>

      <div class="page-list">
        {#each pages as p, idx (p.Id)}
          <div class={["page-row", { "is-current": p.Id === page.Id }]}>
            <button
              type="button"
              class="page-row__select"
              onclick={() => onSelectPage(p.Id)}
            >
              <span class="page-row__name">{p.Name}</span>
              {#if p.Id === homePageId}
                <span class="home-badge">{t("pageSettings.homeBadge")}</span>
              {/if}
              {#if flyoutPageId && p.Id === flyoutPageId}
                <span class="flyout-badge">{t("pageSettings.flyoutBadge")}</span>
              {/if}
            </button>

            <div class="page-row__btns">
              <button
                type="button"
                class="mini-btn"
                title={t("pageSettings.moveEarlier")}
                aria-label={t("pageSettings.moveEarlierNamed", { name: p.Name })}
                disabled={idx === 0}
                onclick={() => onReorderPage(p.Id, -1)}
              >
                <Icon name="arrow-up" size="xs" />
              </button>
              <button
                type="button"
                class="mini-btn"
                title={t("pageSettings.moveLater")}
                aria-label={t("pageSettings.moveLaterNamed", { name: p.Name })}
                disabled={idx === pages.length - 1}
                onclick={() => onReorderPage(p.Id, 1)}
              >
                <Icon name="arrow-down" size="xs" />
              </button>
            </div>
          </div>
        {/each}
      </div>
    </div>
  </div>
</div>

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
    background: rgba(0, 0, 0, 0.52);
  }

  .modal-dismiss {
    position: fixed;
    inset: 0;
    z-index: 0;
    cursor: default;
  }

  .modal {
    position: relative;
    z-index: 1;
    width: min(380px, 100%);
    max-height: 88vh;
    overflow-y: auto;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-panel);
    box-shadow: var(--elev-float);
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .modal__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .modal__title {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }

  .icon-close {
    width: 30px;
    height: 30px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
  }

  .icon-close:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .modal__form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .col-picker {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 4px;
  }

  .col-btn {
    height: 34px;
    border-radius: 6px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-inset);
    color: var(--text-secondary);
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-size: 13px;
    font-weight: 500;
  }

  .col-btn:hover {
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .col-btn.is-active {
    background: var(--accent-solid);
    border-color: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  .hint {
    font-size: 11px;
    color: var(--text-muted);
    line-height: 1.4;
  }

  .home-toggle {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    font-size: var(--type-body);
    color: var(--text-primary);
  }

  .form-error {
    margin: 0;
    font-size: var(--type-caption);
    color: var(--danger);
  }

  .modal__actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .page-manager {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 12px;
    border-top: 1px solid var(--border-subtle);
  }

  .page-manager__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .add-page-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 26px;
    padding: 0 8px;
    border-radius: 5px;
    font-size: 11px;
    font-weight: 500;
    color: var(--accent);
    background: var(--accent-tint);
  }

  .add-page-btn:hover {
    background: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  .page-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .page-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 4px 6px 4px 8px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
  }

  .page-row.is-current {
    border-color: var(--accent);
  }

  .page-row__select {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    text-align: left;
  }

  .page-row__name {
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .home-badge {
    font-size: 10px;
    font-weight: 600;
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--accent-tint);
    color: var(--accent);
    flex-shrink: 0;
  }

  .flyout-badge {
    font-size: 10px;
    font-weight: 600;
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--sage-tint);
    color: var(--sage);
    flex-shrink: 0;
  }

  .page-row__btns {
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

  .mini-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }
</style>
