import type { DeviceState, SavedScene, SceneStep } from "$lib/api/types";
import { buildSceneFromState } from "$lib/deck/rules";

export interface Row { checked: boolean; step: SceneStep }

export const kinds = {
  "audio.output.set": ["output", "device"],
  "audio.volume.set": ["output", "volume"],
  "audio.mute.set": ["output", "mute"],
  "audio.input.set": ["mic", "device"],
  "audio.input.volume.set": ["mic", "volume"],
  "audio.input.mute.set": ["mic", "mute"],
  "display.brightness.set": ["display", "brightness"],
  "display.sdrWhiteLevel.set": ["display", "sdr"],
  "action.run": ["action", "action"],
} as const;

export function kind(step: SceneStep) {
  return kinds[step.Type as keyof typeof kinds];
}

export function rows(scene: SavedScene, capture = false): Row[] {
  return scene.Steps.map(step => ({
    step: { ...step }, checked: !capture || kind(step)[1] !== "mute",
  }));
}

export function selected(list: Row[]) {
  return list.filter(r => r.checked).map(r => ({ ...r.step }));
}

export function countError(n: number) {
  return n === 0 ? "empty" : n > 12 ? "limit" : null;
}

export function targets(step: SceneStep, devices: DeviceState) {
  switch (step.Type) {
    case "audio.output.set": return devices.Audio.Devices;
    case "audio.input.set": return devices.Input?.Devices ?? [];
    case "action.run": return devices.Actions;
    case "display.brightness.set": return devices.Displays.filter(d => d.BrightnessSupported);
    case "display.sdrWhiteLevel.set":
      return devices.Displays.flatMap(d => d.Color.DevicePath && d.Color.Mode === "HDR"
        ? [{ Id: d.Color.DevicePath, Name: d.Name }] : []);
    default: return null;
  }
}

export function unresolved(step: SceneStep, devices: DeviceState) {
  return targets(step, devices)?.some(d => d.Id === step.ResourceId) === false;
}

export function recapture(list: Row[], devices: DeviceState) {
  const current = buildSceneFromState("", devices).Steps;
  for (const { step, checked } of list) {
    if (!checked) continue;
    const match = current.find(s => s.Type === step.Type && s.ResourceId === step.ResourceId);
    if (match && match.Value !== null) step.Value = match.Value;
  }
}
