<script lang="ts">
  import type { DeckPage } from "$lib/api/types";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    pages: DeckPage[];
    activePageId: string;
    homePageId: string;
    editing: boolean;
    onSelectPage: (id: string, dir: "next" | "prev" | null) => void;
    onAddPage?: () => void;
    onOpenPageSettings?: () => void;
  }

  let {
    pages,
    activePageId,
    homePageId,
    editing,
    onSelectPage,
    onAddPage,
    onOpenPageSettings,
  }: Props = $props();

  const currentIndex = $derived(pages.findIndex((p) => p.Id === activePageId));
  const canPrev = $derived(currentIndex > 0);
  const canNext = $derived(currentIndex >= 0 && currentIndex < pages.length - 1);
  const pageItems = $derived(
    pages.map((page) => ({
      page,
      active: page.Id === activePageId,
      isHome: page.Id === homePageId,
    }))
  );

  function selectById(nextId: string): void {
    if (nextId === activePageId) return;
    const oldIdx = currentIndex;
    const newIdx = pages.findIndex((p) => p.Id === nextId);
    const dir = oldIdx >= 0 && newIdx >= 0 ? (newIdx > oldIdx ? "next" : "prev") : null;
    onSelectPage(nextId, dir);
  }

  function stepPage(delta: -1 | 1): void {
    const next = pages[currentIndex + delta];
    if (!next) return;
    onSelectPage(next.Id, delta > 0 ? "next" : "prev");
  }
</script>

<div class="page-strip">
  {#if pages.length > 1}
    <button
      type="button"
      class="btn btn--ghost btn--icon page-step-btn"
      title="上一页"
      aria-label="上一页"
      disabled={!canPrev}
      onclick={() => stepPage(-1)}
    >
      <Icon name="chevron-left" size="sm" />
    </button>
  {/if}

  <nav class="page-tabs" aria-label="控制面页面">
    {#each pageItems as { page, active, isHome } (page.Id)}
      <button
        type="button"
        class={["page-tab", { "is-active": active }]}
        aria-pressed={active}
        title={isHome ? "启动主页" : undefined}
        onclick={() => selectById(page.Id)}
      >
        {#if isHome}
          <span class="home-dot" aria-hidden="true">
            <Icon name="home" size="sm" />
          </span>
        {/if}
        <span>{page.Name}</span>
      </button>
    {/each}
  </nav>

  {#if pages.length > 1}
    <button
      type="button"
      class="btn btn--ghost btn--icon page-step-btn"
      title="下一页"
      aria-label="下一页"
      disabled={!canNext}
      onclick={() => stepPage(1)}
    >
      <Icon name="chevron-right" size="sm" />
    </button>
  {/if}

  {#if editing}
    <button
      type="button"
      class="btn btn--ghost btn--icon-sm"
      title="新建控制页"
      aria-label="新建控制页"
      onclick={() => onAddPage?.()}
    >
      <Icon name="plus" size="sm" />
      <span class="label-hide-sm">页面</span>
    </button>

    <button
      type="button"
      class="btn btn--ghost btn--icon-sm"
      title="当前页面设置"
      aria-label="当前页面设置"
      onclick={() => onOpenPageSettings?.()}
    >
      <Icon name="settings" size="sm" />
      <span class="label-hide-sm">页面设置</span>
    </button>
  {/if}
</div>

<style>
  .page-strip {
    display: flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
    flex: 1 1 auto;
  }

  .page-tabs {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 2px;
    max-width: 100%;
    min-width: 0;
    border-radius: var(--radius-control);
    background: var(--bg-inset);
    border: 1px solid var(--border-subtle);
    overflow-x: auto;
    scrollbar-width: none;
  }

  .page-tabs::-webkit-scrollbar {
    display: none;
  }

  .page-tab {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    min-height: var(--touch-min);
    padding: 0 12px;
    border-radius: 4px;
    font-size: var(--type-body);
    font-weight: 500;
    color: var(--text-secondary);
    white-space: nowrap;
    transition: background-color var(--dur-snap) var(--ease-snap),
                color var(--dur-snap) var(--ease-snap);
  }

  .page-tab:hover {
    color: var(--text-primary);
  }

  .page-tab.is-active {
    background: var(--bg-raised);
    color: var(--text-primary);
    box-shadow: inset 0 1px 0 var(--edge-highlight);
  }

  .home-dot {
    display: inline-flex;
    color: var(--text-muted);
  }

  .page-tab.is-active .home-dot {
    color: var(--accent);
  }

  @media (max-width: 680px) {
    .page-step-btn {
      display: none;
    }
  }

  @media (max-width: 540px) {
    .label-hide-sm {
      display: none;
    }

    .btn--icon-sm {
      width: var(--touch-min);
      min-width: var(--touch-min);
      padding: 0;
    }

    .page-tab {
      padding: 0 8px;
      font-size: 12px;
    }
  }
</style>
