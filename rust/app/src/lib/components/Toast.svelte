<script lang="ts">
  import { appStore } from "$lib/state/app.svelte";
</script>

<div
  class={[
    "toast",
    {
      "is-visible": appStore.toastVisible,
      "is-error": appStore.toastError,
    },
  ]}
  role="status"
  aria-live="polite"
>
  {appStore.toastMessage}
</div>

<style>
  .toast {
    position: fixed;
    left: 50%;
    bottom: 16px;
    transform: translateX(-50%) translateY(12px);
    padding: 8px 14px;
    border-radius: var(--radius-control);
    background: var(--bg-raised);
    border: 1px solid var(--border-strong);
    box-shadow: var(--elev-float);
    color: var(--text-primary);
    font-size: var(--type-caption);
    font-weight: 500;
    opacity: 0;
    pointer-events: none;
    z-index: 60;
    max-width: min(92vw, 440px);
    text-align: center;
    transition: opacity var(--dur-snap) var(--ease-snap),
                transform var(--dur-snap) var(--ease-snap);
  }

  .toast.is-visible {
    opacity: 1;
    transform: translateX(-50%) translateY(0);
  }

  .toast.is-error {
    border-color: var(--danger);
    color: var(--danger);
  }
</style>
