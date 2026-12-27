/**
 * App-scoped singleton write coordinator and write-behind registry for 0–100
 * numeric controls (Fader, SliderControl, MixerRow).
 */
import { hostError, t } from "$lib/i18n/index.svelte";
import { appStore } from "$lib/state/app.svelte";
import {
  createWriteCoordinator,
  type CoalescedWriter,
  type CoalescedWriterOptions,
  type WriteCoordinator,
} from "./coalesced-write";

let lifecycleAttached = false;

function isWindowAlive(): boolean {
  if (typeof window === "undefined" || typeof document === "undefined") {
    return false;
  }
  if (!appStore.isInitialized) {
    return false;
  }
  return document.visibilityState !== "hidden";
}

export const numericWriteRegistry: WriteCoordinator = createWriteCoordinator({
  send: (command, resourceId, value) => appStore.writeNumeric(command, resourceId, value),
  isWindowAlive,
  onWriteBehindError: (err) => {
    const detail =
      err instanceof Error && err.message
        ? hostError(null, err.message)
        : t("controls.slider.writeFailed");
    appStore.showToast(detail, true);
  },
});

function ensureLifecycleAttached(): void {
  if (lifecycleAttached) return;
  if (typeof window === "undefined" || typeof document === "undefined") return;
  lifecycleAttached = true;
  numericWriteRegistry.attachLifecycle(window, document);
}

export function createNumericWriter(options: CoalescedWriterOptions): CoalescedWriter {
  ensureLifecycleAttached();
  return numericWriteRegistry.createWriter(options);
}
