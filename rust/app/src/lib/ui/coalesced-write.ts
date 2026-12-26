/**
 * Pure, framework-free coalesced numeric writer and write-behind registry for
 * 0–100 slider/fader controls.
 *
 * Keeps optimistic UI updates, revision guards against stale host replies,
 * immediate flushes on pointer release / blur / window hide, and component-
 * independent write-behind handoff on destroy so the final value is never lost.
 */

export const COALESCE_MS = 220;

export interface WriteTarget {
  readonly command: string;
  readonly resourceId: string | null;
}

export interface WindowEventTarget {
  addEventListener(type: string, listener: () => void): void;
  removeEventListener(type: string, listener: () => void): void;
}

export interface DocumentEventTarget {
  readonly visibilityState?: string;
  addEventListener(type: string, listener: () => void): void;
  removeEventListener(type: string, listener: () => void): void;
}

export type NumericSender = (
  command: string,
  resourceId: string | null,
  value: number
) => Promise<number | void>;

export interface CoalescedWriteSnapshot {
  readonly confirmed: number;
  readonly displayValue: number;
  readonly pending: boolean;
  readonly executing: boolean;
  readonly dragging: boolean;
  readonly unconfirmed: boolean;
  readonly hasError: boolean;
  readonly error: unknown;
}

export interface CoalescedWriterOptions {
  /** Wire command name (e.g. "audio.volume.set"). */
  command: string;
  /** Resource identifier (e.g. display ID, app ID, or null). */
  resourceId: string | null;
  /** Initial confirmed percentage (0–100). */
  initialValue?: number;
  /** Optional coalesce window override in milliseconds. */
  coalesceMs?: number;
  /** Called whenever the snapshot updates while the writer is alive. */
  onChange?: (snapshot: CoalescedWriteSnapshot) => void;
  /** Called when a write fails while the writer is alive and still on the same revision. */
  onError?: (error: unknown, confirmed: number) => void;
}

export interface CoalescedWriter {
  /** Latest immutable state snapshot. */
  readonly snapshot: CoalescedWriteSnapshot;
  /** Sync confirmed/display value from host state pushes when idle. */
  syncExternal(value: number): void;
  /** Schedule a coalesced write for a 0–100 value. */
  schedule(nextRaw: number): void;
  /** Mark the start of a pointer drag gesture. */
  beginDrag(): void;
  /** Mark the end of a pointer drag (pointerup / pointercancel) and flush immediately. */
  endDrag(): void;
  /** Flush any pending value immediately (keyboard blur, window blur/hide). */
  flush(): void;
  /** Destroy the writer, handing off any pending value to the write-behind registry. */
  destroy(): void;
}

export interface WriteCoordinatorOptions {
  /** Sends a 0–100 numeric command and returns the host-confirmed value (or void). */
  send: NumericSender;
  /** Default coalesce delay in milliseconds (defaults to 220). */
  coalesceMs?: number;
  /** Called when a write-behind request fails while a window is still alive. */
  onWriteBehindError?: (error: unknown, target: WriteTarget) => void;
  /** Predicate returning whether a UI window is still alive to surface write-behind errors. */
  isWindowAlive?: () => boolean;
}

export interface WriteCoordinator {
  createWriter(options: CoalescedWriterOptions): CoalescedWriter;
  /** Immediately flush every active writer that has a pending value. */
  flushAll(): void;
  /** Hand a pending write to the module-level write-behind registry (latest value wins per key). */
  handoff(command: string, resourceId: string | null, value: number): void;
  /** Attach blur / pagehide / visibilitychange listeners to flush all pending writers. */
  attachLifecycle(win?: WindowEventTarget, doc?: DocumentEventTarget): () => void;
  /** Number of currently mounted writers tracked by this coordinator. */
  readonly activeCount: number;
  /** Number of write channels currently queued or in-flight. */
  readonly pendingChannelCount: number;
}

export function clampPercent(raw: number): number {
  if (!Number.isFinite(raw)) return 0;
  return Math.max(0, Math.min(100, Math.round(raw)));
}

export function createIdleSnapshot(value = 0): CoalescedWriteSnapshot {
  const clamped = clampPercent(value);
  return {
    confirmed: clamped,
    displayValue: clamped,
    pending: false,
    executing: false,
    dragging: false,
    unconfirmed: false,
    hasError: false,
    error: null,
  };
}

export function writeTargetKey(command: string, resourceId: string | null): string {
  return resourceId === null ? `${command}\0\x01null` : `${command}\0\x02${resourceId}`;
}

interface QueuedWriteBehind {
  command: string;
  resourceId: string | null;
  value: number;
}

interface ChannelSlot {
  inFlight: Promise<void> | null;
  queuedBehind: QueuedWriteBehind | null;
  microtaskScheduled: boolean;
  waiters: number;
}

export function createWriteCoordinator(options: WriteCoordinatorOptions): WriteCoordinator {
  const defaultCoalesceMs = options.coalesceMs ?? COALESCE_MS;
  const activeWriters = new Set<{ flush: () => void }>();
  const channels = new Map<string, ChannelSlot>();
  let unloading = false;

  function getOrCreateSlot(key: string): ChannelSlot {
    let slot = channels.get(key);
    if (!slot) {
      slot = {
        inFlight: null,
        queuedBehind: null,
        microtaskScheduled: false,
        waiters: 0,
      };
      channels.set(key, slot);
    }
    return slot;
  }

  function cleanupSlot(key: string, slot: ChannelSlot): void {
    if (
      slot.inFlight === null &&
      slot.queuedBehind === null &&
      !slot.microtaskScheduled &&
      slot.waiters === 0
    ) {
      channels.delete(key);
    }
  }

  function reportWriteBehindError(err: unknown, target: WriteTarget): void {
    if (unloading) return;
    if (options.isWindowAlive && !options.isWindowAlive()) return;
    options.onWriteBehindError?.(err, target);
  }

  function scheduleWriteBehindDrain(key: string, slot: ChannelSlot): void {
    if (slot.inFlight !== null || slot.queuedBehind === null || slot.microtaskScheduled) {
      return;
    }
    // Defer to a microtask so multiple synchronous destroy/handoff calls for the
    // same key coalesce to the latest value before issuing one IPC write.
    slot.microtaskScheduled = true;
    void Promise.resolve().then(() => {
      slot.microtaskScheduled = false;
      void drainWriteBehind(key, slot);
    });
  }

  async function drainWriteBehind(key: string, slot: ChannelSlot): Promise<void> {
    if (slot.inFlight !== null) return;
    const item = slot.queuedBehind;
    if (!item) {
      cleanupSlot(key, slot);
      return;
    }
    slot.queuedBehind = null;

    let resolveDone!: () => void;
    const done = new Promise<void>((resolve) => {
      resolveDone = resolve;
    });
    slot.inFlight = done;

    try {
      await options.send(item.command, item.resourceId, item.value);
    } catch (err) {
      reportWriteBehindError(err, {
        command: item.command,
        resourceId: item.resourceId,
      });
    } finally {
      slot.inFlight = null;
      resolveDone();
      if (slot.queuedBehind !== null) {
        scheduleWriteBehindDrain(key, slot);
      } else {
        cleanupSlot(key, slot);
      }
    }
  }

  function handoff(command: string, resourceId: string | null, rawValue: number): void {
    const value = clampPercent(rawValue);
    const key = writeTargetKey(command, resourceId);
    const slot = getOrCreateSlot(key);
    slot.queuedBehind = { command, resourceId, value };
    scheduleWriteBehindDrain(key, slot);
  }

  async function dispatchLive(
    command: string,
    resourceId: string | null,
    value: number
  ): Promise<number | void> {
    const key = writeTargetKey(command, resourceId);
    const slot = getOrCreateSlot(key);
    // A newer live write supersedes any unsent write-behind for the same target.
    slot.queuedBehind = null;

    if (slot.inFlight !== null) {
      slot.waiters += 1;
      try {
        while (slot.inFlight !== null) {
          await slot.inFlight;
        }
      } finally {
        slot.waiters -= 1;
      }
    }

    let resolveDone!: () => void;
    const done = new Promise<void>((resolve) => {
      resolveDone = resolve;
    });
    slot.inFlight = done;

    try {
      return await options.send(command, resourceId, value);
    } finally {
      slot.inFlight = null;
      resolveDone();
      if (slot.queuedBehind !== null) {
        scheduleWriteBehindDrain(key, slot);
      } else {
        cleanupSlot(key, slot);
      }
    }
  }

  function createWriter(writerOptions: CoalescedWriterOptions): CoalescedWriter {
    const command = writerOptions.command;
    const resourceId = writerOptions.resourceId;
    const coalesceMs = writerOptions.coalesceMs ?? defaultCoalesceMs;

    const initial = clampPercent(writerOptions.initialValue ?? 0);
    let confirmed = initial;
    let displayValue = initial;
    let pending = false;
    let executing = false;
    let dragging = false;
    let hasError = false;
    let error: unknown = null;

    let revision = 0;
    let timer: ReturnType<typeof setTimeout> | null = null;
    let flushRequested = false;
    let destroyed = false;
    let lastExternal: number | null = null;

    let currentSnapshot: CoalescedWriteSnapshot = createIdleSnapshot(initial);

    function emit(): void {
      if (destroyed) return;
      currentSnapshot = {
        confirmed,
        displayValue,
        pending,
        executing,
        dragging,
        unconfirmed: pending || executing,
        hasError,
        error,
      };
      writerOptions.onChange?.(currentSnapshot);
    }

    function clearTimer(): void {
      if (timer !== null) {
        clearTimeout(timer);
        timer = null;
      }
    }

    function startTimer(): void {
      clearTimer();
      timer = setTimeout(() => {
        timer = null;
        flush();
      }, coalesceMs);
    }

    async function executeFlush(): Promise<void> {
      if (executing || !pending || destroyed) return;
      clearTimer();
      executing = true;
      pending = false;
      flushRequested = false;
      const version = revision;
      const targetValue = displayValue;
      emit();

      let errorToNotify: { err: unknown; value: number } | null = null;

      try {
        const replyVal = await dispatchLive(command, resourceId, targetValue);
        const nextConfirmed =
          typeof replyVal === "number" && Number.isFinite(replyVal)
            ? clampPercent(replyVal)
            : targetValue;
        confirmed = nextConfirmed;
        if (!destroyed && revision === version) {
          displayValue = nextConfirmed;
          hasError = false;
          error = null;
        }
      } catch (err) {
        if (!destroyed && revision === version) {
          displayValue = confirmed;
          hasError = true;
          error = err;
          errorToNotify = { err, value: confirmed };
        }
      } finally {
        executing = false;
        if (!destroyed) {
          if (pending && flushRequested) {
            flushRequested = false;
            void executeFlush();
          } else {
            if (pending && timer === null) {
              startTimer();
            }
            emit();
          }
        }
      }

      if (errorToNotify && !destroyed) {
        writerOptions.onError?.(errorToNotify.err, errorToNotify.value);
      }
    }

    function flush(): void {
      if (destroyed || !pending) return;
      clearTimer();
      if (executing) {
        flushRequested = true;
        return;
      }
      void executeFlush();
    }

    function schedule(nextRaw: number): void {
      if (destroyed) return;
      const next = clampPercent(nextRaw);
      if (next === displayValue && !hasError) return;
      revision += 1;
      displayValue = next;
      pending = true;
      hasError = false;
      error = null;
      lastExternal = null;
      emit();
      startTimer();
    }

    function beginDrag(): void {
      if (destroyed || dragging) return;
      dragging = true;
      emit();
    }

    function endDrag(): void {
      if (destroyed || !dragging) return;
      dragging = false;
      if (pending) {
        if (executing) {
          emit();
        }
        flush();
        return;
      }
      if (!executing && lastExternal !== null) {
        confirmed = lastExternal;
        displayValue = lastExternal;
        lastExternal = null;
      }
      emit();
    }

    function syncExternal(raw: number): void {
      if (destroyed) return;
      const incoming = clampPercent(raw);
      lastExternal = incoming;
      if (!pending && !executing && !dragging) {
        lastExternal = null;
        if (confirmed !== incoming || displayValue !== incoming) {
          confirmed = incoming;
          displayValue = incoming;
          emit();
        }
      }
    }

    const handle = { flush };
    activeWriters.add(handle);

    function destroy(): void {
      if (destroyed) return;
      destroyed = true;
      clearTimer();
      activeWriters.delete(handle);

      if (pending) {
        const pendingValue = displayValue;
        pending = false;
        flushRequested = false;
        handoff(command, resourceId, pendingValue);
      }
    }

    return {
      get snapshot() {
        return currentSnapshot;
      },
      syncExternal,
      schedule,
      beginDrag,
      endDrag,
      flush,
      destroy,
    };
  }

  function flushAll(): void {
    for (const writer of activeWriters) {
      writer.flush();
    }
  }

  function attachLifecycle(win?: WindowEventTarget, doc?: DocumentEventTarget): () => void {
    const onBlur = () => {
      flushAll();
    };
    const onPageHide = () => {
      unloading = true;
      flushAll();
    };
    const onPageShow = () => {
      unloading = false;
    };
    const onVisibilityChange = () => {
      if (doc?.visibilityState === "hidden") {
        flushAll();
      }
    };

    win?.addEventListener("blur", onBlur);
    win?.addEventListener("pagehide", onPageHide);
    win?.addEventListener("pageshow", onPageShow);
    doc?.addEventListener("visibilitychange", onVisibilityChange);

    return () => {
      win?.removeEventListener("blur", onBlur);
      win?.removeEventListener("pagehide", onPageHide);
      win?.removeEventListener("pageshow", onPageShow);
      doc?.removeEventListener("visibilitychange", onVisibilityChange);
    };
  }

  return {
    createWriter,
    flushAll,
    handoff,
    attachLifecycle,
    get activeCount() {
      return activeWriters.size;
    },
    get pendingChannelCount() {
      return channels.size;
    },
  };
}
