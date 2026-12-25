<script lang="ts">
  interface Props {
    size?: number;
    hideXs?: boolean;
  }

  let { size = 24, hideXs = false }: Props = $props();
</script>

<span class={["brand-mark", { "brand-mark--hide-xs": hideXs }]} aria-hidden="true">
  <svg viewBox="0 0 28 28" width={size} height={size} fill="none">
    <rect
      x="1"
      y="1"
      width="26"
      height="26"
      rx="6"
      fill="var(--bg-inset)"
      stroke="var(--border-strong)"
      stroke-width="1.2"
    />
    <rect x="5" y="5" width="7.5" height="7.5" rx="2" fill="var(--text-muted)" opacity="0.55" />
    <rect x="15.5" y="5" width="7.5" height="7.5" rx="2" fill="var(--accent)" />
    <rect x="5" y="15.5" width="7.5" height="7.5" rx="2" fill="var(--text-muted)" opacity="0.55" />
    <rect x="15.5" y="15.5" width="7.5" height="7.5" rx="2" fill="var(--text-muted)" opacity="0.55" />
  </svg>
</span>

<style>
  .brand-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    flex-shrink: 0;
  }

  @media (max-width: 540px) {
    .brand-mark--hide-xs {
      display: none;
    }
  }
</style>
