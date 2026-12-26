import { describe, expect, it } from "vitest";
import type { DeckPage, DeckProfile, DeckWidget } from "$lib/api/types";
import { intersects, validateDeck } from "$lib/deck/rules";
import { reorderStackedWidget, stackedOrder } from "$lib/deck/stacked";

const HOME_ID = "11111111-1111-4111-8111-111111111111";
const W1 = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1";
const W2 = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa2";
const W3 = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa3";
const W4 = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa4";
const W5 = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa5";

function makeWidget(overrides: Partial<DeckWidget> & { Id: string }): DeckWidget {
  return {
    Kind: "lock",
    Title: "",
    X: 0,
    Y: 0,
    Width: 1,
    Height: 1,
    Target: null,
    Text: null,
    Accent: "auto",
    ...overrides,
  };
}

function makeProfile(widgets: DeckWidget[], columns = 4): DeckProfile {
  const page: DeckPage = {
    Id: HOME_ID,
    Name: "主页",
    Position: 0,
    Columns: columns,
    Widgets: widgets,
  };
  return {
    Version: 1,
    HomePageId: HOME_ID,
    Columns: columns,
    Pages: [page],
  };
}

function assertValidAndNoOverlap(profile: DeckProfile): void {
  expect(validateDeck(profile)).toBeNull();
  const page = profile.Pages[0];
  for (let i = 0; i < page.Widgets.length; i++) {
    for (let j = i + 1; j < page.Widgets.length; j++) {
      const a = page.Widgets[i];
      const b = page.Widgets[j];
      expect(intersects(a, b.X, b.Y, b.Width, b.Height)).toBe(false);
    }
  }
}

describe("reorderStackedWidget", () => {
  it("moves mixed-size widgets up and down in stacked order while keeping wide layout valid with zero overlap", () => {
    const profile = makeProfile([
      makeWidget({ Id: W1, Kind: "output-volume", X: 0, Y: 0, Width: 4, Height: 1 }),
      makeWidget({ Id: W2, Kind: "lock", X: 0, Y: 1, Width: 1, Height: 1 }),
      makeWidget({ Id: W3, Kind: "performance", X: 1, Y: 1, Width: 2, Height: 1 }),
      makeWidget({ Id: W4, Kind: "mixer", X: 0, Y: 2, Width: 4, Height: 3 }),
      makeWidget({ Id: W5, Kind: "screen-off", X: 3, Y: 1, Width: 1, Height: 1 }),
    ]);

    expect(stackedOrder(profile.Pages[0].Widgets).map((w) => w.Id)).toEqual([
      W1,
      W2,
      W3,
      W5,
      W4,
    ]);

    // Move the 4x3 mixer (W4) up above W5, then above W3, then above W2, then above W1.
    let current = profile.Pages[0];
    const expectedOrders = [
      [W1, W2, W3, W4, W5],
      [W1, W2, W4, W3, W5],
      [W1, W4, W2, W3, W5],
      [W4, W1, W2, W3, W5],
    ];

    for (const want of expectedOrders) {
      const res = reorderStackedWidget(current, 4, W4, -1);
      expect(res.error).toBeNull();
      expect(res.changed).toBe(true);
      expect(res.page).not.toBeNull();
      current = res.page!;

      expect(stackedOrder(current.Widgets).map((w) => w.Id)).toEqual(want);
      // Sizes remain preserved.
      expect(current.Widgets.find((w) => w.Id === W4)).toMatchObject({ Width: 4, Height: 3 });
      expect(current.Widgets.find((w) => w.Id === W3)).toMatchObject({ Width: 2, Height: 1 });
      assertValidAndNoOverlap({ ...profile, Pages: [current] });
    }

    // Move W4 back down one step.
    const down = reorderStackedWidget(current, 4, W4, 1);
    expect(down.error).toBeNull();
    expect(down.changed).toBe(true);
    expect(stackedOrder(down.page!.Widgets).map((w) => w.Id)).toEqual([W1, W4, W2, W3, W5]);
    assertValidAndNoOverlap({ ...profile, Pages: [down.page!] });
  });

  it("uses clean coordinate swap when adjacent equal-sized widgets swap, leaving unrelated tiles untouched", () => {
    const profile = makeProfile([
      makeWidget({ Id: W1, Kind: "lock", X: 0, Y: 0, Width: 1, Height: 1 }),
      makeWidget({ Id: W2, Kind: "screen-off", X: 2, Y: 0, Width: 1, Height: 1 }),
      makeWidget({ Id: W3, Kind: "note", X: 0, Y: 5, Width: 4, Height: 1, Text: "keep y=5" }),
    ]);

    const res = reorderStackedWidget(profile.Pages[0], 4, W2, -1);
    expect(res.error).toBeNull();
    expect(res.changed).toBe(true);
    const updated = res.page!;

    expect(stackedOrder(updated.Widgets).map((w) => w.Id)).toEqual([W2, W1, W3]);
    expect(updated.Widgets.find((w) => w.Id === W2)).toMatchObject({ X: 0, Y: 0 });
    expect(updated.Widgets.find((w) => w.Id === W1)).toMatchObject({ X: 2, Y: 0 });
    // Unrelated tile kept its intentional row gap at Y=5.
    expect(updated.Widgets.find((w) => w.Id === W3)).toMatchObject({ X: 0, Y: 5 });
    assertValidAndNoOverlap({ ...profile, Pages: [updated] });
  });

  it("handles tall widgets alongside small widgets without overlap on 2-column and 6-column pages", () => {
    for (const cols of [2, 6]) {
      const profile = makeProfile(
        [
          makeWidget({ Id: W1, Kind: "note", X: 0, Y: 0, Width: 1, Height: 2, Text: "tall" }),
          makeWidget({ Id: W2, Kind: "lock", X: 1, Y: 0, Width: 1, Height: 1 }),
          makeWidget({ Id: W3, Kind: "output-volume", X: 0, Y: 2, Width: cols, Height: 1 }),
        ],
        cols
      );

      const res = reorderStackedWidget(profile.Pages[0], cols, W3, -1);
      expect(res.error).toBeNull();
      expect(res.changed).toBe(true);
      expect(stackedOrder(res.page!.Widgets).map((w) => w.Id)).toEqual([W1, W3, W2]);
      assertValidAndNoOverlap({ ...profile, Pages: [res.page!] });
    }
  });

  it("treats out-of-bounds boundary moves as safe no-ops", () => {
    const profile = makeProfile([
      makeWidget({ Id: W1, X: 0, Y: 0 }),
      makeWidget({ Id: W2, X: 1, Y: 0 }),
    ]);

    const topUp = reorderStackedWidget(profile.Pages[0], 4, W1, -1);
    expect(topUp.error).toBeNull();
    expect(topUp.changed).toBe(false);

    const bottomDown = reorderStackedWidget(profile.Pages[0], 4, W2, 1);
    expect(bottomDown.error).toBeNull();
    expect(bottomDown.changed).toBe(false);
  });
});
