<script lang="ts">
  import type { DeviceState, SavedScene, SceneStep } from "$lib/api/types";
  import { buildSceneFromState } from "$lib/deck/rules";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import { createInlineConfirm } from "$lib/ui/confirm.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    devices: DeviceState;
    filter?: string;
  }

  let { devices, filter = "" }: Props = $props();

  let editingScene = $state<SavedScene | null>(null);
  let sceneName = $state("");
  let selectedActionIds = $state<string[]>([]);
  let recaptureCurrent = $state(false);
  let busy = $state(false);
  let formError = $state("");

  const deleteConfirm = createInlineConfirm();

  const filteredScenes = $derived.by(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return devices.Scenes;
    return devices.Scenes.filter((sc) => sc.Name.toLowerCase().includes(q));
  });

  function toggleAction(id: string): void {
    if (selectedActionIds.includes(id)) {
      selectedActionIds = selectedActionIds.filter((x) => x !== id);
    } else {
      selectedActionIds = [...selectedActionIds, id];
    }
  }

  function startEdit(sc: SavedScene): void {
    editingScene = sc;
    sceneName = sc.Name;
    selectedActionIds = sc.Steps.filter((st) => st.Type === "action.run" && st.ResourceId)
      .map((st) => st.ResourceId!)
      .filter((id) => devices.Actions.some((a) => a.Id === id));
    recaptureCurrent = false;
    formError = "";
  }

  function cancelEdit(): void {
    editingScene = null;
    sceneName = "";
    selectedActionIds = [];
    recaptureCurrent = false;
    formError = "";
  }

  async function runScene(sc: SavedScene): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      const reply = await appStore.sendCommand("scene.run", sc.Id);
      const count = reply.Value !== null ? Math.round(reply.Value) : sc.Steps.length;
      appStore.showToast(t("studio.scenes.ranToast", { name: sc.Name, count }));
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("studio.scenes.runFailed"),
        true
      );
    } finally {
      busy = false;
    }
  }

  async function deleteScene(sc: SavedScene): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      await appStore.sendCommand("scene.delete", sc.Id);
      if (editingScene?.Id === sc.Id) {
        cancelEdit();
      }
      appStore.showToast(t("studio.scenes.deletedToast", { name: sc.Name }));
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("studio.actions.deleteFailed"),
        true
      );
    } finally {
      busy = false;
    }
  }

  async function saveScene(e: Event): Promise<void> {
    e.preventDefault();
    formError = "";
    const trimmed = sceneName.trim();
    if (!trimmed) {
      formError = t("studio.scenes.nameRequired");
      return;
    }
    busy = true;
    try {
      const extra = devices.Actions.filter((a) => selectedActionIds.includes(a.Id));
      let scene: SavedScene;
      const isUpdate = editingScene !== null;

      if (editingScene && !recaptureCurrent) {
        const deviceSteps: SceneStep[] = editingScene.Steps.filter(
          (st) => st.Type !== "action.run"
        );
        const actionSteps: SceneStep[] = extra.map((act) => ({
          Type: "action.run",
          ResourceId: act.Id,
          Value: null,
        }));
        scene = {
          Id: editingScene.Id,
          Name: trimmed,
          Steps: [...deviceSteps, ...actionSteps],
        };
      } else {
        const built = buildSceneFromState(trimmed, devices, extra);
        scene = editingScene ? { ...built, Id: editingScene.Id } : built;
      }

      await appStore.sendCommand("scene.save", null, null, { scene });
      cancelEdit();
      appStore.showToast(
        isUpdate
          ? t("automate.sceneUpdated", { name: scene.Name })
          : t("studio.scenes.savedToast", { name: scene.Name })
      );
    } catch (err) {
      formError =
        err instanceof Error ? hostError(null, err.message) : t("studio.scenes.saveFailed");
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
          <Icon name="scene" />
        </span>
        <h3 class="panel__title">{t("studio.scenes.title")}</h3>
      </div>
      <span class="tag tag--violet">
        {t("studio.scenes.count", { count: filteredScenes.length })}
      </span>
    </div>

    {#if devices.WorkflowError}
      <div class="advisory advisory--danger" role="alert">
        <Icon name="alert" size="sm" />
        <span>{hostError(null, devices.WorkflowError)}</span>
      </div>
    {/if}

    {#if devices.Scenes.length === 0}
      <p class="panel__prose">{t("studio.scenes.empty")}</p>
    {:else if filteredScenes.length === 0}
      <p class="panel__prose">{t("automate.noMatches")}</p>
    {:else}
      <div class="item-list">
        {#each filteredScenes as sc (sc.Id)}
          <div class={["item-card", { "is-editing": editingScene?.Id === sc.Id }]}>
            <div class="item-card__head">
              <span class="item-card__title">{sc.Name}</span>
              <span class="tag tag--violet">
                {t("studio.scenes.stepsCount", { count: sc.Steps.length })}
              </span>
            </div>

            <div class="item-card__actions">
              <button
                type="button"
                class="btn btn--primary"
                disabled={busy}
                onclick={() => void runScene(sc)}
              >
                <Icon name="play" size="sm" />
                <span>{t("studio.scenes.run")}</span>
              </button>
              <button
                type="button"
                class="btn btn--ghost btn--icon"
                title={t("common.edit")}
                aria-label={`${t("common.edit")} ${sc.Name}`}
                disabled={busy}
                onclick={() => startEdit(sc)}
              >
                <Icon name="edit" size="sm" />
              </button>
              <button
                type="button"
                class="btn btn--ghost btn--icon"
                title={t("common.pinToDeck")}
                aria-label={t("common.pinNamedToDeck", { name: sc.Name })}
                onclick={() => void appStore.pinToDeck("scene", sc.Id, sc.Name)}
              >
                <Icon name="pin" size="sm" />
              </button>
              <button
                type="button"
                class={[
                  "btn",
                  deleteConfirm.isArmed(sc.Id) ? "btn--danger" : "btn--ghost btn--icon",
                ]}
                title={t("studio.scenes.deleteTitle")}
                aria-label={t("common.deleteNamed", { name: sc.Name })}
                disabled={busy}
                onclick={() => {
                  deleteConfirm.trigger(sc.Id, () => void deleteScene(sc));
                }}
              >
                <Icon name="trash" size="sm" />
                {#if deleteConfirm.isArmed(sc.Id)}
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
          <Icon name={editingScene ? "edit" : "plus"} />
        </span>
        <h3 class="panel__title">
          {editingScene ? t("automate.editScene") : t("studio.scenes.saveCurrentTitle")}
        </h3>
      </div>
    </div>

    <p class="panel__prose">
      {t("studio.scenes.saveCurrentDesc")}
    </p>

    <form class="scene-form" onsubmit={saveScene}>
      <label class="field">
        <span class="field__label">{t("studio.scenes.name")}</span>
        <input
          class="input"
          type="text"
          placeholder={t("studio.scenes.namePlaceholder")}
          bind:value={sceneName}
        />
      </label>

      {#if editingScene}
        <label class="check-row">
          <input type="checkbox" bind:checked={recaptureCurrent} />
          <span>{t("automate.recaptureCurrent")}</span>
        </label>
      {/if}

      {#if devices.Actions.length > 0}
        <div class="field">
          <span class="field__label">{t("studio.scenes.extraActions")}</span>
          <div class="check-list">
            {#each devices.Actions as act (act.Id)}
              <label class="check-row">
                <input
                  type="checkbox"
                  checked={selectedActionIds.includes(act.Id)}
                  onchange={() => toggleAction(act.Id)}
                />
                <span>{act.Name}</span>
              </label>
            {/each}
          </div>
        </div>
      {/if}

      {#if formError}
        <p class="notice-inline notice-inline--danger" role="alert">{formError}</p>
      {/if}

      <div class="form-actions">
        <button type="submit" class="btn btn--primary" disabled={busy}>
          <Icon name="check" size="sm" />
          <span>{editingScene ? t("automate.updateScene") : t("studio.scenes.saveCurrent")}</span>
        </button>
        {#if editingScene}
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
    color: var(--violet);
  }

  .panel__title {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  .panel__prose {
    margin: 0;
    color: var(--text-secondary);
    line-height: 1.5;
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
    border-color: var(--violet);
  }

  .item-card__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .item-card__title {
    font-size: var(--type-heading);
    font-weight: 600;
  }

  .item-card__actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }

  .scene-form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .form-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .check-list {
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
