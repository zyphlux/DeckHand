<script lang="ts">
  import type { DeviceState, SavedAction } from "$lib/api/types";
  import { newUuid } from "$lib/deck/rules";
  import { hostError, t } from "$lib/i18n/index.svelte";
  import { appStore } from "$lib/state/app.svelte";
  import { createInlineConfirm } from "$lib/ui/confirm.svelte";
  import LaunchPicker from "../launcher/LaunchPicker.svelte";
  import { pickLaunchTarget, type PickerTab } from "$lib/api/launcher";
  import { actionDraft, actions } from "$lib/state/automate-draft.svelte";
  import { chord, normalize, shortcutError } from "$lib/state/shortcut";
  import PinButton from "$lib/components/PinButton.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    devices: DeviceState;
    filter?: string;
  }

  let { devices, filter = "" }: Props = $props();

  const draft = $derived(actions.draft!);
  const editingId = $derived(draft.id);
  let working = $state(false);
  const busy = $derived(working || actions.saving);
  let tab = $state<PickerTab | null>(null);
  let manual = $state(false);
  let editor: HTMLElement;
  let pressed = "";
  let modifiers = $state("");
  let recorded = false;
  const issue = $derived(draft.shortcut.trim() ? shortcutError(draft.shortcut) ??
    (/^(?:[a-z]:[\\/]|[\\/]{2}).*\.exe$/i.test(draft.target.trim()) ? null : "exe") : null);

  function capture(e: KeyboardEvent) {
    if (e.key === "Tab" && !e.ctrlKey && !e.altKey && !e.metaKey && (e.shiftKey || recorded)) {
      modifiers = "";
      return;
    }
    e.preventDefault();
    e.stopPropagation();
    if (e.repeat) return;
    const next = chord(e);
    if (["Control", "Alt", "Shift", "Meta"].includes(e.key) && !pressed) {
      modifiers = next;
      return;
    }
    modifiers = "";
    if (pressed) {
      draft.shortcut += "+" + next.split("+").at(-1);
    } else {
      draft.shortcut = next;
    }
    pressed = e.code;
    recorded = true;
  }

  function release(e: KeyboardEvent) {
    if (pressed === e.code) pressed = "";
    if (modifiers && !e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey) {
      draft.shortcut = modifiers;
      modifiers = "";
    }
  }

  async function browse(folder: boolean) {
    working = true;
    const current = draft;
    try {
      const path = await pickLaunchTarget(folder, t(folder ? "launcher.pickFolderTitle" : "launcher.pickFileTitle"));
      if (path && current === actions.draft) current.target = path;
    } catch (err) {
      actions.error = err instanceof Error ? err.message : t("errors.operationFailed");
    } finally {
      working = false;
    }
  }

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

  function startEdit(act?: SavedAction) {
    if (!act || act.Id !== draft.id) actions.start(actionDraft(act));
    editor.scrollIntoView({ block: "start" });
  }

  async function runAction(act: SavedAction): Promise<void> {
    if (busy) return;
    working = true;
    try {
      await appStore.sendCommand("action.run", act.Id);
      appStore.showToast(t("controls.button.actionTriggered", { name: act.Name }));
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("studio.actions.runFailed"),
        true
      );
    } finally {
      working = false;
    }
  }

  async function deleteAction(act: SavedAction): Promise<void> {
    if (busy) return;
    working = true;
    try {
      await appStore.sendCommand("action.delete", act.Id);
      appStore.showToast(t("studio.actions.deleted", { name: act.Name }));
    } catch (err) {
      appStore.showToast(
        err instanceof Error ? hostError(null, err.message) : t("studio.actions.deleteFailed"),
        true
      );
    } finally {
      working = false;
    }
  }

  async function saveAction(e: Event): Promise<void> {
    e.preventDefault();
    if (busy || issue) return;
    const { name, target, shortcut } = draft;
    actions.error = "";
    if (!name.trim() || !target.trim()) {
      actions.error = t("studio.actions.formRequired");
      return;
    }
    actions.saving = true;
    try {
      const isUpdate = !!editingId;
      const action: SavedAction = {
        Id: editingId || newUuid(),
        Name: name.trim(),
        Target: target.trim(),
        Shortcut: shortcut.trim() ? normalize(shortcut) : null,
      };
      await appStore.sendCommand("action.save", null, null, { action });
      actions.replace(actions.pending ?? actionDraft());
      appStore.showToast(
        isUpdate
          ? t("automate.actionUpdated", { name: action.Name })
          : t("studio.actions.saved", { name: action.Name })
      );
    } catch (err) {
      actions.error =
        err instanceof Error ? hostError(null, err.message) : t("studio.actions.saveFailed");
    } finally {
      actions.saving = false;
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
            <div class="item-card__body">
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
            </div>

            <div class="item-card__actions">
              <button
                type="button"
                class="btn btn--soft btn--sm"
                disabled={busy}
                onclick={() => void runAction(act)}
              >
                <Icon name="play" size="sm" />
                <span>{t("studio.actions.run")}</span>
              </button>
              <button
                type="button"
                class="btn btn--ghost btn--icon btn--sm"
                title={t("common.edit")}
                aria-label={`${t("common.edit")} ${act.Name}`}
                disabled={busy}
                onclick={() => startEdit(act)}
              >
                <Icon name="edit" size="sm" />
              </button>
              <PinButton iconOnly kind="action" target={act.Id} displayTitle={act.Name} />
              <button
                type="button"
                class={[
                  "btn",
                  deleteConfirm.isArmed(act.Id) ? "btn--danger btn--sm" : "btn--ghost btn--icon btn--sm",
                ]}
                title={t("studio.actions.deleteTitle")}
                aria-label={t("common.deleteNamed", { name: act.Name })}
                disabled={busy || editingId === act.Id || actions.pending?.id === act.Id}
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

  <article class="panel" bind:this={editor}>
    <div class="form-actions">
      <h3 class="panel__title">{editingId ? t("automate.editAction") : t("studio.actions.addTitle")}</h3>
      {#if editingId}
        <button class="btn" disabled={busy} onclick={() => startEdit()}>＋ {t("sceneEditor.newAction")}</button>
      {/if}
    </div>
    <form onsubmit={saveAction}>
      <fieldset class="action-form" disabled={busy}>
        <label class="field">
          <span class="field__label">{t("studio.actions.name")}</span>
          <input class="input" maxlength="100" placeholder={t("studio.actions.namePlaceholder")} bind:value={draft.name} />
        </label>
        <label class="field">
          <span class="field__label">{t("studio.actions.target")}</span>
          <input class="input mono-input" maxlength="2048" placeholder={t("launcher.manualEntry")} bind:value={draft.target} />
        </label>
        <div class="form-actions">
          <button type="button" class="btn" onclick={() => tab = "apps"}>{t("launcher.tabApps")}</button>
          <button type="button" class="btn" onclick={() => tab = "settings"}>{t("launcher.tabSettings")}</button>
          <button type="button" class="btn" onclick={() => browse(false)}>{t("launcher.chooseFile")}</button>
          <button type="button" class="btn" onclick={() => browse(true)}>{t("launcher.chooseFolder")}</button>
        </div>
        <span class="field__label">{t("studio.actions.shortcut")}</span>
        {#if manual}
          <input class="input mono-input" aria-label={t("studio.actions.shortcut")} maxlength="100" bind:value={draft.shortcut} />
        {:else}
          <button type="button" class="btn capture" aria-label={t("sceneEditor.press")}
            onkeydown={capture} onkeyup={release}
            onblur={() => { pressed = ""; modifiers = ""; recorded = false; }}>
            {#each (modifiers || draft.shortcut).split("+").filter(Boolean) as key}
              <span class="keycap">{key}</span>
            {:else}
              {t("sceneEditor.press")}
            {/each}
          </button>
        {/if}
        <div class="form-actions">
          <button type="button" class="btn btn--ghost" onclick={() => manual = !manual}>
            {manual ? t("sceneEditor.press") : t("sceneEditor.manual")}
          </button>
          <button type="button" class="btn btn--ghost" onclick={() => draft.shortcut = ""}>{t("common.clear")}</button>
        </div>
        {#if issue}<span class="notice-inline notice-inline--danger" role="alert">{t(`sceneEditor.${issue}`)}</span>{/if}
        {#if actions.error}<span class="notice-inline notice-inline--danger" role="alert">{actions.error}</span>{/if}
        {#if actions.pending}<strong>{t("sceneEditor.dirty")}</strong>{/if}
        <div class="form-actions">
          <button type="submit" class="btn btn--primary" disabled={!!issue}>
            {actions.pending ? t("common.save") : editingId ? t("automate.updateAction") : t("studio.actions.save")}
          </button>
          {#if actions.pending}
            <button type="button" class="btn" onclick={() => actions.replace()}>{t("sceneEditor.discard")}</button>
            <button type="button" class="btn" onclick={() => actions.pending = null}>{t("sceneEditor.continue")}</button>
          {:else if editingId || actions.dirty}
            <button type="button" class="btn" onclick={() => actions.replace(actionDraft())}>{t("common.cancel")}</button>
          {/if}
        </div>
      </fieldset>
    </form>
  </article>
</div>

{#if tab}
  <LaunchPicker current={draft.target} initialTab={tab} onClose={() => tab = null}
    onPick={choice => {
      draft.target = choice.Target;
      if (!draft.name.trim()) draft.name = choice.Name;
      tab = null;
    }} />
{/if}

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
    padding: 10px 10px 10px 14px;
    border-radius: var(--radius-control);
    background: var(--bg-nested);
    border: 1px solid var(--border-subtle);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
  }

  .item-card__body {
    flex: 1 1 96px;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .item-card.is-editing {
    border-color: var(--accent);
  }

  .item-card__title {
    overflow-wrap: anywhere;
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

  .keycap { max-width: 100%; overflow: hidden; }
  .capture { flex-wrap: wrap; height: auto; white-space: normal; overflow-wrap: anywhere; }
  .action-form button, .form-actions button { min-height: 40px; }
  .action-form {
    border: none;
    min-width: 0;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .form-actions {
    flex-wrap: wrap;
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
