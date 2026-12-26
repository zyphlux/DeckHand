import { describe, expect, it, vi } from "vitest";
import type { DeckPage, DeckProfile, DeckWidget } from "$lib/api/types";
import {
  evaluatePinPages,
  pinControlToPage,
  widgetMatchesPin,
} from "$lib/deck/pin";
import { MAX_ROWS, newUuid, validateDeck } from "$lib/deck/rules";
import { DeckSession } from "$lib/deck/session.svelte";

const HOME_ID = "11111111-1111-4111-8111-111111111111";
const TRAY_ID = "22222222-2222-4222-8222-222222222222";
const FULL_ID = "33333333-3333-4333-8333-333333333333";

function makeWidget(overrides: Partial<DeckWidget> = {}): DeckWidget {
  return {
    Id: newUuid(),
    Kind: "output-volume",
    Title: "",
    X: 0,
    Y: 0,
    Width: 4,
    Height: 1,
    Target: null,
    Text: null,
    Accent: "auto",
    ...overrides,
  };
}

function makeFullPage(id: string): DeckPage {
  // Fill all 24 rows with 4x1 widgets (24 <= 40 widget limit, 0 free cells).
  const widgets: DeckWidget[] = [];
  for (let y = 0; y < MAX_ROWS; y++) {
    widgets.push(makeWidget({ Kind: "output-volume", X: 0, Y: y, Width: 4, Height: 1 }));
  }
  return {
    Id: id,
    Name: "已满页",
    Position: 2,
    Columns: 4,
    Widgets: widgets,
  };
}

function makeProfile(): DeckProfile {
  return {
    Version: 1,
    HomePageId: HOME_ID,
    FlyoutPageId: TRAY_ID,
    Columns: 4,
    Pages: [
      {
        Id: TRAY_ID,
        Name: "托盘",
        Position: 0,
        Columns: 4,
        Widgets: [
          makeWidget({ Kind: "audio-device", Target: "out-1", Width: 1, X: 0, Y: 0 }),
        ],
      },
      {
        Id: HOME_ID,
        Name: "主页",
        Position: 1,
        Columns: 4,
        Widgets: [
          makeWidget({ Kind: "display-sdr", Target: "disp-1", Width: 4, X: 0, Y: 0 }),
        ],
      },
      makeFullPage(FULL_ID),
    ],
  };
}

describe("Pin to page helpers", () => {
  it("lists Home page first, flags the tray page, marks duplicates as present, and disables full pages", () => {
    const profile = makeProfile();

    // Pinning audio-device out-1: already on TRAY_ID, available on HOME_ID, full on FULL_ID.
    const options = evaluatePinPages(profile, "audio-device", "out-1");
    expect(options.map((o) => o.page.Id)).toEqual([HOME_ID, TRAY_ID, FULL_ID]);

    // Home page first & available
    expect(options[0].isHome).toBe(true);
    expect(options[0].isFlyout).toBe(false);
    expect(options[0].status).toBe("available");
    expect(options[0].disabled).toBe(false);

    // Tray page flagged & already holds Kind+Target
    expect(options[1].isHome).toBe(false);
    expect(options[1].isFlyout).toBe(true);
    expect(options[1].alreadyPresent).toBe(true);
    expect(options[1].status).toBe("present");
    expect(options[1].disabled).toBe(true);

    // Full page disabled with status "full"
    expect(options[2].hasSpace).toBe(false);
    expect(options[2].status).toBe("full");
    expect(options[2].disabled).toBe(true);
  });

  it("distinguishes single-mic input-picker pins (Items=[id]) from other mics and the full mic picker", () => {
    const singleMicWidget = makeWidget({
      Kind: "input-picker",
      Target: null,
      Items: ["mic-1"],
    });
    const fullPickerWidget = makeWidget({
      Kind: "input-picker",
      Target: null,
    });

    expect(widgetMatchesPin(singleMicWidget, "input-picker", null, ["mic-1"])).toBe(true);
    expect(widgetMatchesPin(singleMicWidget, "input-picker", null, ["mic-2"])).toBe(false);
    expect(widgetMatchesPin(singleMicWidget, "input-picker", null, null)).toBe(false);

    expect(widgetMatchesPin(fullPickerWidget, "input-picker", null, null)).toBe(true);
    expect(widgetMatchesPin(fullPickerWidget, "input-picker", null, ["mic-1"])).toBe(false);
  });

  it("rejects duplicate pins and full pages without adding a widget", () => {
    const profile = makeProfile();

    const dup = pinControlToPage(profile, TRAY_ID, "audio-device", "out-1");
    expect(dup.profile).toBeNull();
    expect(dup.error).toBeTruthy();

    const full = pinControlToPage(profile, FULL_ID, "audio-device", "out-2");
    expect(full.profile).toBeNull();
    expect(full.error).toBeTruthy();
  });

  it("pins via DeckSession.apply in exactly one undo entry and reverts cleanly with undoIfLatest", async () => {
    const saveFn = vi.fn(async () => {});
    const session = new DeckSession(saveFn);
    session.load(makeProfile());

    let createdId = "";
    const applyRes = session.apply("pin", (base) => {
      const pinned = pinControlToPage(base, HOME_ID, "input-picker", null, ["mic-1"]);
      if (pinned.error || !pinned.profile || !pinned.widgetId) {
        throw new Error(pinned.error ?? "pin failed");
      }
      createdId = pinned.widgetId;
      return pinned.profile;
    });

    expect(applyRes.ok).toBe(true);
    expect(createdId).toBeTruthy();
    expect(session.undoStack).toHaveLength(1);
    expect(validateDeck(session.shown!)).toBeNull();

    const homeAfter = session.shown!.Pages.find((p) => p.Id === HOME_ID)!;
    const pinnedWidget = homeAfter.Widgets.find((w) => w.Id === createdId);
    expect(pinnedWidget).toBeDefined();
    expect(pinnedWidget?.Kind).toBe("input-picker");
    expect(pinnedWidget?.Items).toEqual(["mic-1"]);

    // Subsequent evaluatePinPages now flags HOME_ID as already holding this mic pin.
    const nextEval = evaluatePinPages(session.shown!, "input-picker", null, ["mic-1"]);
    expect(nextEval.find((o) => o.page.Id === HOME_ID)?.status).toBe("present");

    const undoId = session.latestUndoId!;
    const undone = session.undoIfLatest(undoId);
    expect(undone.ok).toBe(true);
    await session.waitForIdle();

    const homeReverted = session.shown!.Pages.find((p) => p.Id === HOME_ID)!;
    expect(homeReverted.Widgets.some((w) => w.Id === createdId)).toBe(false);
    expect(session.undoStack).toHaveLength(0);
  });
});
