import type { SavedScene } from "$lib/api/types";
import { hostError, t } from "$lib/i18n/index.svelte";
import { appStore } from "./app.svelte";
import { kinds } from "./scene-steps";

interface Result {
  scene: SavedScene;
  completed: number | null;
  reason?: string;
}

export const runs = $state({
  last: null as Result | null,
  busy: false,
  badges: {} as Record<string, boolean | undefined>,
});

export function describe(result: Result) {
  const { scene, completed, reason } = result;
  const name = scene.Name;
  if (completed === null) return t("sceneEditor.unknown", { name, reason: reason ?? "" });
  const args = { name, count: completed, total: scene.Steps.length };
  return reason ? t("sceneEditor.failed", { ...args, step: completed + 1, reason })
    : t("sceneEditor.done", args);
}

export async function runScene(scene: SavedScene, resume?: number) {
  if (runs.busy) return false;
  runs.busy = true;
  runs.badges[scene.Id] = undefined;
  let completed = resume ?? 0;
  let result: Result;
  try {
    if (resume === undefined) {
      const reply = await appStore.sendCommand("scene.run", scene.Id);
      completed = reply.Value ?? scene.Steps.length;
    } else {
      // Never persist a temporary workflow or replay an already completed action.
      for (const step of scene.Steps.slice(resume)) {
        if (!Object.hasOwn(kinds, step.Type)) throw new Error(t("errors.operationFailed"));
        await appStore.sendCommand(step.Type, step.ResourceId, step.Value);
        completed++;
      }
    }
    result = { scene, completed };
  } catch (err) {
    const failure = err as { value?: number; detail?: string };
    const inner = failure?.detail?.match(/^(?:结果未确认：)?场景已完成 \d+\/\d+ 步；第 \d+ 步失败：(.+)。已停止后续动作，未回滚。$/);
    const reason = inner ? hostError(null, inner[1])
      : err instanceof Error ? err.message : t("studio.scenes.runFailed");
    result = { scene, reason, completed: resume === undefined ? failure?.value ?? null : completed };
  } finally {
    runs.busy = false;
  }
  runs.last = result;
  runs.badges[scene.Id] = !result.reason;
  appStore.showToast(describe(result), !!result.reason);
  return !result.reason;
}
