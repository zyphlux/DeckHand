import { describe, expect, it, vi } from "vitest";
import type { DeckProfile, DeckWidget } from "$lib/api/types";
import {
  isValidLaunchTarget,
  resizePageColumns,
  validateDeck,
} from "$lib/deck/rules";
import { DeckSession, MAX_UNDO_SNAPSHOTS } from "$lib/deck/session.svelte";

const HOME_ID = "11111111-1111-4111-8111-111111111111";
const PAGE2_ID = "22222222-2222-4222-8222-222222222222";
const W1_ID = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1";
const W2_ID = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa2";
const W3_ID = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa3";

function makeWidget(overrides: Partial<DeckWidget> = {}): DeckWidget {
  return {
    Id: W1_ID,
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

function makeProfile(widgets: DeckWidget[] = [makeWidget()]): DeckProfile {
  return {
    Version: 1,
    HomePageId: HOME_ID,
    Columns: 4,
    Pages: [
      {
        Id: HOME_ID,
        Name: "主页",
        Position: 0,
        Columns: 4,
        Widgets: widgets,
      },
    ],
  };
}

interface Deferred<T = void> {
  promise: Promise<T>;
  resolve: (value: T | PromiseLike<T>) => void;
  reject: (reason?: unknown) => void;
}

function deferred<T = void>(): Deferred<T> {
  let resolve!: (value: T | PromiseLike<T>) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

describe("DeckSession", () => {
  it("serializes rapid applies while one save is slow and saves the final state last without overlap", async () => {
    const savedTitles: string[] = [];
    const gates: Deferred[] = [];
    let inFlight = 0;
    let maxInFlight = 0;

    const saveFn = vi.fn(async (profile: DeckProfile) => {
      inFlight += 1;
      maxInFlight = Math.max(maxInFlight, inFlight);
      savedTitles.push(profile.Pages[0].Widgets[0].Title);
      const gate = deferred();
      gates.push(gate);
      try {
        await gate.promise;
      } finally {
        inFlight -= 1;
      }
    });

    const session = new DeckSession(saveFn);
    session.load(makeProfile());

    const r1 = session.apply("rename 1", (p) => {
      p.Pages[0].Widgets[0].Title = "First";
    });
    expect(r1.ok).toBe(true);
    expect(session.status).toBe("saving");
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("First");
    expect(saveFn).toHaveBeenCalledTimes(1);

    // Two rapid applies while save 1 is still in flight.
    const r2 = session.apply("rename 2", (p) => {
      p.Pages[0].Widgets[0].Title = "Second";
    });
    const r3 = session.apply("rename 3", (p) => {
      p.Pages[0].Widgets[0].Title = "Final";
    });
    expect(r2.ok).toBe(true);
    expect(r3.ok).toBe(true);
    expect(saveFn).toHaveBeenCalledTimes(1);
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("Final");

    // Finish save 1 -> older completion must NOT overwrite newer shown ("Final").
    gates[0].resolve();
    await Promise.resolve();
    await Promise.resolve();

    expect(session.confirmed?.Pages[0].Widgets[0].Title).toBe("First");
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("Final");
    expect(saveFn).toHaveBeenCalledTimes(2);
    expect(savedTitles).toEqual(["First", "Final"]);

    // Finish save 2 -> idle, confirmed equals final state.
    gates[1].resolve();
    await session.waitForIdle();

    expect(maxInFlight).toBe(1);
    expect(session.status).toBe("idle");
    expect(session.confirmed?.Pages[0].Widgets[0].Title).toBe("Final");
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("Final");
  });

  it("rolls back shown and undo history on save failure, then retries cleanly", async () => {
    let shouldFail = true;
    const saveFn = vi.fn(async () => {
      if (shouldFail) {
        throw new Error("磁盘已满");
      }
    });
    const errors: Array<{ message: string; retry: () => void }> = [];

    const session = new DeckSession(saveFn, {
      onSaveError: (message, retry) => errors.push({ message, retry }),
    });
    session.load(makeProfile([makeWidget({ Title: "Original" })]));

    // First edit succeeds so we have real undo history before the failing edit.
    shouldFail = false;
    session.apply("step 1", (p) => {
      p.Pages[0].Widgets[0].Title = "Step 1";
    });
    await session.waitForIdle();
    expect(session.confirmed?.Pages[0].Widgets[0].Title).toBe("Step 1");
    expect(session.undoStack).toHaveLength(1);

    // Second edit fails to save.
    shouldFail = true;
    session.apply("step 2", (p) => {
      p.Pages[0].Widgets[0].Title = "Step 2";
    });
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("Step 2");

    await session.waitForIdle();

    expect(session.status).toBe("failed");
    expect(session.lastError).toBe("磁盘已满");
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("Step 1");
    expect(session.confirmed?.Pages[0].Widgets[0].Title).toBe("Step 1");
    // Undo stack rolled back cleanly to match confirmed state (no ghost "Step 1" entry).
    expect(session.undoStack).toHaveLength(1);
    expect(session.undoStack[0].snapshot.Pages[0].Widgets[0].Title).toBe("Original");
    expect(errors).toHaveLength(1);
    expect(errors[0].message).toBe("磁盘已满");

    // Retry now succeeds and restores Step 2 + coherent undo stack.
    shouldFail = false;
    await session.retry();

    expect(session.status).toBe("idle");
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("Step 2");
    expect(session.confirmed?.Pages[0].Widgets[0].Title).toBe("Step 2");
    expect(session.undoStack).toHaveLength(2);

    // Undo steps cleanly Step 2 -> Step 1 -> Original.
    session.undo();
    await session.waitForIdle();
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("Step 1");
    session.undo();
    await session.waitForIdle();
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("Original");
  });

  it("supports undo and redo coherently even immediately after a rollback (without retry)", async () => {
    let failNext = false;
    const saveFn = vi.fn(async () => {
      if (failNext) {
        failNext = false;
        throw new Error("保存失败");
      }
    });

    const session = new DeckSession(saveFn);
    session.load(makeProfile([makeWidget({ Title: "V0" })]));

    session.apply("to V1", (p) => {
      p.Pages[0].Widgets[0].Title = "V1";
    });
    await session.waitForIdle();

    // Failing edit to V2 rolls back to V1.
    failNext = true;
    session.apply("to V2", (p) => {
      p.Pages[0].Widgets[0].Title = "V2";
    });
    await session.waitForIdle();
    expect(session.status).toBe("failed");
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("V1");

    // Pressing Undo after rollback immediately undoes V1 -> V0 (not a no-op).
    const undoRes = session.undo();
    expect(undoRes.ok).toBe(true);
    await session.waitForIdle();
    expect(session.status).toBe("idle");
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("V0");
    expect(session.confirmed?.Pages[0].Widgets[0].Title).toBe("V0");

    // Redo goes cleanly V0 -> V1.
    const redoRes = session.redo();
    expect(redoRes.ok).toBe(true);
    await session.waitForIdle();
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("V1");
    expect(session.canRedo).toBe(false);
  });

  it("snapshots edit session and reverts all edits made during that session (and revert is undoable)", async () => {
    const saveFn = vi.fn(async () => {});
    const session = new DeckSession(saveFn);
    session.load(makeProfile([makeWidget({ Title: "Before" })]));

    session.beginEditSession();
    expect(session.hasEditSessionChanges).toBe(false);

    session.apply("edit 1", (p) => {
      p.Pages[0].Widgets[0].Title = "Mid";
    });
    session.apply("edit 2", (p) => {
      p.Pages[0].Name = "新名称";
      p.Pages[0].Widgets[0].Accent = "amber";
    });
    await session.waitForIdle();

    expect(session.hasEditSessionChanges).toBe(true);

    const rev = session.revertEditSession();
    expect(rev.ok).toBe(true);
    await session.waitForIdle();

    expect(session.shown?.Pages[0].Name).toBe("主页");
    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("Before");
    expect(session.shown?.Pages[0].Widgets[0].Accent).toBe("auto");
    expect(session.hasEditSessionChanges).toBe(false);

    // Reverting an edit session is itself undoable.
    session.undo();
    await session.waitForIdle();
    expect(session.shown?.Pages[0].Name).toBe("新名称");
    expect(session.shown?.Pages[0].Widgets[0].Accent).toBe("amber");
  });

  it("rejects invalid ops without changing shown, confirmed, undo stack, or calling save", async () => {
    const saveFn = vi.fn(async () => {});
    const session = new DeckSession(saveFn);
    session.load(makeProfile([makeWidget({ Title: "Good" })]));

    const badOverlap = session.apply("overlap", (p) => {
      p.Pages[0].Widgets.push(
        makeWidget({ Id: W2_ID, Kind: "lock", X: 0, Y: 0, Width: 1, Height: 1 })
      );
    });
    expect(badOverlap.ok).toBe(false);
    expect(badOverlap.error).toBeTruthy();

    const badLaunch = session.apply("bad launch", (p) => {
      p.Pages[0].Widgets.push(
        makeWidget({
          Id: W2_ID,
          Kind: "launch",
          X: 0,
          Y: 1,
          Width: 1,
          Height: 1,
          Target: "javascript:alert(1)",
        })
      );
    });
    expect(badLaunch.ok).toBe(false);

    const badPreset = session.apply("bad preset", (p) => {
      p.Pages[0].Widgets.push(
        makeWidget({
          Id: W2_ID,
          Kind: "preset",
          X: 0,
          Y: 1,
          Width: 1,
          Height: 1,
          Command: "audio.volume.set",
          Value: 150,
        })
      );
    });
    expect(badPreset.ok).toBe(false);

    expect(session.shown?.Pages[0].Widgets).toHaveLength(1);
    expect(session.confirmed?.Pages[0].Widgets).toHaveLength(1);
    expect(session.undoStack).toHaveLength(0);
    expect(session.status).toBe("idle");
    expect(saveFn).not.toHaveBeenCalled();
  });

  it("coalesces rapid text edits within the coalesce window into one undo step", async () => {
    vi.useFakeTimers();
    let clock = 1000;
    const saveFn = vi.fn(async () => {});
    const session = new DeckSession(saveFn, { now: () => clock });
    session.load(makeProfile([makeWidget({ Title: "" })]));

    session.apply(
      "title",
      (p) => {
        p.Pages[0].Widgets[0].Title = "H";
      },
      { coalesceKey: `widget:${W1_ID}:title`, coalesceMs: 400 }
    );
    clock += 100;
    session.apply(
      "title",
      (p) => {
        p.Pages[0].Widgets[0].Title = "Hi";
      },
      { coalesceKey: `widget:${W1_ID}:title`, coalesceMs: 400 }
    );

    expect(session.shown?.Pages[0].Widgets[0].Title).toBe("Hi");
    expect(session.undoStack).toHaveLength(1);
    expect(saveFn).not.toHaveBeenCalled();

    await vi.advanceTimersByTimeAsync(400);
    await session.waitForIdle();
    expect(saveFn).toHaveBeenCalledTimes(1);
    expect(session.confirmed?.Pages[0].Widgets[0].Title).toBe("Hi");

    // Edit after the 400ms window creates a second undo entry.
    clock += 500;
    session.apply(
      "title",
      (p) => {
        p.Pages[0].Widgets[0].Title = "Hi!";
      },
      { coalesceKey: `widget:${W1_ID}:title`, coalesceMs: 400 }
    );
    expect(session.undoStack).toHaveLength(2);

    vi.useRealTimers();
  });

  it("caps undo history at 20 snapshots", async () => {
    const saveFn = vi.fn(async () => {});
    const session = new DeckSession(saveFn);
    session.load(makeProfile([makeWidget({ Title: "0" })]));

    for (let i = 1; i <= 25; i++) {
      session.apply(`edit ${i}`, (p) => {
        p.Pages[0].Widgets[0].Title = String(i);
      });
    }
    await session.waitForIdle();

    expect(session.undoStack).toHaveLength(MAX_UNDO_SNAPSHOTS);
    expect(session.undoStack[0].snapshot.Pages[0].Widgets[0].Title).toBe("5");
  });

  it("reflows overflowing widgets when reducing page columns and reverts cleanly on undo", async () => {
    const saveFn = vi.fn(async () => {});
    const session = new DeckSession(saveFn);
    const initial = makeProfile([
      makeWidget({ Id: W1_ID, Kind: "output-volume", X: 0, Y: 0, Width: 4, Height: 1 }),
      makeWidget({ Id: W2_ID, Kind: "lock", X: 3, Y: 1, Width: 1, Height: 1 }),
      makeWidget({ Id: W3_ID, Kind: "screen-off", X: 2, Y: 1, Width: 1, Height: 1 }),
    ]);
    session.load(initial);

    const res = session.apply("columns 2", (p) => {
      const resized = resizePageColumns(p.Pages[0], 2);
      if (resized.error || !resized.page) throw new Error(resized.error ?? "resize failed");
      p.Pages[0] = resized.page;
    });
    expect(res.ok).toBe(true);
    await session.waitForIdle();

    const pageAfter = session.shown!.Pages[0];
    expect(pageAfter.Columns).toBe(2);
    for (const w of pageAfter.Widgets) {
      expect(w.Width).toBeLessThanOrEqual(2);
      expect(w.X + w.Width).toBeLessThanOrEqual(2);
    }
    expect(validateDeck(session.shown!)).toBeNull();

    session.undo();
    await session.waitForIdle();
    const pageReverted = session.shown!.Pages[0];
    expect(pageReverted.Columns).toBe(4);
    expect(pageReverted.Widgets.find((w) => w.Id === W1_ID)?.Width).toBe(4);
    expect(pageReverted.Widgets.find((w) => w.Id === W2_ID)?.X).toBe(3);
  });
});

describe("DeckSession undo toast targeting", () => {
  it("undoes only the operation that raised the toast", async () => {
    const session = new DeckSession(vi.fn(async () => {}));
    session.load(makeProfile([makeWidget(), makeWidget({ Id: W2_ID, Y: 1 })]));

    session.apply("remove", (p) => {
      p.Pages[0].Widgets = p.Pages[0].Widgets.filter((w) => w.Id !== W2_ID);
    });
    const toastId = session.latestUndoId;
    expect(toastId).not.toBeNull();

    // While the toast is still showing, the user makes another change.
    session.apply("color", (p) => {
      p.Pages[0].Widgets[0].Accent = "amber";
    });
    await session.waitForIdle();

    const stale = session.undoIfLatest(toastId!);
    expect(stale.ok).toBe(false);
    expect(session.shown?.Pages[0].Widgets[0].Accent).toBe("amber");
    expect(session.shown?.Pages[0].Widgets).toHaveLength(1);

    // With no newer change, the toast's undo restores the removed widget.
    session.undo();
    const fresh = session.undoIfLatest(toastId!);
    expect(fresh.ok).toBe(true);
    await session.waitForIdle();
    expect(session.shown?.Pages[0].Widgets).toHaveLength(2);
  });
});

describe("Rust validation parity (deck.rs & command.rs)", () => {
  describe("launch target rules", () => {
    it("accepts valid absolute paths, URLs, ms-settings, and shell:AppsFolder ids", () => {
      expect(isValidLaunchTarget("C:\\Windows\\System32\\notepad.exe")).toBe(true);
      expect(isValidLaunchTarget("C:/Windows/notepad.exe")).toBe(true);
      expect(isValidLaunchTarget("C:\\")).toBe(true);
      expect(isValidLaunchTarget("\\\\server\\share\\tool.exe")).toBe(true);
      expect(isValidLaunchTarget("http://example.com")).toBe(true);
      expect(isValidLaunchTarget("https://example.com/path?a=1#hash")).toBe(true);
      expect(isValidLaunchTarget("HTTP://EXAMPLE.COM")).toBe(true);
      expect(isValidLaunchTarget("ms-settings:sound")).toBe(true);
      expect(isValidLaunchTarget("ms-settings:privacy-microphone")).toBe(true);
      expect(isValidLaunchTarget("MS-SETTINGS:display")).toBe(true);
      expect(
        isValidLaunchTarget("shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App")
      ).toBe(true);
      // Exactly 2048 chars is allowed.
      const prefix = "https://example.com/";
      expect(isValidLaunchTarget(prefix + "a".repeat(2048 - prefix.length))).toBe(true);
    });

    it("rejects empty, relative, bad scheme, whitespace, device paths, traversal, and >2048 chars", () => {
      expect(isValidLaunchTarget(null)).toBe(false);
      expect(isValidLaunchTarget("")).toBe(false);
      expect(isValidLaunchTarget("   ")).toBe(false);
      expect(isValidLaunchTarget(" https://example.com")).toBe(false);
      expect(isValidLaunchTarget("https://example.com ")).toBe(false);
      expect(isValidLaunchTarget("notepad.exe")).toBe(false);
      expect(isValidLaunchTarget(".\\app.exe")).toBe(false);
      expect(isValidLaunchTarget("foo\\bar.exe")).toBe(false);
      expect(isValidLaunchTarget("C:relative.exe")).toBe(false);
      expect(isValidLaunchTarget("/usr/bin/env")).toBe(false);
      expect(isValidLaunchTarget("\\\\?\\C:\\Windows\\notepad.exe")).toBe(false);
      expect(isValidLaunchTarget("\\\\.\\PhysicalDrive0")).toBe(false);
      expect(isValidLaunchTarget("C:\\foo\\bar:stream")).toBe(false);
      expect(isValidLaunchTarget('C:\\foo\\"quoted".exe')).toBe(false);
      expect(isValidLaunchTarget("C:\\foo\\bad*name.exe")).toBe(false);
      expect(isValidLaunchTarget("C:\\foo\\line\nbreak.exe")).toBe(false);
      expect(isValidLaunchTarget("file:///C:/Windows/notepad.exe")).toBe(false);
      expect(isValidLaunchTarget("javascript:alert(1)")).toBe(false);
      expect(isValidLaunchTarget("ftp://example.com/file")).toBe(false);
      expect(isValidLaunchTarget("cmd:calc")).toBe(false);
      expect(isValidLaunchTarget("https://")).toBe(false);
      expect(isValidLaunchTarget("https:///no-host")).toBe(false);
      expect(isValidLaunchTarget("https://example.com\\slash")).toBe(false);
      expect(isValidLaunchTarget("https://example.com/has space")).toBe(false);
      expect(isValidLaunchTarget("ms-settings:/sound")).toBe(false);
      expect(isValidLaunchTarget("ms-settings://sound")).toBe(false);
      expect(isValidLaunchTarget("shell:AppsFolder\\")).toBe(false);
      expect(isValidLaunchTarget("shell:AppsFolder\\..\\escape")).toBe(false);
      // 2049 chars exceeds 2048 UTF-16 limit.
      const prefix = "https://example.com/";
      expect(isValidLaunchTarget(prefix + "a".repeat(2049 - prefix.length))).toBe(false);
    });

    it("enforces launch target rules inside validateDeck", () => {
      const valid = makeProfile([
        makeWidget({ Kind: "launch", Width: 1, Target: "ms-settings:sound" }),
      ]);
      expect(validateDeck(valid)).toBeNull();

      const missingTarget = makeProfile([
        makeWidget({ Kind: "launch", Width: 1, Target: null }),
      ]);
      expect(validateDeck(missingTarget)).not.toBeNull();

      const relativeTarget = makeProfile([
        makeWidget({ Kind: "launch", Width: 1, Target: "relative\\app.exe" }),
      ]);
      expect(validateDeck(relativeTarget)).not.toBeNull();

      const badScheme = makeProfile([
        makeWidget({ Kind: "launch", Width: 1, Target: "file:///C:/Windows/notepad.exe" }),
      ]);
      expect(validateDeck(badScheme)).not.toBeNull();
    });
  });

  describe("preset Command and Value rules", () => {
    const allowedCommands = [
      "audio.volume.set",
      "audio.input.volume.set",
      "display.brightness.set",
      "display.sdrWhiteLevel.set",
      "audio.app.volume.set",
    ] as const;

    it("accepts all 5 allowed commands with Value in 0..100", () => {
      for (const cmd of allowedCommands) {
        for (const val of [0, 35, 100]) {
          const p = makeProfile([
            makeWidget({ Kind: "preset", Width: 1, Command: cmd, Value: val }),
          ]);
          expect(validateDeck(p)).toBeNull();
        }
      }
    });

    it("rejects unknown or missing Command, and missing, negative, >100, or NaN Value", () => {
      expect(
        validateDeck(
          makeProfile([
            makeWidget({ Kind: "preset", Width: 1, Command: "system.lock", Value: 50 }),
          ])
        )
      ).not.toBeNull();

      expect(
        validateDeck(
          makeProfile([makeWidget({ Kind: "preset", Width: 1, Command: null, Value: 50 })])
        )
      ).not.toBeNull();

      expect(
        validateDeck(
          makeProfile([
            makeWidget({ Kind: "preset", Width: 1, Command: "audio.volume.set", Value: undefined }),
          ])
        )
      ).not.toBeNull();

      expect(
        validateDeck(
          makeProfile([
            makeWidget({ Kind: "preset", Width: 1, Command: "audio.volume.set", Value: -1 }),
          ])
        )
      ).not.toBeNull();

      expect(
        validateDeck(
          makeProfile([
            makeWidget({ Kind: "preset", Width: 1, Command: "audio.volume.set", Value: 101 }),
          ])
        )
      ).not.toBeNull();

      expect(
        validateDeck(
          makeProfile([
            makeWidget({ Kind: "preset", Width: 1, Command: "audio.volume.set", Value: Number.NaN }),
          ])
        )
      ).not.toBeNull();
    });

    it("rejects blank or whitespace-only Items entries matching Rust named()", () => {
      const p = makeProfile([
        makeWidget({ Kind: "output-picker", Items: ["out-1", "   "] }),
      ]);
      expect(validateDeck(p)).not.toBeNull();

      const ok = makeProfile([
        makeWidget({ Kind: "output-picker", Items: ["out-1", "out-2"] }),
      ]);
      expect(validateDeck(ok)).toBeNull();
    });

    it("validates FlyoutPageId references an existing page", () => {
      const missing = makeProfile();
      missing.FlyoutPageId = PAGE2_ID;
      expect(validateDeck(missing)).not.toBeNull();

      const valid = makeProfile();
      valid.FlyoutPageId = HOME_ID;
      expect(validateDeck(valid)).toBeNull();
    });
  });
});
