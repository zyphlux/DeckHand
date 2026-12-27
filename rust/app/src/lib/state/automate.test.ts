import { afterEach, expect, it, vi } from "vitest";
import { getClient, MockClient } from "$lib/api/client";
import { buildSceneFromState } from "$lib/deck/rules";
import { appStore } from "./app.svelte";
import { actions, actionDraft, scenes, sceneDraft } from "./automate-draft.svelte";
import { countError, recapture, rows, selected, unresolved } from "./scene-steps";
import { runScene, runs } from "./scene-run.svelte";
import { chord, normalize, shortcutError } from "./shortcut";

afterEach(() => vi.restoreAllMocks());

const action = { Type: "action.run", ResourceId: "missing", Value: null };
const volume = { Type: "audio.volume.set", ResourceId: null, Value: 25 };
const display = { Type: "display.brightness.set", ResourceId: "gone", Value: 15 };
const scene = { Id: "1", Name: "Night", Steps: [action, volume, action, display] };

it("captures both mute steps unchecked and enforces the selected count", async () => {
  const state = (await new MockClient().state()).Devices;
  const list = rows(buildSceneFromState("", state), true);
  expect(list.filter(r => !r.checked).map(r => r.step.Type))
    .toEqual(["audio.mute.set", "audio.input.mute.set"]);
  expect([0,1,12,13].map(countError)).toEqual(["empty", null, null, "limit"]);
});

it("renames without losing unresolved rows, duplicate actions or interleaving", async () => {
  const state = (await new MockClient().state()).Devices;
  const draft = sceneDraft(scene);
  draft.name = "Late";
  expect(draft.list.map(r => unresolved(r.step, state))).toEqual([true, false, true, true]);
  expect(JSON.stringify(selected(draft.list))).toBe(JSON.stringify(scene.Steps));
  draft.list[1].step.Value = 60;
  expect(volume.Value).toBe(25);
});

it("refreshes only checked values with matching resources", async () => {
  const state = (await new MockClient().state()).Devices;
  state.Audio.Volume = 0.73;
  const list = rows(scene);
  list.push({ step: { ...volume }, checked: false });
  recapture(list, state);
  expect(list.map(r => r.step)).toEqual([action, { ...volume, Value: 73 }, action, display, volume]);
  expect(list.at(-1)?.checked).toBe(false);
});

it("keeps dirty drafts until the switch is resolved", () => {
  scenes.start(sceneDraft(scene));
  scenes.draft!.list[0].checked = false;
  scenes.start(sceneDraft({ ...scene, Id: "2" }));
  expect(scenes.draft?.id).toBe("1");
  expect(scenes.pending?.id).toBe("2");
  scenes.replace();
  expect(scenes.draft?.id).toBe("2");
  expect(scenes.dirty).toBe(false);
  actions.draft!.name = "Unsaved";
  actions.start(actionDraft());
  actions.pending = null;
  expect(actions.draft?.name).toBe("Unsaved");
  actions.replace(actionDraft());
});

it.each(["A","0","Ctrl+Shift+S","WIN+DELETE","ALT+ESC","TAB","ENTER","SPACE",
  "ctrl + alt + shift + win + F24", "F1", "F09"])("accepts %s", text => {
  expect(shortcutError(text)).toBeNull();
});

it.each(["", "CTRL", "CTRL+CTRL+A", "CTRL++A", "A+B", "A+SHIFT", "F25", "F0",
  "SHIFT+UP", "CTRL+ALT+SHIFT+WIN+A+B", "?", "CONTROL+A"])("rejects %s", text => {
  expect(shortcutError(text)).toBeTruthy();
});

it("maps shifted physical keys and named keys to canonical tokens", () => {
  const held = { ctrlKey: true, altKey: false, shiftKey: true, metaKey: true };
  expect(chord({ ...held, key: "!", code: "Digit1" })).toBe("CTRL+SHIFT+WIN+1");
  expect(chord({ ...held, key: " ", code: "Space" })).toBe("CTRL+SHIFT+WIN+SPACE");
  expect(chord({ ...held, key: "Escape", code: "Escape" })).toBe("CTRL+SHIFT+WIN+ESC");
  expect(normalize(" Ctrl + alt + f02 ")).toBe("CTRL+ALT+F2");
});

it("publishes fresh state on a failed reply and carries code and progress", async () => {
  const state = await new MockClient().state();
  state.Devices.Audio.Volume = 0.34;
  vi.spyOn(getClient(), "send").mockResolvedValueOnce({
    Id: "1", Success: false, Code: "DEVICE_ERROR", Message: "missing",
    State: state, Value: 3, Metrics: null,
  });
  await expect(appStore.sendCommand("scene.run", "1")).rejects.toMatchObject({
    code: "DEVICE_ERROR", value: 3, message: "missing",
  });
  expect(appStore.devices?.Audio.Volume).toBe(0.34);
});

it("retries only the suffix and stops again at the next failure", async () => {
  vi.spyOn(appStore, "showToast").mockImplementation(() => {});
  const send = vi.spyOn(getClient(), "send");
  const reply = { Id: "1", Success: false, Code: "UNKNOWN",
    Message: "结果未确认：场景已完成 2/4 步；第 3 步失败：missing。已停止后续动作，未回滚。",
    State: null, Value: 2, Metrics: null };
  send.mockResolvedValueOnce(reply).mockResolvedValueOnce({ ...reply, Success: true })
    .mockResolvedValueOnce({ ...reply, Value: null });
  await runScene(scene);
  expect(runs.last?.completed).toBe(2);
  expect(runs.last?.reason).toBe("missing");
  await runScene(scene, 2);
  expect(send.mock.calls.map(c => c[0])).toEqual(["scene.run", "action.run", "display.brightness.set"]);
  expect(runs.last?.completed).toBe(3);
  expect(runs.badges["1"]).toBe(false);
});

it("resumes a partial mock scene after a missing action becomes available", async () => {
  vi.spyOn(appStore, "showToast").mockImplementation(() => {});
  const saved = { ...scene, Steps: [volume, action, { ...volume, Value: 40 }] };
  await appStore.sendCommand("scene.save", null, null, { scene: saved });
  expect(await runScene(saved)).toBe(false);
  expect(appStore.devices?.Audio.Volume).toBe(0.25);
  expect(runs.last?.completed).toBe(1);
  await appStore.sendCommand("action.save", null, null, {
    action: { Id: "missing", Name: "Example", Target: "https://example.com", Shortcut: null },
  });
  expect(await runScene(saved, 1)).toBe(true);
  expect(appStore.devices?.Audio.Volume).toBe(0.4);
  expect(runs.last?.completed).toBe(3);
  expect(runs.badges[saved.Id]).toBe(true);
});
