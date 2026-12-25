<script lang="ts">
  import type { DeviceState, SavedAction } from "$lib/api/types";
  import { newUuid } from "$lib/deck/rules";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    devices: DeviceState;
  }

  let { devices }: Props = $props();

  let name = $state("");
  let target = $state("");
  let shortcut = $state("");
  let busy = $state(false);
  let formError = $state("");

  const actionItems = $derived(
    devices.Actions.map((act) => ({
      act,
      keys: act.Shortcut
        ? act.Shortcut.split("+")
            .map((s) => s.trim())
            .filter(Boolean)
        : [],
    }))
  );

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
      const action: SavedAction = {
        Id: newUuid(),
        Name: name.trim(),
        Target: target.trim(),
        Shortcut: shortcut.trim() ? shortcut.trim() : null,
      };
      await appStore.sendCommand("action.save", null, null, { action });
      name = "";
      target = "";
      shortcut = "";
      appStore.showToast(t("studio.actions.saved", { name: action.Name }));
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
        <h2 class="panel__title">{t("studio.actions.title")}</h2>
      </div>
      <span class="tag">{t("studio.actions.count", { count: devices.Actions.length })}</span>
    </div>

    {#if devices.WorkflowError}
      <div class="advisory advisory--danger" role="alert">
        <Icon name="alert" size="sm" />
        <span>{hostError(null, devices.WorkflowError)}</span>
      </div>
    {/if}

    {#if devices.Actions.length === 0}
      <p class="panel__prose">{t("studio.actions.empty")}</p>
    {:else}
      <div class="item-list">
        {#each actionItems as { act, keys } (act.Id)}
          <div class="item-card">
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
                title={t("common.pinToDeck")}
                aria-label={t("common.pinNamedToDeck", { name: act.Name })}
                onclick={() => void appStore.pinToDeck("action", act.Id, act.Name)}
              >
                <Icon name="pin" size="sm" />
              </button>
              <button
                type="button"
                class="btn btn--ghost btn--icon"
                title={t("studio.actions.deleteTitle")}
                aria-label={t("common.deleteNamed", { name: act.Name })}
                disabled={busy}
                onclick={() => void deleteAction(act)}
              >
                <Icon name="trash" size="sm" />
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
          <Icon name="plus" />
        </span>
        <h2 class="panel__title">{t("studio.actions.addTitle")}</h2>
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

      <div>
        <button type="submit" class="btn btn--primary" disabled={busy}>
          <Icon name="check" size="sm" />
          <span>{t("studio.actions.save")}</span>
        </button>
      </div>
    </form>
  </article>
</div>

<style>
  .studio-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sp-4);
    align-items: start;
  }

  .panel {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-panel);
    box-shadow: inset 0 1px 0 var(--edge-highlight);
    padding: 18px 20px;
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
    font-size: 15px;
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
    gap: 6px;
    margin-top: 2px;
  }

  .action-form {
    display: flex;
    flex-direction: column;
    gap: 12px;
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
