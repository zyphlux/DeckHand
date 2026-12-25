<script lang="ts">
  import { appIcon } from "$lib/api/launcher";
  import Icon from "$lib/icons/Icon.svelte";

  interface Props {
    target: string | null | undefined;
    /** Rendered edge in px. */
    size?: number;
    /** Glyph shown while loading or when the target has no shell icon. */
    fallback?: string;
    /** Defer the request until the icon scrolls into view (long lists). */
    lazy?: boolean;
  }

  let { target, size = 32, fallback = "launch", lazy = false }: Props = $props();

  let el = $state<HTMLSpanElement | null>(null);
  let visible = $state(false);
  let src = $state<string | null>(null);

  $effect(() => {
    if (!lazy) {
      visible = true;
      return;
    }
    const node = el;
    if (!node || typeof IntersectionObserver === "undefined") {
      visible = true;
      return;
    }
    const io = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          visible = true;
          io.disconnect();
        }
      },
      { rootMargin: "160px" }
    );
    io.observe(node);
    return () => io.disconnect();
  });

  $effect(() => {
    const key = target;
    src = null;
    if (!visible || !key) return;
    let live = true;
    void appIcon(key).then((url) => {
      if (live) src = url;
    });
    return () => {
      live = false;
    };
  });

  const glyph = $derived(size >= 28 ? "md" : "sm");
</script>

<span bind:this={el} class="app-icon" style="--app-icon-size: {size}px" aria-hidden="true">
  {#if src}
    <img {src} alt="" width={size} height={size} draggable="false" />
  {:else}
    <Icon name={fallback} size={glyph} />
  {/if}
</span>

<style>
  .app-icon {
    width: var(--app-icon-size);
    height: var(--app-icon-size);
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: currentColor;
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    image-rendering: auto;
  }
</style>
