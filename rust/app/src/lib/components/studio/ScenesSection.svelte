<script lang="ts">
  import type { DeviceState, SavedScene } from "$lib/api/types";
  import { buildSceneFromState } from "$lib/deck/rules";
  import { appStore } from "$lib/state/app.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    devices: DeviceState;
  }

  let { devices }: Props = $props();

  let sceneName = $state("");
  let selectedActionIds = $state<string[]>([]);
  let busy = $state(false);
  let formError = $state("");

  function toggleAction(id: string): void {
    if (selectedActionIds.includes(id)) {
      selectedActionIds = selectedActionIds.filter((x) => x !== id);
    } else {
      selectedActionIds = [...selectedActionIds, id];
    }
  }

  async function runScene(sc: SavedScene): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      const reply = await appStore.sendCommand("scene.run", sc.Id);
      const count = reply.Value !== null ? Math.round(reply.Value) : sc.Steps.length;
      appStore.showToast(`场景「${sc.Name}」已完成 ${count} 步`);
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "场景执行失败", true);
    } finally {
      busy = false;
    }
  }

  async function deleteScene(sc: SavedScene): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      await appStore.sendCommand("scene.delete", sc.Id);
      appStore.showToast(`已删除场景「${sc.Name}」`);
    } catch (err) {
      appStore.showToast(err instanceof Error ? err.message : "删除失败", true);
    } finally {
      busy = false;
    }
  }

  async function saveCurrentAsScene(e: Event): Promise<void> {
    e.preventDefault();
    formError = "";
    const trimmed = sceneName.trim();
    if (!trimmed) {
      formError = "请填写场景名称。";
      return;
    }
    busy = true;
    try {
      const extra = devices.Actions.filter((a) => selectedActionIds.includes(a.Id));
      const scene = buildSceneFromState(trimmed, devices, extra);
      await appStore.sendCommand("scene.save", null, null, { scene });
      sceneName = "";
      selectedActionIds = [];
      appStore.showToast(`已保存场景「${scene.Name}」`);
    } catch (err) {
      formError = err instanceof Error ? err.message : "保存场景失败";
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
        <h2 class="panel__title">手动场景</h2>
      </div>
      <span class="tag tag--violet">{devices.Scenes.length} 个</span>
    </div>

    {#if devices.WorkflowError}
      <div class="advisory advisory--danger" role="alert">
        <Icon name="alert" size="sm" />
        <span>{devices.WorkflowError}</span>
      </div>
    {/if}

    {#if devices.Scenes.length === 0}
      <p class="panel__prose">保存一组音频与亮度设置，一键切换工作、专注或夜间状态。</p>
    {:else}
      <div class="item-list">
        {#each devices.Scenes as sc (sc.Id)}
          <div class="item-card">
            <div class="item-card__head">
              <span class="item-card__title">{sc.Name}</span>
              <span class="tag tag--violet">{sc.Steps.length} 步</span>
            </div>

            <div class="item-card__actions">
              <button
                type="button"
                class="btn btn--primary"
                disabled={busy}
                onclick={() => void runScene(sc)}
              >
                <Icon name="play" size="sm" />
                <span>执行场景</span>
              </button>
              <button
                type="button"
                class="btn btn--ghost btn--icon"
                title="固定到控制面"
                aria-label="将 {sc.Name} 固定到控制面"
                onclick={() => void appStore.pinToDeck("scene", sc.Id, sc.Name)}
              >
                <Icon name="pin" size="sm" />
              </button>
              <button
                type="button"
                class="btn btn--ghost btn--icon"
                title="删除场景"
                aria-label="删除 {sc.Name}"
                disabled={busy}
                onclick={() => void deleteScene(sc)}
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
        <h2 class="panel__title">保存当前设置为场景</h2>
      </div>
    </div>

    <p class="panel__prose">
      记录当前已读取的音频输出、音量与显示器亮度。执行途中若某一步失败会停止后续步骤。
    </p>

    <form class="scene-form" onsubmit={saveCurrentAsScene}>
      <label class="field">
        <span class="field__label">场景名称</span>
        <input class="input" type="text" placeholder="例如：夜间护眼" bind:value={sceneName} />
      </label>

      {#if devices.Actions.length > 0}
        <div class="field">
          <span class="field__label">同时运行的快捷操作</span>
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

      <div>
        <button type="submit" class="btn btn--primary" disabled={busy}>
          <Icon name="check" size="sm" />
          <span>保存当前状态</span>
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
    color: var(--violet);
  }

  .panel__title {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }

  .panel__prose {
    margin: 0;
    color: var(--text-secondary);
    line-height: 1.55;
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
    gap: 6px;
  }

  .scene-form {
    display: flex;
    flex-direction: column;
    gap: 12px;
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
