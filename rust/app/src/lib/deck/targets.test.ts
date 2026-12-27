import { describe, expect, it } from "vitest";
import type { DeviceState, DisplayItem } from "$lib/api/types";
import { DECK_KINDS } from "$lib/deck/rules";
import {
  presetTargetSpec,
  resolveAddStep,
  resolveTargetChoices,
  targetSpec,
} from "$lib/deck/targets";

function makeDisplay(overrides: Partial<DisplayItem> = {}): DisplayItem {
  return {
    Id: "disp-1",
    Name: "Studio Display (DP-1)",
    Left: 0,
    Top: 0,
    Width: 2560,
    Height: 1440,
    BrightnessSupported: true,
    Minimum: 0,
    Current: 50,
    Maximum: 100,
    Error: null,
    Color: {
      Mode: "SDR",
      HdrSupported: true,
      SdrWhiteNits: null,
      Error: null,
      DevicePath: "\\\\?\\DISPLAY#1",
      FriendlyName: "Studio Display",
      SdrPercent: null,
    },
    HdrSupported: true,
    ...overrides,
  };
}

function makeDevices(overrides: Partial<DeviceState> = {}): DeviceState {
  return {
    Audio: {
      Devices: [
        { Id: "out-1", Name: "Speakers (USB DAC)", IsDefault: true },
        { Id: "out-2", Name: "Headphones (Bluetooth)", IsDefault: false },
      ],
      Volume: 0.5,
      Muted: false,
      Error: null,
    },
    Displays: [
      makeDisplay({ Id: "disp-1", Name: "Main (DP)", BrightnessSupported: true }),
      makeDisplay({
        Id: "disp-2",
        Name: "Side (HDMI)",
        BrightnessSupported: false,
        Color: {
          Mode: "HDR",
          HdrSupported: true,
          SdrWhiteNits: 240,
          Error: null,
          DevicePath: "\\\\?\\DISPLAY#2",
          FriendlyName: "Side",
          SdrPercent: 60,
        },
      }),
    ],
    Bluetooth: [{ Id: "bt-1", Name: "iPhone 16 Pro (BT)" }],
    BluetoothError: null,
    BluetoothStatus: "",
    Input: {
      Devices: [{ Id: "mic-1", Name: "Shure MV7 (USB)", IsDefault: true }],
      Volume: 0.8,
      Muted: false,
      Error: null,
    },
    ConnectedBluetoothId: null,
    Actions: [
      { Id: "act-1", Name: "Screenshot", Target: "C:\\Tools\\shot.exe", Shortcut: "Ctrl+Shift+S" },
      { Id: "act-2", Name: "Terminal", Target: "C:\\Tools\\wt.exe", Shortcut: null },
    ],
    Scenes: [{ Id: "sc-1", Name: "Night Mode", Steps: [] }],
    WorkflowError: null,
    CommsSync: null,
    Apps: [
      { Id: "app-1", Name: "Spotify", ProcessName: "Spotify.exe", Volume: 70, Muted: false },
      { Id: "app-2", Name: "Discord", ProcessName: "Discord.exe", Volume: 100, Muted: false },
    ],
    Media: null,
    Power: { Mode: "balanced", OnBattery: false },
    KeepAwake: false,
    ...overrides,
  };
}

describe("targetSpec & resolveAddStep", () => {
  it("classifies every DeckWidgetKind accurately", () => {
    const devices = makeDevices();

    const noneKinds = [
      "output-volume",
      "input-volume",
      "output-picker",
      "input-picker",
      "audio-cycle",
      "mixer",
      "media",
      "power-mode",
      "keep-awake",
      "lock",
      "screen-off",
      "performance",
      "clock",
      "note",
    ] as const;

    const listKinds = [
      "audio-device",
      "display-brightness",
      "display-sdr",
      "hdr",
      "app-volume",
      "scene",
      "action",
      "bluetooth",
    ] as const;

    for (const k of noneKinds) {
      expect(targetSpec(k, devices)).toEqual({ mode: "none" });
      expect(resolveAddStep(k, devices)).toEqual({ action: "place", target: null });
    }

    for (const k of listKinds) {
      const spec = targetSpec(k, devices);
      expect(spec.mode).toBe("list");
    }

    expect(targetSpec("launch", devices)).toEqual({ mode: "launch" });
    expect(resolveAddStep("launch", devices)).toEqual({ action: "choose-launch" });

    expect(targetSpec("preset", devices)).toEqual({ mode: "preset" });
    expect(resolveAddStep("preset", devices)).toEqual({ action: "choose-preset" });

    // Confirm all DECK_KINDS were accounted for.
    expect(noneKinds.length + listKinds.length + 2).toBe(DECK_KINDS.length);
  });

  it("excludes brightness-unsupported displays from display-brightness, but includes all displays for display-sdr and hdr regardless of HDR state", () => {
    const devices = makeDevices({
      Displays: [
        makeDisplay({
          Id: "d-ddc-sdr",
          Name: "Office (DP)",
          BrightnessSupported: true,
          Color: {
            Mode: "SDR",
            HdrSupported: false,
            SdrWhiteNits: null,
            Error: null,
            DevicePath: null,
            FriendlyName: null,
            SdrPercent: null,
          },
          HdrSupported: false,
        }),
        makeDisplay({
          Id: "d-noddc-hdr",
          Name: "OLED TV (HDMI)",
          BrightnessSupported: false,
          Color: {
            Mode: "HDR",
            HdrSupported: true,
            SdrWhiteNits: 240,
            Error: null,
            DevicePath: "\\\\?\\DISPLAY#2",
            FriendlyName: "OLED TV",
            SdrPercent: 60,
          },
          HdrSupported: true,
        }),
      ],
    });

    const bright = targetSpec("display-brightness", devices);
    expect(bright.mode).toBe("list");
    if (bright.mode === "list") {
      expect(bright.candidates.map((c) => c.id)).toEqual(["d-ddc-sdr"]);
      expect(bright.candidates[0].name).toBe("Office");
    }

    // Because only 1 display supports brightness, display-brightness auto-binds it!
    expect(resolveAddStep("display-brightness", devices)).toEqual({
      action: "place",
      target: "d-ddc-sdr",
    });

    // SDR and HDR include BOTH displays regardless of whether HDR is currently on or off.
    const sdr = targetSpec("display-sdr", devices);
    expect(sdr.mode).toBe("list");
    if (sdr.mode === "list") {
      expect(sdr.candidates.map((c) => c.id)).toEqual(["d-ddc-sdr", "d-noddc-hdr"]);
    }

    const hdr = targetSpec("hdr", devices);
    expect(hdr.mode).toBe("list");
    if (hdr.mode === "list") {
      expect(hdr.candidates.map((c) => c.id)).toEqual(["d-ddc-sdr", "d-noddc-hdr"]);
    }
  });

  it("auto-binds when exactly one candidate exists, and opens chooser for 0 or 2+ candidates", () => {
    const devices = makeDevices();

    // Exactly 1 scene and 1 bluetooth phone -> auto-bind
    expect(resolveAddStep("scene", devices)).toEqual({
      action: "place",
      target: "sc-1",
    });
    expect(resolveAddStep("bluetooth", devices)).toEqual({
      action: "place",
      target: "bt-1",
    });

    // 2 outputs and 2 actions -> choose-list
    const audioStep = resolveAddStep("audio-device", devices);
    expect(audioStep.action).toBe("choose-list");
    if (audioStep.action === "choose-list") {
      expect(audioStep.candidates.map((c) => c.id)).toEqual(["out-1", "out-2"]);
      expect(audioStep.emptyLink).toEqual({ view: "devices", section: "audio" });
    }

    const actionStep = resolveAddStep("action", devices);
    expect(actionStep.action).toBe("choose-list");
    if (actionStep.action === "choose-list") {
      expect(actionStep.candidates.map((c) => c.id)).toEqual(["act-1", "act-2"]);
      expect(actionStep.emptyLink).toEqual({ view: "automate", section: "actions" });
    }

    // 0 candidates -> choose-list with empty array + emptyLink
    const emptyDevices = makeDevices({ Scenes: [], Displays: [], Apps: [] });
    const noScene = resolveAddStep("scene", emptyDevices);
    expect(noScene.action).toBe("choose-list");
    if (noScene.action === "choose-list") {
      expect(noScene.candidates).toEqual([]);
      expect(noScene.emptyLink).toEqual({ view: "automate", section: "scenes" });
    }
  });

  it("keeps presetTargetSpec and resolveTargetChoices aligned with brightness support rules", () => {
    const devices = makeDevices();

    // Volume commands need no target
    expect(presetTargetSpec("audio.volume.set", devices).needsTarget).toBe(false);
    expect(presetTargetSpec("audio.input.volume.set", devices).needsTarget).toBe(false);
    expect(resolveTargetChoices("preset", devices, "audio.volume.set")).toEqual({
      supportsTarget: false,
      candidates: [],
    });

    // Brightness preset filters unsupported displays
    const brightPreset = resolveTargetChoices("preset", devices, "display.brightness.set");
    expect(brightPreset.supportsTarget).toBe(true);
    expect(brightPreset.candidates.map((c) => c.id)).toEqual(["disp-1"]);

    // SDR preset includes all displays regardless of HDR state
    const sdrPreset = resolveTargetChoices("preset", devices, "display.sdrWhiteLevel.set");
    expect(sdrPreset.supportsTarget).toBe(true);
    expect(sdrPreset.candidates.map((c) => c.id)).toEqual(["disp-1", "disp-2"]);

    // App volume preset lists running apps
    const appPreset = resolveTargetChoices("preset", devices, "audio.app.volume.set");
    expect(appPreset.supportsTarget).toBe(true);
    expect(appPreset.candidates.map((c) => c.id)).toEqual(["app-1", "app-2"]);
  });
});
