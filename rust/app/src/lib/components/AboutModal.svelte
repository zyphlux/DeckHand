<script lang="ts">
  import { appStore } from "$lib/state/app.svelte";
  import BrandMark from "$lib/icons/BrandMark.svelte";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    onClose: () => void;
  }

  let { onClose }: Props = $props();

  function handleKeyDown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      onClose();
    }
  }
</script>

<svelte:window onkeydown={handleKeyDown} />

<div class="modal-backdrop">
  <button type="button" class="modal-dismiss" aria-label="关闭关于窗口" onclick={onClose}></button>

  <div class="about-modal" role="dialog" aria-modal="true" aria-labelledby="about-title">
    <div class="about-head">
      <div class="about-brand">
        <BrandMark size={24} />
        <div>
          <h2 id="about-title" class="about-title">DeckHand</h2>
          <div class="about-sub">Windows 11 桌面快速控制面板</div>
        </div>
      </div>

      <button type="button" class="icon-close" aria-label="关闭" onclick={onClose}>
        <Icon name="close" size="sm" />
      </button>
    </div>

    <div class="about-meta">
      <div class="about-row">
        <span class="about-key">主机状态</span>
        <span class="about-val">{appStore.connected ? "在线" : "离线"}</span>
      </div>
      <div class="about-row">
        <span class="about-key">最近同步</span>
        <span class="about-val tabular">{appStore.observedText}</span>
      </div>
      <div class="about-row">
        <span class="about-key">协议版本</span>
        <span class="about-val tabular">local-ipc v1.2</span>
      </div>
    </div>
  </div>
</div>

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
    background: rgba(0, 0, 0, 0.5);
  }

  .modal-dismiss {
    position: fixed;
    inset: 0;
    z-index: 0;
    cursor: default;
  }

  .about-modal {
    position: relative;
    z-index: 1;
    width: min(320px, 100%);
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-panel);
    box-shadow: var(--elev-float);
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .about-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .about-brand {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .about-title {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    line-height: 1.2;
  }

  .about-sub {
    font-size: var(--type-micro);
    color: var(--text-muted);
  }

  .icon-close {
    width: 30px;
    height: 30px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
  }

  .icon-close:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .about-meta {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-top: 10px;
    border-top: 1px solid var(--border-subtle);
  }

  .about-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: var(--type-caption);
  }

  .about-key {
    color: var(--text-muted);
  }

  .about-val {
    color: var(--text-primary);
    font-weight: 500;
  }
</style>
