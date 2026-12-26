/**
 * Single optimistic autosave + undo/redo session for DeckProfile mutations
 * (docs/rust/03-workflow-redesign.md §3.1).
 *
 * Every deck write routes through DeckSession.apply():
 * - validates with the full client/Rust rule set before touching state
 * - applies optimistically to `shown`
 * - serializes saves (at most one in-flight `deck_save`; coalesces rapid edits
 *   so the latest `shown` is always saved last and older completions never
 *   overwrite newer state)
 * - rolls back `shown` and undo/redo history to `confirmed` on save failure
 *   and exposes `retry()`.
 */
import type { DeckProfile } from "$lib/api/types";
import {
  cleanProfile,
  cloneProfile,
  normalizeLegacyAccents,
  validateDeck,
} from "$lib/deck/rules";
import { t } from "$lib/i18n/index.svelte";

export const MAX_UNDO_SNAPSHOTS = 20;

export type DeckSaveStatus = "idle" | "saving" | "failed";

export type DeckSaveFn = (profile: DeckProfile) => Promise<void>;

export interface UndoEntry {
  /** Stable per-operation id so an Undo toast can target exactly its own op. */
  id: number;
  label: string;
  snapshot: DeckProfile;
}

let nextUndoId = 1;

export interface ApplyOptions {
  /** Coalesce rapid edits with the same key within coalesceMs into one undo step. */
  coalesceKey?: string;
  coalesceMs?: number;
}

export type DeckMutator = (draft: DeckProfile) => DeckProfile | void;

export type ApplyResult =
  | { ok: true; profile: DeckProfile; error: null }
  | { ok: false; profile: null; error: string };

export interface DeckSessionOptions {
  onSaveError?: (message: string, retry: () => void) => void;
  onProfileChange?: (profile: DeckProfile) => void;
  now?: () => number;
}

interface RetrySnapshot {
  profile: DeckProfile;
  undoStack: UndoEntry[];
  redoStack: UndoEntry[];
}

interface CoalesceState {
  key: string;
  at: number;
  undoIndex: number;
}

function cloneEntries(entries: readonly UndoEntry[]): UndoEntry[] {
  return entries.map((e) => ({
    id: e.id,
    label: e.label,
    snapshot: cloneProfile(e.snapshot),
  }));
}

function pushCapped(entries: readonly UndoEntry[], next: UndoEntry): UndoEntry[] {
  if (entries.length >= MAX_UNDO_SNAPSHOTS) {
    return [...entries.slice(entries.length - MAX_UNDO_SNAPSHOTS + 1), next];
  }
  return [...entries, next];
}

export class DeckSession {
  confirmed = $state<DeckProfile | null>(null);
  shown = $state<DeckProfile | null>(null);
  status = $state<DeckSaveStatus>("idle");
  lastError = $state<string | null>(null);
  undoStack = $state<UndoEntry[]>([]);
  redoStack = $state<UndoEntry[]>([]);
  editSessionSnapshot = $state<DeckProfile | null>(null);

  private readonly saveFn: DeckSaveFn;
  private readonly onSaveError?: (message: string, retry: () => void) => void;
  private readonly onProfileChange?: (profile: DeckProfile) => void;
  private readonly now: () => number;

  private confirmedUndo: UndoEntry[] = [];
  private confirmedRedo: UndoEntry[] = [];
  private retryState: RetrySnapshot | null = null;
  private lastCoalesce: CoalesceState | null = null;
  private coalesceTimer: ReturnType<typeof setTimeout> | null = null;

  private inFlight = false;
  private revision = 0;
  private confirmedRevision = 0;
  private generation = 0;
  private idleResolvers: Array<() => void> = [];

  constructor(saveFn: DeckSaveFn, options: DeckSessionOptions = {}) {
    this.saveFn = saveFn;
    this.onSaveError = options.onSaveError;
    this.onProfileChange = options.onProfileChange;
    this.now = options.now ?? (() => Date.now());
  }

  get canUndo(): boolean {
    return this.undoStack.length > 0;
  }

  get canRedo(): boolean {
    return this.redoStack.length > 0;
  }

  get lastUndoLabel(): string | null {
    return this.undoStack.length > 0 ? this.undoStack[this.undoStack.length - 1].label : null;
  }

  get lastRedoLabel(): string | null {
    return this.redoStack.length > 0 ? this.redoStack[this.redoStack.length - 1].label : null;
  }

  get canRetry(): boolean {
    return this.status === "failed" && this.retryState !== null;
  }

  get hasEditSessionChanges(): boolean {
    if (!this.editSessionSnapshot || !this.shown) return false;
    return JSON.stringify(cleanProfile(this.shown)) !== JSON.stringify(cleanProfile(this.editSessionSnapshot));
  }

  /** Initialize or replace the session with a freshly loaded profile from the host. */
  load(profile: DeckProfile): void {
    this.clearCoalesceTimer();
    this.generation += 1;
    this.inFlight = false;
    this.revision = 0;
    this.confirmedRevision = 0;

    const initial = cloneProfile(profile);
    this.confirmed = cloneProfile(initial);
    this.shown = initial;
    this.confirmedUndo = [];
    this.confirmedRedo = [];
    this.undoStack = [];
    this.redoStack = [];
    this.editSessionSnapshot = null;
    this.retryState = null;
    this.lastCoalesce = null;
    this.status = "idle";
    this.lastError = null;

    this.onProfileChange?.(initial);
    this.resolveIdleWaiters();
  }

  /** Snapshot the current deck so the undo menu can revert the entire layout edit session. */
  beginEditSession(): void {
    this.flushPending();
    this.editSessionSnapshot = this.shown ? cloneProfile(this.shown) : null;
  }

  /** Leave layout edit mode (flushes any coalesced text edit without discarding changes). */
  endEditSession(): void {
    this.flushPending();
    this.editSessionSnapshot = null;
  }

  /** Revert all changes made since beginEditSession(), routed through the same save queue. */
  revertEditSession(label?: string): ApplyResult {
    this.flushPending();
    if (!this.editSessionSnapshot || !this.shown) {
      return { ok: false, profile: null, error: t("deck.notLoaded") };
    }
    const target = cloneProfile(this.editSessionSnapshot);
    return this.apply(label ?? t("deck.revertEditSession"), () => target);
  }

  /**
   * Validate and apply a deck mutation optimistically, pushing an undo snapshot
   * and enqueueing a serialized save. Invalid ops are rejected without side effects.
   */
  apply(label: string, mutate: DeckMutator, opts?: ApplyOptions): ApplyResult {
    if (!this.shown) {
      return { ok: false, profile: null, error: t("deck.notLoaded") };
    }

    const base = normalizeLegacyAccents(this.shown);
    let candidate: DeckProfile;
    try {
      const returned = mutate(base);
      candidate = returned ?? base;
    } catch (err) {
      return {
        ok: false,
        profile: null,
        error: err instanceof Error ? err.message : t("errors.operationFailed"),
      };
    }

    // Validate before cleaning so out-of-range fields are rejected rather than clamped.
    const rawErr = validateDeck(candidate);
    if (rawErr) {
      return { ok: false, profile: null, error: rawErr };
    }

    const next = cleanProfile(candidate);
    const cleanErr = validateDeck(next);
    if (cleanErr) {
      return { ok: false, profile: null, error: cleanErr };
    }

    if (JSON.stringify(next) === JSON.stringify(cleanProfile(this.shown))) {
      return { ok: true, profile: this.shown, error: null };
    }

    const coalesceKey = opts?.coalesceKey;
    const coalesceMs = opts?.coalesceMs ?? 400;
    const nowMs = this.now();

    if (
      coalesceKey &&
      this.lastCoalesce &&
      this.lastCoalesce.key === coalesceKey &&
      nowMs - this.lastCoalesce.at <= coalesceMs &&
      this.undoStack.length > 0 &&
      this.lastCoalesce.undoIndex === this.undoStack.length - 1
    ) {
      this.lastCoalesce = {
        key: coalesceKey,
        at: nowMs,
        undoIndex: this.lastCoalesce.undoIndex,
      };
    } else {
      this.undoStack = pushCapped(this.undoStack, {
        id: nextUndoId++,
        label,
        snapshot: cloneProfile(this.shown),
      });
      this.lastCoalesce = coalesceKey
        ? { key: coalesceKey, at: nowMs, undoIndex: this.undoStack.length - 1 }
        : null;
    }

    this.redoStack = [];
    this.retryState = null;
    this.lastError = null;
    this.shown = next;
    this.revision += 1;
    this.onProfileChange?.(next);

    if (coalesceKey) {
      this.clearCoalesceTimer();
      this.status = "saving";
      this.coalesceTimer = setTimeout(() => {
        this.coalesceTimer = null;
        this.enqueueFlush();
      }, coalesceMs);
    } else {
      this.clearCoalesceTimer();
      this.enqueueFlush();
    }

    return { ok: true, profile: next, error: null };
  }

  /** Id of the newest undo entry, captured right after apply() for an Undo toast. */
  get latestUndoId(): number | null {
    return this.undoStack.length > 0 ? this.undoStack[this.undoStack.length - 1].id : null;
  }

  /**
   * Undo only if `id` is still the newest entry. A later edit makes the toast stale;
   * undoing then would revert the wrong operation.
   */
  undoIfLatest(id: number): ApplyResult {
    if (this.latestUndoId !== id) {
      return { ok: false, profile: null, error: t("deck.undoStale") };
    }
    return this.undo();
  }

  /** Step backward one snapshot, saving the restored profile through the same queue. */
  undo(): ApplyResult {
    this.clearCoalesceTimer();
    this.lastCoalesce = null;
    if (!this.shown || this.undoStack.length === 0) {
      return { ok: false, profile: null, error: "" };
    }

    const entry = this.undoStack[this.undoStack.length - 1];
    const target = cleanProfile(entry.snapshot);
    const err = validateDeck(target);
    if (err) {
      return { ok: false, profile: null, error: err };
    }

    const prevShown = cloneProfile(this.shown);
    this.undoStack = this.undoStack.slice(0, -1);
    this.redoStack = pushCapped(this.redoStack, {
      id: entry.id,
      label: entry.label,
      snapshot: prevShown,
    });
    this.retryState = null;
    this.lastError = null;
    this.shown = target;
    this.revision += 1;
    this.onProfileChange?.(target);
    this.enqueueFlush();

    return { ok: true, profile: target, error: null };
  }

  /** Step forward one snapshot, saving the restored profile through the same queue. */
  redo(): ApplyResult {
    this.clearCoalesceTimer();
    this.lastCoalesce = null;
    if (!this.shown || this.redoStack.length === 0) {
      return { ok: false, profile: null, error: "" };
    }

    const entry = this.redoStack[this.redoStack.length - 1];
    const target = cleanProfile(entry.snapshot);
    const err = validateDeck(target);
    if (err) {
      return { ok: false, profile: null, error: err };
    }

    const prevShown = cloneProfile(this.shown);
    this.redoStack = this.redoStack.slice(0, -1);
    this.undoStack = pushCapped(this.undoStack, {
      id: entry.id,
      label: entry.label,
      snapshot: prevShown,
    });
    this.retryState = null;
    this.lastError = null;
    this.shown = target;
    this.revision += 1;
    this.onProfileChange?.(target);
    this.enqueueFlush();

    return { ok: true, profile: target, error: null };
  }

  /** Re-attempt the last failed save with its optimistic state and undo history. */
  retry(): Promise<void> {
    if (!this.retryState || this.inFlight) {
      return this.waitForIdle();
    }
    this.clearCoalesceTimer();
    this.lastCoalesce = null;

    const target = this.retryState;
    this.retryState = null;
    this.lastError = null;
    this.shown = cloneProfile(target.profile);
    this.undoStack = cloneEntries(target.undoStack);
    this.redoStack = cloneEntries(target.redoStack);
    this.revision += 1;
    this.onProfileChange?.(this.shown);
    this.enqueueFlush();

    return this.waitForIdle();
  }

  /** Flush any pending coalesced edit immediately into the save queue. */
  flushPending(): void {
    if (this.coalesceTimer !== null) {
      this.clearCoalesceTimer();
      this.enqueueFlush();
    }
  }

  /** Resolves once no save is in flight and no coalesced save is pending. */
  waitForIdle(): Promise<void> {
    if (!this.inFlight && this.coalesceTimer === null) {
      return Promise.resolve();
    }
    return new Promise((resolve) => {
      this.idleResolvers.push(resolve);
    });
  }

  private clearCoalesceTimer(): void {
    if (this.coalesceTimer !== null) {
      clearTimeout(this.coalesceTimer);
      this.coalesceTimer = null;
    }
  }

  private enqueueFlush(): void {
    if (!this.shown) return;
    if (this.confirmed !== null && this.revision === this.confirmedRevision && !this.inFlight) {
      this.status = "idle";
      this.resolveIdleWaiters();
      return;
    }
    this.status = "saving";
    if (this.inFlight) return;
    void this.drainQueue();
  }

  private async drainQueue(): Promise<void> {
    if (this.inFlight || !this.shown) return;
    this.inFlight = true;
    const gen = this.generation;

    while (this.shown && gen === this.generation) {
      const sentRevision = this.revision;
      const sentProfile = cleanProfile(this.shown);
      const sentUndo = cloneEntries(this.undoStack);
      const sentRedo = cloneEntries(this.redoStack);

      this.status = "saving";
      try {
        await this.saveFn(cloneProfile(sentProfile));
      } catch (err) {
        if (gen !== this.generation) return;

        const message =
          err instanceof Error && err.message ? err.message : t("deck.saveFailed");

        // Capture the latest optimistic intent so Retry can re-apply it cleanly.
        if (this.shown) {
          this.retryState = {
            profile: cloneProfile(this.shown),
            undoStack: cloneEntries(this.undoStack),
            redoStack: cloneEntries(this.redoStack),
          };
        }

        // Roll back visible state and undo/redo history to the last confirmed profile.
        this.clearCoalesceTimer();
        this.lastCoalesce = null;
        if (this.confirmed) {
          const rolledBack = cloneProfile(this.confirmed);
          this.shown = rolledBack;
          this.undoStack = cloneEntries(this.confirmedUndo);
          this.redoStack = cloneEntries(this.confirmedRedo);
          this.revision += 1;
          this.confirmedRevision = this.revision;
          this.onProfileChange?.(rolledBack);
        }

        this.inFlight = false;
        this.status = "failed";
        this.lastError = message;
        this.onSaveError?.(message, () => {
          void this.retry();
        });
        this.resolveIdleWaiters();
        return;
      }

      if (gen !== this.generation) return;

      // Record confirmation without overwriting newer optimistic `shown` edits.
      this.confirmed = sentProfile;
      this.confirmedUndo = sentUndo;
      this.confirmedRedo = sentRedo;
      this.confirmedRevision = sentRevision;
      this.lastError = null;

      if (this.revision === sentRevision) {
        this.inFlight = false;
        this.status = this.coalesceTimer !== null ? "saving" : "idle";
        if (this.coalesceTimer === null) {
          this.resolveIdleWaiters();
        }
        return;
      }
      // Newer edits arrived while this save was in flight: loop and save the latest `shown`.
    }

    if (gen === this.generation) {
      this.inFlight = false;
      this.status = "idle";
      this.resolveIdleWaiters();
    }
  }

  private resolveIdleWaiters(): void {
    if (this.idleResolvers.length === 0) return;
    const waiters = this.idleResolvers;
    this.idleResolvers = [];
    for (const resolve of waiters) {
      resolve();
    }
  }
}
