<script lang="ts">
  import type { DeviceState, SavedScene } from "$lib/api/types";
  import { buildSceneFromState, newUuid } from "$lib/deck/rules";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import { createInlineConfirm } from "$lib/ui/confirm.svelte";
  import { scenes, sceneDraft } from "$lib/state/automate-draft.svelte";
  import { selected, countError, recapture } from "$lib/state/scene-steps";
  import { runs, runScene } from "$lib/state/scene-run.svelte";
  import StepList from "./StepList.svelte";
  import PinButton from "$lib/components/PinButton.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    devices: DeviceState;
    filter?: string;
  }

  let { devices, filter = "" }: Props = $props();

  const draft = $derived(scenes.draft);
  const count = $derived(draft ? selected(draft.list).length : 0);
  const problem = $derived(countError(count));
  let deleting = $state(false);
  const busy = $derived(deleting || scenes.saving);
  let editor: HTMLElement;

  function startEdit(sc?: SavedScene, capture = true) {
    if (sc && sc.Id === draft?.id) {
      editor.scrollIntoView({ block: "nearest" });
      return;
    }
    const data = sc ?? { Id: "", Name: "", Steps: capture ? buildSceneFromState("", devices).Steps : [] };
    scenes.start(sceneDraft(data, !sc && capture));
    editor.scrollIntoView({ block: "start" });
  }

  const deleteConfirm = createInlineConfirm();

  const filteredScenes = $derived.by(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return devices.Scenes;
    return devices.Scenes.filter((sc) => sc.Name.toLowerCase().includes(q));
  });

  async function deleteScene(sc: SavedScene): Promise<void> {
    if (busy) return;
    deleting = true;
    try {
      await appStore.sendCommand("scene.delete", sc.Id);
      appStore.showToast(t("studio.scenes.deletedToast", { name: sc.Name }));
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("studio.actions.deleteFailed"),
        true
      );
    } finally {
      deleting = false;
    }
  }

  async function saveScene(e: Event): Promise<void> {
    e.preventDefault();
    if (!draft || busy || problem) return;
    if (!draft.name.trim()) {
      scenes.error = t("studio.scenes.nameRequired");
      return;
    }
    scenes.saving = true;
    try {
      const scene = { Id: draft.id || newUuid(), Name: draft.name.trim(), Steps: selected(draft.list) };
      await appStore.sendCommand("scene.save", null, null, { scene });
      appStore.showToast(t(draft.id ? "automate.sceneUpdated" : "studio.scenes.savedToast", { name: scene.Name }));
      scenes.replace();
    } catch (err) {
      scenes.error = err instanceof Error ? err.message : t("studio.scenes.saveFailed");
    } finally {
      scenes.saving = false;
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
          <div class={["item-card", { "is-editing": draft?.id === sc.Id }]}>
            <div class="item-card__head">
              <span class="item-card__title">{sc.Name}</span>
              <span class="tag tag--violet">
                {t("studio.scenes.stepsCount", { count: sc.Steps.length })}
              </span>
            </div>

            <div class="item-card__actions">
              <button
                type="button"
                class="btn btn--soft btn--sm"
                disabled={busy || runs.busy}
                onclick={() => void runScene(sc)}
              >
                <Icon name="play" size="sm" />
                <span>{t("studio.scenes.run")}</span>
              </button>
              <button
                type="button"
                class="btn btn--ghost btn--icon btn--sm"
                title={t("common.edit")}
                aria-label={`${t("common.edit")} ${sc.Name}`}
                disabled={busy}
                onclick={() => startEdit(sc)}
              >
                <Icon name="edit" size="sm" />
              </button>
              <PinButton iconOnly kind="scene" target={sc.Id} displayTitle={sc.Name} />
              <button
                type="button"
                class={[
                  "btn",
                  deleteConfirm.isArmed(sc.Id) ? "btn--danger btn--sm" : "btn--ghost btn--icon btn--sm",
                ]}
                title={t("studio.scenes.deleteTitle")}
                aria-label={t("common.deleteNamed", { name: sc.Name })}
                disabled={busy || draft?.id === sc.Id || scenes.pending?.id === sc.Id}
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

  <article class="panel" bind:this={editor}>
    <div class="form-actions">
      <h3 class="panel__title">{draft?.id ? t("automate.editScene") : t("sceneEditor.newScene")}</h3>
      {#if draft?.id}
        <button class="btn btn--ghost btn--sm" disabled={busy} onclick={() => startEdit()}>＋ {t("sceneEditor.newScene")}</button>
      {:else if draft}
        <!-- Which state a new scene starts from is a mode, not an action, so
             it is a segmented choice; Save below stays the only primary. -->
        <div class="segmented" role="group" aria-label={t("sceneEditor.startFrom")}>
          <button type="button" class={["seg-btn", { "is-active": draft.capture }]}
            aria-pressed={draft.capture} disabled={busy}
            onclick={() => { if (!draft.capture) startEdit(); }}>{t("sceneEditor.capture")}</button>
          <button type="button" class={["seg-btn", { "is-active": !draft.capture }]}
            aria-pressed={!draft.capture} disabled={busy}
            onclick={() => { if (draft.capture) startEdit(undefined, false); }}>{t("sceneEditor.blank")}</button>
        </div>
      {/if}
    </div>
    {#if !draft}
      <div class="form-actions form-actions--start">
        <button class="btn btn--primary" disabled={busy} onclick={() => startEdit()}>{t("sceneEditor.capture")}</button>
        <button class="btn" disabled={busy} onclick={() => startEdit(undefined, false)}>{t("sceneEditor.blank")}</button>
      </div>
    {/if}
    {#if draft}
      <form onsubmit={saveScene}>
        <fieldset disabled={busy} class="scene-form">
          <label class="field">
            <span class="field__label">{t("studio.scenes.name")}</span>
            <input class="input" maxlength="100" placeholder={t("studio.scenes.namePlaceholder")} bind:value={draft.name} />
          </label>
          <div class="form-actions">
            <strong>{t("sceneEditor.count", { count })}</strong>
            <button type="button" class="btn" onclick={() => recapture(draft.list, devices)}>{t("sceneEditor.refresh")}</button>
          </div>
          {#if problem && scenes.pending}<span role="status">{t(`sceneEditor.${problem}`)}</span>{/if}
          {#if scenes.pending}
            <strong>{t("sceneEditor.dirty")}</strong>
            <div class="form-actions">
              <button class="btn btn--primary" disabled={!!problem}>{t("common.save")}</button>
              <button type="button" class="btn" onclick={() => scenes.replace()}>{t("sceneEditor.discard")}</button>
              <button type="button" class="btn" onclick={() => scenes.pending = null}>{t("sceneEditor.continue")}</button>
            </div>
          {/if}
          {#if scenes.error}<span class="notice-inline notice-inline--danger" role="alert">{scenes.error}</span>{/if}
          <StepList list={draft.list} {devices} />
          {#if !scenes.pending}
            {#if problem}<span role="status">{t(`sceneEditor.${problem}`)}</span>{/if}
            <div class="form-actions">
              <button type="submit" class="btn btn--primary" disabled={!!problem}>{t("common.save")}</button>
              <button type="button" class="btn" onclick={() => scenes.replace(null)}>{t("common.cancel")}</button>
            </div>
          {/if}
        </fieldset>
      </form>
    {/if}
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
    padding: 10px 10px 10px 14px;
    border-radius: var(--radius-control);
    background: var(--bg-nested);
    border: 1px solid var(--border-subtle);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
  }

  .item-card.is-editing {
    border-color: var(--violet);
  }

  .item-card__head {
    flex: 1 1 96px;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .item-card__title {
    overflow-wrap: anywhere;
    font-size: var(--type-heading);
    font-weight: 600;
  }

  .item-card__actions {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .item-card__actions > :first-child {
    margin-right: 4px;
  }

  .item-card__actions :global(.btn--icon) {
    width: 32px;
    min-width: 32px;
    height: 32px;
    min-height: 32px;
  }

  .scene-form {
    min-width: 0;
    margin: 0;
    border: none;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .form-actions {
    flex-wrap: wrap;
    justify-content: space-between;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .form-actions--start {
    justify-content: flex-start;
  }

  .form-actions > .btn { min-height: 40px; }
  .form-actions > .btn--sm { min-height: 32px; }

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
