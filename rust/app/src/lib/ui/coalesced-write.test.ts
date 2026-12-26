import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  COALESCE_MS,
  createWriteCoordinator,
  writeTargetKey,
  type DocumentEventTarget,
  type WindowEventTarget,
  type WriteTarget,
} from "./coalesced-write";

interface Deferred<T> {
  promise: Promise<T>;
  resolve: (value: T) => void;
  reject: (reason?: unknown) => void;
}

function deferred<T>(): Deferred<T> {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

async function flushMicrotasks(turns = 6): Promise<void> {
  for (let i = 0; i < turns; i += 1) {
    await Promise.resolve();
  }
}

function createFakeWindow(): WindowEventTarget & { emit(type: string): void } {
  const listeners = new Map<string, Set<() => void>>();
  return {
    addEventListener(type: string, listener: () => void) {
      let set = listeners.get(type);
      if (!set) {
        set = new Set();
        listeners.set(type, set);
      }
      set.add(listener);
    },
    removeEventListener(type: string, listener: () => void) {
      listeners.get(type)?.delete(listener);
    },
    emit(type: string) {
      for (const fn of listeners.get(type) ?? []) {
        fn();
      }
    },
  };
}

function createFakeDocument(initialState = "visible"): DocumentEventTarget & {
  visibilityState: string;
  emit(type: string): void;
} {
  const listeners = new Map<string, Set<() => void>>();
  return {
    visibilityState: initialState,
    addEventListener(type: string, listener: () => void) {
      let set = listeners.get(type);
      if (!set) {
        set = new Set();
        listeners.set(type, set);
      }
      set.add(listener);
    },
    removeEventListener(type: string, listener: () => void) {
      listeners.get(type)?.delete(listener);
    },
    emit(type: string) {
      for (const fn of listeners.get(type) ?? []) {
        fn();
      }
    },
  };
}

describe("coalesced-write", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("coalesces rapid inputs into a single write and adopts host-confirmed value", async () => {
    const send = vi.fn(async (_cmd: string, _res: string | null, val: number) => val + 1);
    const coordinator = createWriteCoordinator({ send });

    const writer = coordinator.createWriter({
      command: "audio.volume.set",
      resourceId: null,
      initialValue: 20,
    });

    writer.schedule(30);
    vi.advanceTimersByTime(80);
    writer.schedule(45);
    vi.advanceTimersByTime(80);
    writer.schedule(62);

    expect(writer.snapshot.displayValue).toBe(62);
    expect(writer.snapshot.confirmed).toBe(20);
    expect(writer.snapshot.unconfirmed).toBe(true);
    expect(send).not.toHaveBeenCalled();

    vi.advanceTimersByTime(COALESCE_MS - 1);
    expect(send).not.toHaveBeenCalled();

    vi.advanceTimersByTime(1);
    expect(send).toHaveBeenCalledTimes(1);
    expect(send).toHaveBeenCalledWith("audio.volume.set", null, 62);

    await flushMicrotasks();

    // Host-confirmed value (63) wins over requested 62.
    expect(writer.snapshot.confirmed).toBe(63);
    expect(writer.snapshot.displayValue).toBe(63);
    expect(writer.snapshot.unconfirmed).toBe(false);
    expect(writer.snapshot.hasError).toBe(false);

    writer.destroy();
  });

  it("flushes immediately on pointer-up / pointercancel without duplicate sends", async () => {
    const send = vi.fn(async (_cmd: string, _res: string | null, val: number) => val);
    const coordinator = createWriteCoordinator({ send });

    const writer = coordinator.createWriter({
      command: "display.brightness.set",
      resourceId: "disp-main",
      initialValue: 40,
    });

    writer.beginDrag();
    writer.schedule(55);
    writer.schedule(72);
    expect(send).not.toHaveBeenCalled();

    writer.endDrag();
    expect(send).toHaveBeenCalledTimes(1);
    expect(send).toHaveBeenCalledWith("display.brightness.set", "disp-main", 72);

    await flushMicrotasks();
    vi.advanceTimersByTime(1000);
    expect(send).toHaveBeenCalledTimes(1);

    // Releasing again when nothing is pending sends nothing extra.
    writer.beginDrag();
    writer.endDrag();
    expect(send).toHaveBeenCalledTimes(1);

    writer.destroy();
  });

  it("coalesces keyboard input and flushes immediately on blur", async () => {
    const send = vi.fn(async (_cmd: string, _res: string | null, val: number) => val);
    const coordinator = createWriteCoordinator({ send });

    const writer = coordinator.createWriter({
      command: "audio.input.volume.set",
      resourceId: null,
      initialValue: 50,
    });

    writer.schedule(51);
    vi.advanceTimersByTime(100);
    writer.schedule(52);
    expect(send).not.toHaveBeenCalled();

    // Blur flushes immediately.
    writer.flush();
    expect(send).toHaveBeenCalledTimes(1);
    expect(send).toHaveBeenCalledWith("audio.input.volume.set", null, 52);

    await flushMicrotasks();
    vi.advanceTimersByTime(1000);
    expect(send).toHaveBeenCalledTimes(1);

    writer.destroy();
  });

  it("hands off a pending value on destroy and sends it exactly once", async () => {
    const send = vi.fn(async (_cmd: string, _res: string | null, val: number) => val);
    const onChange = vi.fn();
    const coordinator = createWriteCoordinator({ send });

    const writer = coordinator.createWriter({
      command: "audio.volume.set",
      resourceId: null,
      initialValue: 30,
      onChange,
    });

    writer.schedule(77);
    vi.advanceTimersByTime(50);
    expect(send).not.toHaveBeenCalled();
    expect(coordinator.activeCount).toBe(1);

    const changesBeforeDestroy = onChange.mock.calls.length;
    writer.destroy();
    expect(coordinator.activeCount).toBe(0);

    await flushMicrotasks();
    expect(send).toHaveBeenCalledTimes(1);
    expect(send).toHaveBeenCalledWith("audio.volume.set", null, 77);

    // Destroyed writer timer was cleared; advancing timers sends nothing further.
    vi.advanceTimersByTime(2000);
    await flushMicrotasks();
    expect(send).toHaveBeenCalledTimes(1);
    expect(onChange).toHaveBeenCalledTimes(changesBeforeDestroy);
  });

  it("uses latest-wins per command+resource key in write-behind", async () => {
    const calls: Array<{ cmd: string; res: string | null; val: number }> = [];
    const gates: Array<Deferred<number>> = [];
    const send = vi.fn((cmd: string, res: string | null, val: number) => {
      calls.push({ cmd, res, val });
      const d = deferred<number>();
      gates.push(d);
      return d.promise;
    });

    const coordinator = createWriteCoordinator({ send });

    // Case 1: two writers for the same key destroy in the same tick -> only latest value sent.
    const w1 = coordinator.createWriter({
      command: "audio.volume.set",
      resourceId: null,
      initialValue: 20,
    });
    const w2 = coordinator.createWriter({
      command: "audio.volume.set",
      resourceId: null,
      initialValue: 20,
    });
    w1.schedule(35);
    w2.schedule(82);
    w1.destroy();
    w2.destroy();

    await flushMicrotasks();
    expect(calls).toEqual([{ cmd: "audio.volume.set", res: null, val: 82 }]);
    gates[0].resolve(82);
    await flushMicrotasks();

    // Case 2: while an earlier write is in flight for disp-1, multiple handoffs for disp-1
    // collapse to the latest value, while disp-2 sends independently.
    const d1 = coordinator.createWriter({
      command: "display.brightness.set",
      resourceId: "disp-1",
      initialValue: 10,
    });
    d1.schedule(40);
    d1.flush();
    expect(calls).toHaveLength(2);
    expect(calls[1]).toEqual({ cmd: "display.brightness.set", res: "disp-1", val: 40 });

    // User drags further while 40 is still in flight, then destroys; another handoff overwrites it.
    d1.schedule(60);
    d1.destroy();
    coordinator.handoff("display.brightness.set", "disp-1", 75);
    coordinator.handoff("display.brightness.set", "disp-1", 90);
    coordinator.handoff("display.brightness.set", "disp-2", 25);

    await flushMicrotasks();
    // disp-2 ran immediately; disp-1 is waiting for 40 to finish.
    expect(calls).toHaveLength(3);
    expect(calls[2]).toEqual({ cmd: "display.brightness.set", res: "disp-2", val: 25 });

    // Finish disp-1's 40 -> only latest value 90 is sent (60 and 75 dropped).
    gates[1].resolve(40);
    await flushMicrotasks();
    expect(calls).toHaveLength(4);
    expect(calls[3]).toEqual({ cmd: "display.brightness.set", res: "disp-1", val: 90 });

    gates[2].resolve(25);
    gates[3].resolve(90);
    await flushMicrotasks();
    expect(coordinator.pendingChannelCount).toBe(0);
  });

  it("ignores stale replies (and stale errors) when newer input exists", async () => {
    const p1 = deferred<number>();
    const p2 = deferred<number>();
    const p3 = deferred<number>();
    const send = vi
      .fn<(_c: string, _r: string | null, _v: number) => Promise<number>>()
      .mockReturnValueOnce(p1.promise)
      .mockReturnValueOnce(p2.promise)
      .mockReturnValueOnce(p3.promise);
    const onError = vi.fn();

    const coordinator = createWriteCoordinator({ send });
    const writer = coordinator.createWriter({
      command: "audio.volume.set",
      resourceId: null,
      initialValue: 40,
      onError,
    });

    // Write 1 (60) starts executing.
    writer.schedule(60);
    writer.flush();
    expect(send).toHaveBeenCalledTimes(1);

    // Newer input (85) arrives before p1 resolves.
    writer.schedule(85);
    expect(writer.snapshot.displayValue).toBe(85);

    // Stale p1 resolves with 59 -> updates confirmed, but does not clobber displayValue 85.
    p1.resolve(59);
    await flushMicrotasks();
    expect(writer.snapshot.confirmed).toBe(59);
    expect(writer.snapshot.displayValue).toBe(85);
    expect(writer.snapshot.pending).toBe(true);

    // Write 2 (85) starts after coalesce timer.
    vi.advanceTimersByTime(COALESCE_MS);
    expect(send).toHaveBeenCalledTimes(2);
    expect(send).toHaveBeenLastCalledWith("audio.volume.set", null, 85);

    // Newer input (92) arrives before p2 rejects.
    writer.schedule(92);
    p2.reject(new Error("stale failure"));
    await flushMicrotasks();

    // Stale rejection does not restore confirmed or trigger onError.
    expect(onError).not.toHaveBeenCalled();
    expect(writer.snapshot.displayValue).toBe(92);
    expect(writer.snapshot.hasError).toBe(false);

    // Write 3 (92) flushes and resolves with host-confirmed 91.
    writer.flush();
    expect(send).toHaveBeenCalledTimes(3);
    p3.resolve(91);
    await flushMicrotasks();

    expect(writer.snapshot.confirmed).toBe(91);
    expect(writer.snapshot.displayValue).toBe(91);
    expect(writer.snapshot.unconfirmed).toBe(false);

    writer.destroy();
  });

  it("restores the last confirmed value on write failure and clears error on next input", async () => {
    const boom = new Error("DDC timeout");
    const send = vi
      .fn<(_c: string, _r: string | null, _v: number) => Promise<number>>()
      .mockRejectedValueOnce(boom)
      .mockResolvedValueOnce(68);
    const onError = vi.fn();

    const coordinator = createWriteCoordinator({ send });
    const writer = coordinator.createWriter({
      command: "display.brightness.set",
      resourceId: "disp-main",
      initialValue: 42,
      onError,
    });

    writer.schedule(80);
    writer.flush();
    await flushMicrotasks();

    expect(writer.snapshot.confirmed).toBe(42);
    expect(writer.snapshot.displayValue).toBe(42);
    expect(writer.snapshot.unconfirmed).toBe(false);
    expect(writer.snapshot.hasError).toBe(true);
    expect(writer.snapshot.error).toBe(boom);
    expect(onError).toHaveBeenCalledTimes(1);
    expect(onError).toHaveBeenCalledWith(boom, 42);

    // Next input clears error state and writes successfully.
    writer.schedule(68);
    expect(writer.snapshot.hasError).toBe(false);
    writer.flush();
    await flushMicrotasks();

    expect(writer.snapshot.confirmed).toBe(68);
    expect(writer.snapshot.displayValue).toBe(68);
    expect(writer.snapshot.hasError).toBe(false);

    writer.destroy();
  });

  it("suppresses component error callbacks after destroy and guards write-behind errors by window liveness", async () => {
    const inFlight = deferred<number>();
    const wbErr1 = new Error("write-behind fail alive");
    const wbErr2 = new Error("write-behind fail dead");
    const wbErr3 = new Error("write-behind fail unloading");

    const send = vi
      .fn<(_c: string, _r: string | null, _v: number) => Promise<number>>()
      .mockReturnValueOnce(inFlight.promise)
      .mockRejectedValueOnce(wbErr1)
      .mockRejectedValueOnce(wbErr2)
      .mockRejectedValueOnce(wbErr3);

    let alive = true;
    const onWriteBehindError = vi.fn((_err: unknown, _target: WriteTarget) => {});
    const onComponentError = vi.fn();

    const coordinator = createWriteCoordinator({
      send,
      isWindowAlive: () => alive,
      onWriteBehindError,
    });

    const fakeWin = createFakeWindow();
    const fakeDoc = createFakeDocument("visible");
    const detach = coordinator.attachLifecycle(fakeWin, fakeDoc);

    // 1. Live write fails after component was destroyed -> component onError never runs.
    const wLive = coordinator.createWriter({
      command: "audio.volume.set",
      resourceId: null,
      initialValue: 30,
      onError: onComponentError,
    });
    wLive.schedule(55);
    wLive.flush();
    wLive.destroy();
    inFlight.reject(new Error("after unmount"));
    await flushMicrotasks();
    expect(onComponentError).not.toHaveBeenCalled();

    // 2. Write-behind error while window is alive -> notifies write-behind error handler.
    const wAlive = coordinator.createWriter({
      command: "audio.app.volume.set",
      resourceId: "Discord.exe",
      initialValue: 50,
      onError: onComponentError,
    });
    wAlive.schedule(80);
    wAlive.destroy();
    await flushMicrotasks();
    expect(onComponentError).not.toHaveBeenCalled();
    expect(onWriteBehindError).toHaveBeenCalledTimes(1);
    expect(onWriteBehindError).toHaveBeenCalledWith(wbErr1, {
      command: "audio.app.volume.set",
      resourceId: "Discord.exe",
    });

    // 3. Write-behind error when isWindowAlive() is false -> suppressed.
    alive = false;
    const wDead = coordinator.createWriter({
      command: "audio.app.volume.set",
      resourceId: "chrome.exe",
      initialValue: 50,
    });
    wDead.schedule(65);
    wDead.destroy();
    await flushMicrotasks();
    expect(onWriteBehindError).toHaveBeenCalledTimes(1);

    // 4. Write-behind error after pagehide -> suppressed even if isWindowAlive() returns true.
    alive = true;
    fakeWin.emit("pagehide");
    const wUnloading = coordinator.createWriter({
      command: "audio.volume.set",
      resourceId: null,
      initialValue: 50,
    });
    wUnloading.schedule(70);
    wUnloading.destroy();
    await flushMicrotasks();
    expect(onWriteBehindError).toHaveBeenCalledTimes(1);

    detach();
  });

  it("flushes every pending writer once on visibilitychange->hidden, blur, and pagehide", async () => {
    const send = vi.fn(async (_cmd: string, _res: string | null, val: number) => val);
    const coordinator = createWriteCoordinator({ send });

    const fakeWin = createFakeWindow();
    const fakeDoc = createFakeDocument("visible");
    const detach = coordinator.attachLifecycle(fakeWin, fakeDoc);

    const w1 = coordinator.createWriter({
      command: "audio.volume.set",
      resourceId: null,
      initialValue: 20,
    });
    const w2 = coordinator.createWriter({
      command: "display.brightness.set",
      resourceId: "disp-main",
      initialValue: 50,
    });
    const w3 = coordinator.createWriter({
      command: "audio.app.volume.set",
      resourceId: "Discord.exe",
      initialValue: 40,
    });

    w1.schedule(55);
    // w2 stays idle (not pending)
    w3.schedule(90);

    // visibilitychange to "visible" must NOT flush.
    fakeDoc.visibilityState = "visible";
    fakeDoc.emit("visibilitychange");
    expect(send).not.toHaveBeenCalled();

    // visibilitychange to "hidden" flushes every pending writer once.
    fakeDoc.visibilityState = "hidden";
    fakeDoc.emit("visibilitychange");
    expect(send).toHaveBeenCalledTimes(2);
    expect(send).toHaveBeenNthCalledWith(1, "audio.volume.set", null, 55);
    expect(send).toHaveBeenNthCalledWith(2, "audio.app.volume.set", "Discord.exe", 90);

    // Subsequent blur, pagehide, and component destroy must not re-send already flushed values.
    fakeWin.emit("blur");
    fakeWin.emit("pagehide");
    w1.destroy();
    w2.destroy();
    w3.destroy();
    await flushMicrotasks();
    vi.advanceTimersByTime(1000);
    expect(send).toHaveBeenCalledTimes(2);

    // Re-show window and verify window blur and pagehide flush pending writers directly.
    fakeWin.emit("pageshow");
    const w4 = coordinator.createWriter({
      command: "audio.volume.set",
      resourceId: null,
      initialValue: 10,
    });
    w4.schedule(44);
    fakeWin.emit("blur");
    expect(send).toHaveBeenCalledTimes(3);
    expect(send).toHaveBeenLastCalledWith("audio.volume.set", null, 44);
    await flushMicrotasks();

    w4.schedule(66);
    fakeWin.emit("pagehide");
    expect(send).toHaveBeenCalledTimes(4);
    expect(send).toHaveBeenLastCalledWith("audio.volume.set", null, 66);
    await flushMicrotasks();

    detach();
    w4.schedule(77);
    fakeWin.emit("blur");
    expect(send).toHaveBeenCalledTimes(4);

    w4.destroy();
    await flushMicrotasks();
    expect(send).toHaveBeenCalledTimes(5);
    expect(send).toHaveBeenLastCalledWith("audio.volume.set", null, 77);
  });

  it("syncs external values when idle and preserves distinct write target keys", async () => {
    const send = vi.fn(async (_cmd: string, _res: string | null, val: number) => val);
    const coordinator = createWriteCoordinator({ send });

    const writer = coordinator.createWriter({
      command: "audio.volume.set",
      resourceId: null,
      initialValue: 20,
    });

    writer.syncExternal(62);
    expect(writer.snapshot.confirmed).toBe(62);
    expect(writer.snapshot.displayValue).toBe(62);

    // Ignored during drag, then adopted if drag finishes without any write.
    writer.beginDrag();
    writer.syncExternal(70);
    expect(writer.snapshot.displayValue).toBe(62);
    writer.endDrag();
    expect(writer.snapshot.confirmed).toBe(70);
    expect(writer.snapshot.displayValue).toBe(70);
    expect(send).not.toHaveBeenCalled();

    // Target key separates null resourceId from empty string and other commands.
    expect(writeTargetKey("audio.volume.set", null)).not.toBe(
      writeTargetKey("audio.volume.set", "")
    );
    expect(writeTargetKey("audio.volume.set", "a")).not.toBe(
      writeTargetKey("audio.app.volume.set", "a")
    );

    writer.destroy();
  });
});
