import { describe, expect, test } from "bun:test";
import type { CaptureWindow, Result } from "@/bindings";
import { loadMiniatures } from "./miniatures";

const listed = (id: number, minimized = false): CaptureWindow => ({
  id,
  title: `Window ${id}`,
  app: "app",
  width: 800,
  height: 600,
  minimized,
});
const ok = (data: string | null): Result<string | null, string> => ({
  status: "ok",
  data,
});

describe("miniatures of the window list", () => {
  test("a window without one does not hold up the others", async () => {
    const answers: Record<
      number,
      () => Promise<Result<string | null, string>>
    > = {
      1: async () => ok("one"),
      3: async () => ok(null),
      4: async () => ({ status: "error", error: "cannot_capture" }),
      5: () => Promise.reject(new Error("gone")),
      6: async () => ok("six"),
    };
    const asked: number[] = [];
    const shown: [number, string][] = [];
    await loadMiniatures(
      [listed(1), listed(2, true), listed(3), listed(4), listed(5), listed(6)],
      (id) => {
        asked.push(id);
        return answers[id]();
      },
      (id, picture) => shown.push([id, picture]),
      () => false,
    );
    // A minimised window is not asked.
    expect(asked).toEqual([1, 3, 4, 5, 6]);
    expect(shown).toEqual([
      [1, "one"],
      [6, "six"],
    ]);
  });

  test("asks one at a time and stops when the list is left", async () => {
    let running = 0;
    let over = false;
    const asked: number[] = [];
    const shown: number[] = [];
    await loadMiniatures(
      [listed(1), listed(2), listed(3)],
      async (id) => {
        asked.push(id);
        running += 1;
        expect(running).toBe(1);
        await Promise.resolve();
        running -= 1;
        // The list is closed while the second picture is on its way.
        if (id === 2) over = true;
        return ok("picture");
      },
      (id) => shown.push(id),
      () => over,
    );
    expect(asked).toEqual([1, 2]);
    expect(shown).toEqual([1]);
  });
});
