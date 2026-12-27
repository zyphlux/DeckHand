import type { SavedAction, SavedScene } from "$lib/api/types";
import { rows } from "./scene-steps";

// Keep the pending replacement alongside its draft across view unmounts.
class Editor<T> {
  draft = $state<T | null>(null);
  pending = $state<T | null>(null);
  saving = $state(false);
  error = $state("");
  private baseline = $state("");
  dirty = $derived(this.draft !== null && JSON.stringify(this.draft) !== this.baseline);

  start(next: T) {
    if (this.saving || this.pending) return;
    if (this.dirty) this.pending = next;
    else this.replace(next);
  }

  replace(next: T | null = this.pending) {
    this.draft = next;
    this.baseline = JSON.stringify(next);
    this.pending = null;
    this.error = "";
  }
}

export function sceneDraft(scene: SavedScene, capture = false) {
  return { id: scene.Id, name: scene.Name, list: rows(scene, capture), capture };
}

export function actionDraft(action?: SavedAction) {
  return { id: action?.Id ?? "", name: action?.Name ?? "", target: action?.Target ?? "",
    shortcut: action?.Shortcut ?? "" };
}

export const scenes = new Editor<ReturnType<typeof sceneDraft>>();
export const actions = new Editor<ReturnType<typeof actionDraft>>();
actions.start(actionDraft());
