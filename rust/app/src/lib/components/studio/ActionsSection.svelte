<script lang="ts">
  import type { DeviceState, SavedAction } from "$lib/api/types";
  import { newUuid } from "$lib/deck/rules";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import { createInlineConfirm } from "$lib/ui/confirm.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    devices: DeviceState;
    filter?: string;
  }

  let { devices, filter = "" }: Props = $props();

  let editingId = $state<string | null>(null);
  let name = $state("");
  let target = $state("");
  let shortcut = $state("");
  let busy = $state(false);
  let formError = $state("");

  const deleteConfirm = createInlineConfirm();

  const actionItems = $derived.by(() => {
    const q = filter.trim().toLowerCase();
    const list = q
      ? devices.Actions.filter(
          (a) =>
            a.Name.toLowerCase().includes(q) ||
            a.Target.toLowerCase().includes(q) ||
            (a.Shortcut?.toLowerCase().includes(q) ?? false)
        )
      : devices.Actions;
    return list.map((act) => ({
      act,
      keys: act.Shortcut
        ? act.Shortcut.split("+")
            .map((s) => s.trim())
            .filter(Boolean)
        : [],
    }));
  });

  function startEdit(act: SavedAction): void {
    editingId = act.Id;
    name = act.Name;
    target = act.Target;
    shortcut = act.Shortcut ?? "";
    formError = "";
  }

  function cancelEdit(): void {
    editingId = null;
    name = "";
    target = "";
    shortcut = "";
    formError = "";
  }

  async function runAction(act: SavedAction): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      await appStore.sendCommand("action.run", act.Id);
      appStore.showToast(t("controls.button.actionTriggered", { name: act.Name }));
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("studio.actions.runFailed"),
        true
      );
    } finally {
      busy = false;
    }
  }

  async function deleteAction(act: SavedAction): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      await appStore.sendCommand("action.delete", act.Id);
      if (editingId === act.Id) {
        cancelEdit();
      }
      appStore.showToast(t("studio.actions.deleted", { name: act.Name }));
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("studio.actions.deleteFailed"),
        true
      );
    } finally {
      busy = false;
    }
  }

  async function saveAction(e: Event): Promise<void> {
    e.preventDefault();
    formError = "";
    if (!name.trim() || !target.trim()) {
      formError = t("studio.actions.formRequired");
      return;
    }
    busy = true;
    try {
      const isUpdate = editingId !== null;
      const action: SavedAction = {
        Id: editingId ?? newUuid(),
        Name: name.trim(),
        Target: target.trim(),
        Shortcut: shortcut.trim() ? shortcut.trim() : null,
      };
      await appStore.sendCommand("action.save", null, null, { action });
      cancelEdit();
      appStore.showToast(
        isUpdate
          ? t("automate.actionUpdated", { name: action.Name })
          : t("studio.actions.saved", { name: action.Name })
      );
    } catch (err) {
      formError =
        err instanceof Error ? hostError(null, err.message) : t("studio.actions.saveFailed");
    } finally {
      busy = false;
    }
  }
</script>

<div class="studio-grid">
  <article class="panel">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon">
          <Icon name="action" />
        </span>
        <h3 class="panel__title">{t("studio.actions.title")}</h3>
      </div>
      <span class="tag">{t("studio.actions.count", { count: actionItems.length })}</span>
    </div>

    {#if devices.WorkflowError}
      <div class="advisory advisory--danger" role="alert">
        <Icon name="alert" size="sm" />
        <span>{hostError(null, devices.WorkflowError)}</span>
      </div>
    {/if}

    {#if devices.Actions.length === 0}
      <p class="panel__prose">{t("studio.actions.empty")}</p>
    {:else if actionItems.length === 0}
      <p class="panel__prose">{t("automate.noMatches")}</p>
    {:else}
      <div class="item-list">
        {#each actionItems as { act, keys } (act.Id)}
          <div class={["item-card", { "is-editing": editingId === act.Id }]}>
            <div class="item-card__title">{act.Name}</div>
            {#if keys.length > 0}
              <div class="keycap-row">
                {#each keys as k}
                  <span class="keycap">{k}</span>
                {/each}
              </div>
            {:else}
              <div class="item-card__path">{act.Target}</div>
            {/if}

            <div class="item-card__actions">
              <button
                type="button"
                class="btn btn--primary"
                disabled={busy}
                onclick={() => void runAction(act)}
              >
                <Icon name="play" size="sm" />
                <span>{t("studio.actions.run")}</span>
              </button>
              <button
                type="button"
                class="btn btn--ghost btn--icon"
                title={t("common.edit")}
                aria-label={`${t("common.edit")} ${act.Name}`}
                disabled={busy}
                onclick={() => startEdit(act)}
              >
                <Icon name="edit" size="sm" />
              </button>
              <button
                type="button"
                class="btn btn--ghost btn--icon"
                title={t("common.pinToDeck")}
                aria-label={t("common.pinNamedToDeck", { name: act.Name })}
                onclick={() => void appStore.pinToDeck("action", act.Id, act.Name)}
              >
                <Icon name="pin" size="sm" />
              </button>
              <button
                type="button"
                class={[
                  "btn",
                  deleteConfirm.isArmed(act.Id) ? "btn--danger" : "btn--ghost btn--icon",
                ]}
                title={t("studio.actions.deleteTitle")}
                aria-label={t("common.deleteNamed", { name: act.Name })}
                disabled={busy}
                onclick={() => {
                  deleteConfirm.trigger(act.Id, () => void deleteAction(act));
                }}
              >
                <Icon name="trash" size="sm" />
                {#if deleteConfirm.isArmed(act.Id)}
                  <span>{t("common.confirmDelete")}</span>
                {/if}
              </button>
            </div>
          </div>
        {/each}
      </div>
    {/if}
  </article>

  <article class="panel">
    <div class="panel__head">
      <div class="panel__title-group">
        <span class="panel__icon">
          <Icon name={editingId ? "edit" : "plus"} />
        </span>
        <h3 class="panel__title">
          {editingId ? t("automate.editAction") : t("studio.actions.addTitle")}
        </h3>
      </div>
    </div>

    <form class="action-form" onsubmit={saveAction}>
      <label class="field">
        <span class="field__label">{t("studio.actions.name")}</span>
        <input
          class="input"
          type="text"
          placeholder={t("studio.actions.namePlaceholder")}
          bind:value={name}
        />
      </label>

      <label class="field">
        <span class="field__label">{t("studio.actions.target")}</span>
        <input
          class="input mono-input"
          type="text"
          placeholder="C:\Windows\System32\SnippingTool.exe"
          bind:value={target}
        />
      </label>

      <label class="field">
        <span class="field__label">{t("studio.actions.shortcut")}</span>
        <input class="input mono-input" type="text" placeholder="Ctrl+Shift+S" bind:value={shortcut} />
      </label>

      {#if formError}
        <p class="notice-inline notice-inline--danger" role="alert">{formError}</p>
      {/if}

      <div class="form-actions">
        <button type="submit" class="btn btn--primary" disabled={busy}>
          <Icon name="check" size="sm" />
          <span>{editingId ? t("automate.updateAction") : t("studio.actions.save")}</span>
        </button>
        {#if editingId}
          <button type="button" class="btn" disabled={busy} onclick={cancelEdit}>
            {t("common.cancel")}
          </button>
        {/if}
      </div>
    </form>
  </article>
</div>

<style>
  .studio-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sp-3);
    align-items: start;
  }

  .panel {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-panel);
    box-shadow: inset 0 1px 0 var(--edge-highlight);
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    min-width: 0;
  }

  .panel__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
  }

  .panel__title-group {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .panel__icon {
    display: inline-flex;
    color: var(--accent);
  }

  .panel__title {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  .panel__prose {
    margin: 0;
    color: var(--text-secondary);
  }

  .item-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .item-card {
    padding: 12px 14px;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .item-card.is-editing {
    border-color: var(--accent);
  }

  .item-card__title {
    font-size: var(--type-heading);
    font-weight: 600;
  }

  .item-card__path {
    font-family: var(--font-mono);
    font-size: var(--type-micro);
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .keycap-row {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .item-card__actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 2px;
  }

  .action-form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .form-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .mono-input {
    font-family: var(--font-mono);
    font-size: var(--type-caption);
  }

  @media (max-width: 859px) {
    .studio-grid {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 540px) {
    .panel {
      padding: 14px;
    }
  }
</style>
