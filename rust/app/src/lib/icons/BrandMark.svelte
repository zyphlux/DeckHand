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
    <!-- Same three-fader mark as deckhand.ico, recoloured from theme tokens. -->
    <rect x="6.7" y="5.5" width="1.6" height="17" rx="0.8" fill="var(--text-muted)" opacity="0.4" />
    <rect x="13.2" y="5.5" width="1.6" height="17" rx="0.8" fill="var(--text-muted)" opacity="0.4" />
    <rect x="19.7" y="5.5" width="1.6" height="17" rx="0.8" fill="var(--text-muted)" opacity="0.4" />
    <rect x="4.5" y="15" width="6" height="4.5" rx="1.5" fill="var(--text-primary)" opacity="0.85" />
    <rect x="11" y="6.5" width="6" height="4.5" rx="1.5" fill="var(--accent-solid)" />
    <rect x="17.5" y="10.75" width="6" height="4.5" rx="1.5" fill="var(--ochre)" />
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
