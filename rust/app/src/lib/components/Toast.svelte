<script lang="ts">
  import { appStore, type ToastAction } from "$lib/state/app.svelte";

  function handleActionClick(action: ToastAction): void {
    const fn = action.onClick;
    appStore.dismissToast();
    fn();
  }
</script>

<div
  class={[
    "toast",
    {
      "is-visible": appStore.toastVisible,
      "is-error": appStore.toastError,
      "has-action": appStore.toastVisible && appStore.toastActions.length > 0,
    },
  ]}
  role="status"
  aria-live="polite"
>
  <span class="toast__message">{appStore.toastMessage}</span>
  {#if appStore.toastActions.length > 0}
    <div class="toast__actions">
      {#each appStore.toastActions as act, i (act.label + i)}
        <button
          type="button"
          class={["toast__action", { "toast__action--primary": i === 0 && appStore.toastActions.length > 1 }]}
          onclick={() => handleActionClick(act)}
        >
          {act.label}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .toast {
    position: fixed;
    left: 50%;
    bottom: 16px;
    transform: translateX(-50%) translateY(12px);
    display: inline-flex;
    align-items: center;
    gap: 10px;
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
    z-index: 70;
    max-width: min(94vw, 520px);
    transition: opacity var(--dur-snap) var(--ease-snap),
                transform var(--dur-snap) var(--ease-snap);
  }

  .toast.is-visible {
    opacity: 1;
    transform: translateX(-50%) translateY(0);
  }

  .toast.has-action {
    pointer-events: auto;
    padding-right: 10px;
  }

  .toast.is-error {
    border-color: var(--danger);
    color: var(--danger);
  }

  .toast__message {
    min-width: 0;
    line-height: 1.35;
  }

  .toast__actions {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .toast__action {
    flex-shrink: 0;
    min-height: 28px;
    padding: 0 10px;
    border-radius: 5px;
    background: var(--accent-tint);
    color: var(--accent);
    font-size: var(--type-caption);
    font-weight: 600;
    white-space: nowrap;
    transition:
      background-color var(--dur-snap) var(--ease-snap),
      color var(--dur-snap) var(--ease-snap);
  }

  .toast__action--primary {
    background: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  .toast__action:hover {
    background: var(--accent-solid);
    color: var(--accent-on-solid);
  }

  .toast__action--primary:hover {
    background: var(--accent-solid-hover);
  }

  .toast.is-error .toast__action {
    background: var(--danger-tint);
    color: var(--danger);
  }

  .toast.is-error .toast__action:hover {
    background: var(--danger);
    color: #FFFFFF;
  }
</style>
