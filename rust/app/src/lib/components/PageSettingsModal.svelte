<script lang="ts">
  import type { DeckPage } from "$lib/api/types";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    page: DeckPage;
    defaultColumns: number;
    isHome: boolean;
    canDelete: boolean;
    onApply: (patch: {
      name: string;
      columns: number;
      position: number;
      setAsHome: boolean;
    }) => string | null;
    onDelete: () => void;
    onClose: () => void;
  }

  let { page, defaultColumns, isHome, canDelete, onApply, onDelete, onClose }: Props = $props();

  let name = $state("");
  let cols = $state<number | string>(4);
  let position = $state<number | string>(0);
  let setAsHome = $state(false);
  let errorText = $state("");

  $effect(() => {
    name = page.Name;
    cols = page.Columns ?? defaultColumns;
    position = page.Position;
    setAsHome = isHome;
    errorText = "";
  });

  function handleSubmit(e: Event): void {
    e.preventDefault();
    const colsStr = String(cols ?? "").trim();
    const posStr = String(position ?? "").trim();
    const parsedCols = colsStr === "" ? Number.NaN : Number(colsStr);
    const parsedPos = posStr === "" ? Number.NaN : Number(posStr);
    if (!Number.isInteger(parsedCols) || !Number.isInteger(parsedPos)) {
      errorText = "列数和排序编号请输入整数。";
      return;
    }
    const err = onApply({
      name: name.trim(),
      columns: parsedCols,
      position: parsedPos,
      setAsHome,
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
    aria-label="关闭页面设置"
    onclick={onClose}
  ></button>

  <div class="modal" role="dialog" aria-modal="true" aria-labelledby="page-settings-title">
    <div class="modal__head">
      <h2 id="page-settings-title" class="modal__title">页面设置</h2>
      <button
        type="button"
        class="btn btn--ghost btn--icon"
        aria-label="关闭"
        onclick={onClose}
      >
        <Icon name="close" />
      </button>
    </div>

    <form class="modal__form" onsubmit={handleSubmit}>
      <label class="field">
        <span class="field__label">页面名称</span>
        <input class="input" type="text" maxlength="40" bind:value={name} />
      </label>

      <label class="field">
        <span class="field__label">本页网格列数（2–6 列）</span>
        <input class="input" type="number" min="2" max="6" bind:value={cols} />
        <span class="hint">修改列数只影响这一页。若模块超出边界，请先缩小或移动模块。</span>
      </label>

      <label class="field">
        <span class="field__label">排序编号（从小到大、从左到右）</span>
        <input class="input" type="number" min="-99" max="99" bind:value={position} />
      </label>

      <label class="check-row">
        <input type="checkbox" bind:checked={setAsHome} />
        <span>设为启动主页</span>
      </label>

      {#if errorText}
        <p class="form-error" role="alert">{errorText}</p>
      {/if}

      <div class="modal__actions">
        <button type="submit" class="btn btn--primary">应用到草稿</button>
        {#if canDelete}
          <button type="button" class="btn btn--danger" onclick={onDelete}>
            移除此页
          </button>
        {/if}
      </div>
    </form>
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
    padding: var(--sp-4);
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
    width: min(400px, 100%);
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-panel);
    box-shadow: var(--elev-float);
    padding: var(--sp-4);
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
  }

  .modal__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-bottom: var(--sp-2);
    border-bottom: 1px solid var(--border-subtle);
  }

  .modal__title {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }

  .modal__form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .hint {
    font-size: var(--type-micro);
    color: var(--text-muted);
    line-height: 1.45;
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
    font-size: var(--type-body);
    cursor: pointer;
  }

  .check-row input {
    width: 16px;
    height: 16px;
    accent-color: var(--accent-solid);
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
    margin-top: 4px;
  }
</style>
