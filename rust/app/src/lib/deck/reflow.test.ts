import { describe, expect, it } from "vitest";
import type { DeckWidget } from "$lib/api/types";
import { intersects, MAX_ROWS } from "$lib/deck/rules";
import { reflowMove, reflowPlace, reflowRemove, reflowResize } from "$lib/deck/reflow";

function w(id: string, X: number, Y: number, Width = 1, Height = 1): DeckWidget {
  return {
    Id: id,
    Kind: "lock",
    Title: "",
    X,
    Y,
    Width,
    Height,
    Target: null,
    Text: null,
    Accent: "auto",
  };
}

function pos(widgets: DeckWidget[]): Record<string, string> {
  return Object.fromEntries(
    widgets.map((x) => [x.Id, `${x.X},${x.Y} ${x.Width}x${x.Height}`])
  );
}

function expectNoOverlap(widgets: DeckWidget[]): void {
  for (let i = 0; i < widgets.length; i++) {
    for (let j = i + 1; j < widgets.length; j++) {
      const a = widgets[i];
      const b = widgets[j];
      expect(intersects(a, b.X, b.Y, b.Width, b.Height), `${a.Id} vs ${b.Id}`).toBe(false);
    }
  }
}

function moved(res: ReturnType<typeof reflowMove>): DeckWidget[] {
  if (!res.ok) throw new Error("expected reflow to succeed");
  expectNoOverlap(res.widgets);
  return res.widgets;
}

describe("reflowMove", () => {
  it("places into a free slot without touching anything else", () => {
    const list = [w("a", 0, 0), w("b", 1, 0)];
    const out = moved(reflowMove(list, 4, "a", { X: 3, Y: 2 }));
    expect(pos(out)).toEqual({ a: "3,2 1x1", b: "1,0 1x1" });
  });

  it("swaps two same-size widgets", () => {
    // Speakers slider dropped onto the microphone slider (the reported case).
    const list = [w("spk", 0, 0, 4), w("clock", 0, 1), w("mic", 0, 2, 4)];
    const out = moved(reflowMove(list, 4, "spk", { X: 0, Y: 2 }));
    expect(pos(out)).toEqual({ spk: "0,2 4x1", clock: "0,1 1x1", mic: "0,0 4x1" });
  });

  it("swaps 1x1 tiles in the same row", () => {
    const list = [w("a", 0, 0), w("b", 1, 0), w("c", 2, 0)];
    const out = moved(reflowMove(list, 4, "a", { X: 2, Y: 0 }));
    expect(pos(out)).toEqual({ a: "2,0 1x1", b: "1,0 1x1", c: "0,0 1x1" });
  });

  it("pushes widgets down when dragging up onto several of them", () => {
    const list = [w("l", 0, 0, 2), w("r", 2, 0, 2), w("mid", 0, 1, 4), w("bar", 0, 2, 4)];
    const out = moved(reflowMove(list, 4, "bar", { X: 0, Y: 0 }));
    // bar's old row is refilled from above, so no hole is left at the bottom.
    expect(pos(out)).toEqual({ bar: "0,0 4x1", l: "0,1 2x1", r: "2,1 2x1", mid: "0,2 4x1" });
  });

  it("lifts widgets into the old spot when dragging down", () => {
    const list = [w("bar", 0, 0, 4), w("l", 0, 1, 2), w("r", 2, 1, 2), w("next", 0, 2, 4)];
    const out = moved(reflowMove(list, 4, "bar", { X: 0, Y: 1 }));
    expect(pos(out)).toEqual({ bar: "0,1 4x1", l: "0,0 2x1", r: "2,0 2x1", next: "0,2 4x1" });
  });

  it("pushes rather than swaps when the hit widget does not fit the old spot", () => {
    const list = [w("small", 3, 0), w("wide", 0, 1, 4)];
    const out = moved(reflowMove(list, 4, "small", { X: 0, Y: 1 }));
    // wide is pushed below; row 0 keeps its intentional gap at columns 0-2.
    expect(pos(out)).toEqual({ small: "0,1 1x1", wide: "0,2 4x1" });
  });

  it("keeps gaps the user left on purpose", () => {
    const list = [w("a", 0, 0), w("b", 1, 0), w("far", 0, 5)];
    const out = moved(reflowMove(list, 4, "a", { X: 1, Y: 0 }));
    expect(pos(out).far).toBe("0,5 1x1");
  });

  it("cascades pushes through widgets further down", () => {
    const list = [w("l", 0, 0, 2), w("r", 2, 0, 2), w("n1", 0, 1, 4), w("n2", 0, 2, 4), w("tile", 3, 4)];
    const out = moved(reflowMove(list, 4, "tile", { X: 1, Y: 0 }));
    // tile hits only l, but l (2 wide) cannot fit at tile's old column 3, so push.
    expect(pos(out)).toEqual({
      tile: "1,0 1x1",
      l: "0,1 2x1",
      r: "2,0 2x1",
      n1: "0,2 4x1",
      n2: "0,3 4x1",
    });
  });

  it("fails when the push would run past the last row", () => {
    const list: DeckWidget[] = [];
    for (let y = 0; y < MAX_ROWS - 1; y++) list.push(w(`f${y}`, 0, y, 4));
    list.push(w("x", 3, MAX_ROWS - 1), w("y", 0, MAX_ROWS - 1));
    expect(reflowMove(list, 4, "x", { X: 0, Y: 5 }).ok).toBe(false);
  });

  it("rejects targets outside the grid", () => {
    expect(reflowMove([w("a", 0, 0, 2)], 4, "a", { X: 3, Y: 0 }).ok).toBe(false);
  });
});

describe("reflowResize", () => {
  it("grows in place when space is free", () => {
    const res = reflowResize([w("a", 0, 0), w("b", 0, 2)], 4, "a", { Width: 2, Height: 2 });
    expect(res.ok && pos(res.widgets)).toEqual({ a: "0,0 2x2", b: "0,2 1x1" });
  });

  it("pushes covered widgets down", () => {
    const res = reflowResize(
      [w("a", 0, 0), w("b", 1, 0), w("c", 0, 1, 4)],
      4,
      "a",
      { Width: 2, Height: 1 }
    );
    if (!res.ok) throw new Error("expected success");
    expectNoOverlap(res.widgets);
    expect(pos(res.widgets)).toEqual({ a: "0,0 2x1", b: "1,1 1x1", c: "0,2 4x1" });
  });
});

describe("reflowPlace", () => {
  it("applies a size preset by pushing the neighbours on its row down", () => {
    const res = reflowPlace(
      [w("a", 0, 0), w("b", 1, 0), w("c", 2, 0), w("d", 0, 1, 4)],
      4,
      "a",
      { X: 0, Y: 0, Width: 4, Height: 1 }
    );
    if (!res.ok) throw new Error("expected success");
    expectNoOverlap(res.widgets);
    expect(pos(res.widgets)).toEqual({
      a: "0,0 4x1",
      b: "1,1 1x1",
      c: "2,1 1x1",
      d: "0,2 4x1",
    });
  });
});

describe("reflowRemove", () => {
  it("lets the widgets below rise into the removed widget's row", () => {
    const list = [w("vol", 0, 0, 4), w("mic", 0, 1, 4), w("a", 0, 2), w("b", 1, 2)];
    const res = reflowRemove(list, "vol");
    if (!res.ok) throw new Error("expected success");
    expectNoOverlap(res.widgets);
    expect(pos(res.widgets)).toEqual({ mic: "0,0 4x1", a: "0,1 1x1", b: "1,1 1x1" });
  });

  it("only fills the removed cells, so a wider widget below stays put", () => {
    const list = [w("a", 0, 0), w("b", 1, 0), w("wide", 0, 1, 4)];
    const res = reflowRemove(list, "a");
    if (!res.ok) throw new Error("expected success");
    expect(res.changed).toBe(false);
    expect(pos(res.widgets)).toEqual({ b: "1,0 1x1", wide: "0,1 4x1" });
  });

  it("keeps gaps that were already on the page", () => {
    // Row 1 is an intentional empty row; removing "a" must not close it.
    const list = [w("a", 0, 0, 4), w("b", 0, 2, 4)];
    const res = reflowRemove(list, "a");
    if (!res.ok) throw new Error("expected success");
    expect(res.changed).toBe(false);
    expect(pos(res.widgets)).toEqual({ b: "0,2 4x1" });
  });

  it("reports failure for an unknown widget", () => {
    expect(reflowRemove([w("a", 0, 0)], "missing").ok).toBe(false);
  });
});
