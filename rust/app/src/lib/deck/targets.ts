/**
 * Pure target candidate resolution for adding and rebinding controls
 * (docs/rust/03-workflow-redesign.md §3.2, finding F10).
 *
 * Shared by the add-control flow (ControlView + TargetChooserSheet),
 * Inspector target select, and ControlContextMenu "change target" so all
 * three always agree on candidate lists and rules.
 */
import type { DeviceState } from "$lib/api/types";
import { getPresetCommandMeta, shortName } from "$lib/deck/rules";

export interface TargetCandidate {
  id: string;
  name: string;
  rawName: string;
  icon: string;
}

export interface TargetEmptyLink {
  view: "devices" | "automate";
  section: string;
}

export type TargetSpec =
  | { mode: "none" }
  | {
      mode: "list";
      candidates: TargetCandidate[];
      emptyLink: TargetEmptyLink;
    }
  | { mode: "launch" }
  | { mode: "preset" };

export type PresetTargetSpec =
  | { needsTarget: false; candidates: TargetCandidate[] }
  | {
      needsTarget: true;
      candidates: TargetCandidate[];
      emptyLink: TargetEmptyLink;
    };

export type AddStep =
  | { action: "place"; target: string | null }
  | {
      action: "choose-list";
      candidates: TargetCandidate[];
      emptyLink: TargetEmptyLink;
    }
  | { action: "choose-launch" }
  | { action: "choose-preset" };

/**
 * Determine how a widget kind resolves its target against the current device state.
 * - `display-brightness`: only displays where `BrightnessSupported` is true.
 * - `display-sdr` and `hdr`: all displays regardless of current HDR state.
 */
export function targetSpec(kind: string, devices: DeviceState): TargetSpec {
  switch (kind) {
    case "audio-device":
      return {
        mode: "list",
        candidates: devices.Audio.Devices.map((d) => ({
          id: d.Id,
          name: shortName(d.Name),
          rawName: d.Name,
          icon: "audio-device",
        })),
        emptyLink: { view: "devices", section: "audio" },
      };

    case "display-brightness":
      return {
        mode: "list",
        candidates: devices.Displays.filter((d) => d.BrightnessSupported).map((d) => ({
          id: d.Id,
          name: shortName(d.Name),
          rawName: d.Name,
          icon: "display-brightness",
        })),
        emptyLink: { view: "devices", section: "displays" },
      };

    case "display-sdr":
      return {
        mode: "list",
        candidates: devices.Displays.map((d) => ({
          id: d.Id,
          name: shortName(d.Name),
          rawName: d.Name,
          icon: "display-sdr",
        })),
        emptyLink: { view: "devices", section: "displays" },
      };

    case "hdr":
      return {
        mode: "list",
        candidates: devices.Displays.map((d) => ({
          id: d.Id,
          name: shortName(d.Name),
          rawName: d.Name,
          icon: "hdr",
        })),
        emptyLink: { view: "devices", section: "displays" },
      };

    case "app-volume":
      return {
        mode: "list",
        candidates: (devices.Apps ?? []).map((a) => ({
          id: a.Id,
          name: a.Name,
          rawName: a.Name,
          icon: "app-volume",
        })),
        emptyLink: { view: "devices", section: "audio" },
      };

    case "scene":
      return {
        mode: "list",
        candidates: devices.Scenes.map((s) => ({
          id: s.Id,
          name: s.Name,
          rawName: s.Name,
          icon: "scene",
        })),
        emptyLink: { view: "automate", section: "scenes" },
      };

    case "action":
      return {
        mode: "list",
        candidates: devices.Actions.map((a) => ({
          id: a.Id,
          name: a.Name,
          rawName: a.Name,
          icon: "action",
        })),
        emptyLink: { view: "automate", section: "actions" },
      };

    case "bluetooth":
      return {
        mode: "list",
        candidates: devices.Bluetooth.map((b) => ({
          id: b.Id,
          name: shortName(b.Name),
          rawName: b.Name,
          icon: "bluetooth",
        })),
        emptyLink: { view: "devices", section: "bluetooth" },
      };

    case "launch":
      return { mode: "launch" };

    case "preset":
      return { mode: "preset" };

    default:
      return { mode: "none" };
  }
}

/** Target resolution for a preset command (used by the preset builder, Inspector, and context menu). */
export function presetTargetSpec(
  command: string | null | undefined,
  devices: DeviceState
): PresetTargetSpec {
  const meta = getPresetCommandMeta(command);
  if (meta.targetType === "display") {
    const displays =
      meta.command === "display.brightness.set"
        ? devices.Displays.filter((d) => d.BrightnessSupported)
        : devices.Displays;
    const icon =
      meta.command === "display.brightness.set" ? "display-brightness" : "display-sdr";
    return {
      needsTarget: true,
      candidates: displays.map((d) => ({
        id: d.Id,
        name: shortName(d.Name),
        rawName: d.Name,
        icon,
      })),
      emptyLink: { view: "devices", section: "displays" },
    };
  }
  if (meta.targetType === "app") {
    return {
      needsTarget: true,
      candidates: (devices.Apps ?? []).map((a) => ({
        id: a.Id,
        name: a.Name,
        rawName: a.Name,
        icon: "app-volume",
      })),
      emptyLink: { view: "devices", section: "audio" },
    };
  }
  return { needsTarget: false, candidates: [] };
}

/**
 * Shared candidate list for rebinding an existing widget in the Inspector
 * or ControlContextMenu ("Change target").
 */
export function resolveTargetChoices(
  kind: string,
  devices: DeviceState,
  command?: string | null
): { supportsTarget: boolean; candidates: TargetCandidate[] } {
  const spec = targetSpec(kind, devices);
  if (spec.mode === "list") {
    return { supportsTarget: true, candidates: spec.candidates };
  }
  if (spec.mode === "preset") {
    const pSpec = presetTargetSpec(command, devices);
    return { supportsTarget: pSpec.needsTarget, candidates: pSpec.candidates };
  }
  return { supportsTarget: false, candidates: [] };
}

/**
 * Decide the next step when adding a control from the palette:
 * - none -> place immediately
 * - list with 1 candidate -> auto-bind and place immediately
 * - list with 0 or 2+ candidates -> open TargetChooserSheet
 * - launch -> open LaunchPicker
 * - preset -> open preset builder sheet
 */
export function resolveAddStep(kind: string, devices: DeviceState): AddStep {
  const spec = targetSpec(kind, devices);
  if (spec.mode === "none") {
    return { action: "place", target: null };
  }
  if (spec.mode === "launch") {
    return { action: "choose-launch" };
  }
  if (spec.mode === "preset") {
    return { action: "choose-preset" };
  }
  if (spec.candidates.length === 1) {
    return { action: "place", target: spec.candidates[0].id };
  }
  return {
    action: "choose-list",
    candidates: spec.candidates,
    emptyLink: spec.emptyLink,
  };
}
