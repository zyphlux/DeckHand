<script lang="ts">
  import { appStore } from "$lib/state/app.svelte";
  import BrandMark from "$lib/icons/BrandMark.svelte";
  import Icon from "$lib/icons/Icon.svelte";
  import AudioSection from "$lib/components/studio/AudioSection.svelte";
  import DisplaysSection from "$lib/components/studio/DisplaysSection.svelte";
  import ActionsSection from "$lib/components/studio/ActionsSection.svelte";
  import PhonesSection from "$lib/components/studio/PhonesSection.svelte";
  import PerformanceSection from "$lib/components/studio/PerformanceSection.svelte";
  import ScenesSection from "$lib/components/studio/ScenesSection.svelte";

  type SectionKey = "audio" | "displays" | "actions" | "phones" | "performance" | "scenes";

  interface SectionInfo {
    key: SectionKey;
    title: string;
    shortTitle: string;
    desc: string;
    icon: string;
  }

  const SECTIONS: readonly SectionInfo[] = [
    {
      key: "audio",
      title: "音频",
      shortTitle: "音频",
      desc: "管理默认输入输出设备、主音量与通信设备跟随。",
      icon: "output-volume",
    },
    {
      key: "displays",
      title: "显示器",
      shortTitle: "显示器",
      desc: "独立调整每块屏幕的 DDC/CI 硬件亮度与 HDR 下 SDR 内容亮度。",
      icon: "display-sdr",
    },
    {
      key: "actions",
      title: "快捷操作",
      shortTitle: "操作",
      desc: "把常用程序、文件与快捷键保存并固定到控制面。",
      icon: "action",
    },
    {
      key: "phones",
      title: "手机与设备",
      shortTitle: "设备",
      desc: "通过蓝牙音频接收手机声音，管理已配对设备连接。",
      icon: "phone",
    },
    {
      key: "performance",
      title: "性能",
      shortTitle: "性能",
      desc: "查看处理器、内存与活动网络接口的实时运行状态。",
      icon: "performance",
    },
    {
      key: "scenes",
      title: "场景",
      shortTitle: "场景",
      desc: "一键保存并切换整套音频、显示器与快捷操作配置。",
      icon: "scene",
    },
  ] as const;

  let activeSection = $state<SectionKey>("audio");
  let refreshing = $state(false);

  $effect(() => {
    if (typeof window === "undefined") return;
    const param = new URLSearchParams(window.location.search).get("section");
    if (param && SECTIONS.some((s) => s.key === param)) {
      activeSection = param as SectionKey;
    }
  });

  const currentSection = $derived(
    SECTIONS.find((s) => s.key === activeSection) ?? SECTIONS[0]
  );
  const sectionItems = $derived(
    SECTIONS.map((sec) => ({
      sec,
      active: sec.key === activeSection,
    }))
  );

  async function handleRefresh(): Promise<void> {
    if (refreshing) return;
    refreshing = true;
    await appStore.refreshState();
    refreshing = false;
    if (!appStore.hostError) {
      appStore.showToast("已刷新主机状态");
    }
  }
</script>

<svelte:head>
  <title>DeckHand · {currentSection.title}</title>
</svelte:head>

<section class="studio-shell" aria-label="工作室">
  <aside class="studio-sidebar">
    <div>
      <div class="studio-brand">
        <BrandMark size={26} />
        <div>
          <div class="studio-brand__name">DeckHand</div>
          <div class="studio-brand__sub">工作室</div>
        </div>
      </div>

      <nav class="studio-nav" aria-label="工作室分类">
        {#each sectionItems as { sec, active } (sec.key)}
          <button
            type="button"
            class={["nav-item", { "is-active": active }]}
            aria-current={active ? "page" : undefined}
            onclick={() => (activeSection = sec.key)}
          >
            <span class="nav-item__icon">
              <Icon name={sec.icon} />
            </span>
            <span>{sec.title}</span>
          </button>
        {/each}
      </nav>
    </div>

    <div class="studio-sidebar__foot">
      <div class="host-status-box">
        <div class="host-status-line">
          <span
            class={[
              "status-dot",
              {
                "status-dot--danger": !appStore.connected && !appStore.loading,
                "status-dot--warn": appStore.loading,
              },
            ]}
            aria-hidden="true"
          ></span>
          <span>
            {appStore.loading ? "正在连接" : appStore.connected ? "主机在线" : "主机离线"}
          </span>
        </div>
        <div class="host-status-time tabular">更新于 {appStore.observedText}</div>
      </div>

      <button type="button" class="btn" onclick={() => appStore.toggleTheme()}>
        <Icon name={appStore.theme === "dark" ? "sun" : "moon"} size="sm" />
        <span>{appStore.theme === "dark" ? "浅色主题" : "深色主题"}</span>
      </button>
    </div>
  </aside>

  <div class="studio-main">
    <nav class="studio-compact-nav" aria-label="工作室分类">
      {#each sectionItems as { sec, active } (sec.key)}
        <button
          type="button"
          class={[
            "btn",
            "compact-tab",
            {
              "btn--primary": active,
              "btn--ghost": !active,
            },
          ]}
          aria-current={active ? "page" : undefined}
          onclick={() => (activeSection = sec.key)}
        >
          {sec.shortTitle}
        </button>
      {/each}
    </nav>

    <div class="studio-content">
      <header class="studio-header">
        <div>
          <h1 class="studio-header__title">{currentSection.title}</h1>
          <p class="studio-header__desc">{currentSection.desc}</p>
        </div>

        <div class="studio-header__actions">
          <button
            type="button"
            class="btn"
            disabled={refreshing}
            onclick={() => void handleRefresh()}
          >
            <Icon name="refresh" size="sm" />
            <span>{refreshing ? "刷新中…" : "刷新"}</span>
          </button>

          <a
            href="/flyout"
            class="btn btn--ghost btn--icon"
            title="托盘快速控制"
            aria-label="托盘快速控制"
          >
            <Icon name="flyout" />
          </a>

          <button
            type="button"
            class="btn btn--ghost btn--icon studio-header-theme"
            title="切换深浅主题"
            aria-label="切换深浅主题"
            onclick={() => appStore.toggleTheme()}
          >
            <Icon name={appStore.theme === "dark" ? "sun" : "moon"} />
          </button>

          <a href="/" class="btn btn--primary">
            <Icon name="scene" size="sm" />
            <span>控制面</span>
          </a>
        </div>
      </header>

      {#if appStore.hostError}
        <div class="advisory advisory--danger" role="alert">
          <Icon name="alert" size="sm" />
          <span>{appStore.hostError}</span>
        </div>
      {/if}

      {#if activeSection === "performance"}
        <PerformanceSection />
      {:else if !appStore.devices}
        <div class="loading-box">正在读取主机设备状态…</div>
      {:else if activeSection === "audio"}
        <AudioSection devices={appStore.devices} />
      {:else if activeSection === "displays"}
        <DisplaysSection devices={appStore.devices} />
      {:else if activeSection === "actions"}
        <ActionsSection devices={appStore.devices} />
      {:else if activeSection === "phones"}
        <PhonesSection devices={appStore.devices} />
      {:else if activeSection === "scenes"}
        <ScenesSection devices={appStore.devices} />
      {/if}
    </div>
  </div>
</section>

<style>
  .studio-shell {
    flex: 1;
    min-height: 0;
    width: 100%;
    display: flex;
    flex-direction: row;
    background: var(--bg-canvas);
  }

  .studio-sidebar {
    width: 224px;
    flex-shrink: 0;
    background: var(--bg-surface);
    border-right: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    padding: var(--sp-4) var(--sp-3);
    overflow-y: auto;
  }

  .studio-brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 6px var(--sp-4);
  }

  .studio-brand__name {
    font-family: var(--font-display);
    font-size: 17px;
    font-weight: 600;
    line-height: 1.1;
  }

  .studio-brand__sub {
    font-size: var(--type-caption);
    color: var(--text-muted);
  }

  .studio-nav {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .nav-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: var(--touch-min);
    padding: 0 12px;
    border-radius: var(--radius-control);
    color: var(--text-secondary);
    font-size: var(--type-body);
    font-weight: 500;
    text-align: left;
    transition: background-color var(--dur-snap) var(--ease-snap),
                color var(--dur-snap) var(--ease-snap);
  }

  .nav-item:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .nav-item.is-active {
    background: var(--accent-tint);
    color: var(--text-primary);
  }

  .nav-item.is-active::before {
    content: "";
    position: absolute;
    left: 0;
    top: 8px;
    bottom: 8px;
    width: 3px;
    border-radius: 0 2px 2px 0;
    background: var(--accent);
  }

  .nav-item__icon {
    display: inline-flex;
  }

  .nav-item.is-active .nav-item__icon {
    color: var(--accent);
  }

  .studio-sidebar__foot {
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
    padding-top: var(--sp-3);
    border-top: 1px solid var(--border-subtle);
  }

  .host-status-box {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 0 6px;
  }

  .host-status-line {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: var(--type-caption);
    font-weight: 500;
    color: var(--text-primary);
  }

  .host-status-time {
    font-size: var(--type-micro);
    color: var(--text-muted);
    padding-left: 14px;
  }

  .studio-main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }

  .studio-compact-nav {
    display: none;
    align-items: center;
    gap: 4px;
    padding: var(--sp-2) var(--sp-3);
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-subtle);
    overflow-x: auto;
    scrollbar-width: none;
    flex-shrink: 0;
  }

  .studio-compact-nav::-webkit-scrollbar {
    display: none;
  }

  .compact-tab {
    flex-shrink: 0;
  }

  .studio-header-theme {
    display: none;
  }

  .studio-content {
    width: 100%;
    max-width: 1040px;
    padding: var(--sp-5) var(--sp-6) var(--sp-6);
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
  }

  .studio-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--sp-3);
    flex-wrap: wrap;
  }

  .studio-header__title {
    margin: 0;
    font-size: var(--type-title);
    font-weight: 600;
    line-height: 1.25;
  }

  .studio-header__desc {
    margin: 4px 0 0;
    font-size: var(--type-body);
    color: var(--text-secondary);
  }

  .studio-header__actions {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    flex-wrap: wrap;
  }

  .loading-box {
    padding: 36px 0;
    text-align: center;
    color: var(--text-secondary);
  }

  @media (max-width: 859px) {
    .studio-shell {
      flex-direction: column;
    }

    .studio-sidebar {
      display: none;
    }

    .studio-compact-nav {
      display: flex;
    }

    .studio-header-theme {
      display: inline-flex;
    }

    .studio-content {
      padding: var(--sp-4);
    }
  }

  @media (max-width: 540px) {
    .studio-content {
      padding: var(--sp-3);
      gap: var(--sp-3);
    }
  }
</style>
