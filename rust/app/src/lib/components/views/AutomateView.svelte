<script lang="ts">
  import { appStore } from "$lib/state/app.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { runs, describe, runScene } from "$lib/state/scene-run.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import ViewTopBar from "$lib/components/shell/ViewTopBar.svelte";
  import ScenesSection from "$lib/components/studio/ScenesSection.svelte";
  import ActionsSection from "$lib/components/studio/ActionsSection.svelte";

  let scrollEl: HTMLDivElement | undefined = $state();
  let query = $state("");

  $effect(() => {
    const sec = appStore.activeSection;
    void appStore.navigationSeq;
    const el = scrollEl;
    if (!el || !sec) return;
    if (sec === "scenes" || sec === "actions") {
      const target = el.querySelector<HTMLElement>(`#automate-${sec}`);
      if (target) {
        queueMicrotask(() => target.scrollIntoView({ behavior: "smooth", block: "start" }));
      }
    }
  });
</script>

<section class="automate-view" aria-label={t("automate.title")}>
  <ViewTopBar title={t("automate.title")}>
    {#snippet actions()}
      <div class="search-box">
        <span class="search-box__icon" aria-hidden="true">
          <Icon name="search" size="xs" />
        </span>
        <input
          class="search-box__input"
          type="search"
          placeholder={t("automate.searchPlaceholder")}
          aria-label={t("automate.searchAria")}
          bind:value={query}
        />
        {#if query.length > 0}
          <button
            type="button"
            class="search-box__clear"
            aria-label={t("common.clear")}
            onclick={() => (query = "")}
          >
            <Icon name="close" size="xs" />
          </button>
        {/if}
      </div>
    {/snippet}
  </ViewTopBar>

  {#if runs.last}
    {const result = $derived(runs.last)}
    <div class={["result", { "failed": !!result.reason }]} role="status">
      <span>{describe(result)}</span>
      {#if result.reason && result.completed !== null && result.completed < result.scene.Steps.length}
        <button class="btn" disabled={runs.busy} onclick={() => runScene(result.scene, result.completed ?? 0)}>
          {t("sceneEditor.retry")}
        </button>
      {/if}
      <button class="btn btn--ghost" onclick={() => runs.last = null}>{t("common.close")}</button>
    </div>
  {/if}

  <div bind:this={scrollEl} class="automate-scroll">
    <div class="automate-content">
      {#if appStore.hostError}
        <div class="advisory advisory--danger" role="alert">
          <Icon name="alert" size="sm" />
          <span>{appStore.hostError}</span>
        </div>
      {/if}

      {#if !appStore.devices}
        <div class="loading-box">{t("studio.loadingDevices")}</div>
      {:else}
        <section id="automate-scenes" class="auto-section" aria-labelledby="heading-scenes">
          <h2 id="heading-scenes" class="section-heading">{t("studio.sections.scenes.title")}</h2>
          <ScenesSection devices={appStore.devices} filter={query} />
        </section>

        <section id="automate-actions" class="auto-section" aria-labelledby="heading-actions">
          <h2 id="heading-actions" class="section-heading">{t("studio.sections.actions.title")}</h2>
          <ActionsSection devices={appStore.devices} filter={query} />
        </section>
      {/if}
    </div>
  </div>
</section>

<style>
  .result {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    background: var(--bg-raised);
    border-left: 3px solid var(--accent);
    padding: 6px 16px;
    max-height: 35%;
    overflow: auto;
  }
  .result.failed { border-color: var(--ochre); }
  .result span { flex: 1 1 18rem; overflow-wrap: anywhere; }
  .result button { min-height: 40px; }
  .automate-view {
    flex: 1;
    min-height: 0;
    width: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-canvas);
    overflow: hidden;
  }

  .search-box {
    position: relative;
    display: flex;
    align-items: center;
    width: 196px;
    max-width: 42vw;
  }

  .search-box__icon {
    position: absolute;
    left: 8px;
    display: inline-flex;
    color: var(--text-muted);
    pointer-events: none;
  }

  .search-box__input {
    width: 100%;
    height: 30px;
    padding: 0 26px 0 26px;
    border-radius: 6px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-nested);
    color: var(--text-primary);
    font-size: var(--type-caption);
  }

  .search-box__input:focus {
    outline: none;
    border-color: var(--accent);
  }

  .search-box__clear {
    position: absolute;
    right: 4px;
    width: 22px;
    height: 22px;
    border-radius: 4px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
  }

  .search-box__clear:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .automate-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
  }

  .automate-content {
    max-width: var(--content-max);
    margin: 0 auto;
    padding: var(--content-pad) var(--content-pad) 36px;
    display: flex;
    flex-direction: column;
    gap: 24px;
  }

  .auto-section {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .section-heading {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    color: var(--text-primary);
    line-height: 1.25;
  }

  .loading-box {
    padding: 40px 0;
    text-align: center;
    color: var(--text-muted);
    font-size: var(--type-caption);
  }

  @media (max-width: 540px) {
    .automate-content {
      padding: 12px 12px 28px;
      gap: 20px;
    }

    .search-box {
      width: 150px;
    }
  }
</style>
