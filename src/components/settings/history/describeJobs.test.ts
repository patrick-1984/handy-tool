import { describe, expect, test } from "bun:test";
import { afterUpdate, jobKey, type DescribeState } from "./describeJobs";

const running = (...keys: string[]): DescribeState => ({
  jobs: Object.fromEntries(keys.map((k) => [k, { error: null }])),
  done: {},
});

describe("pictures being described", () => {
  // VN-010
  test("an answer ends the work for its picture and no other", () => {
    const before = running(jobKey("7", 1), jobKey("7", 2), jobKey("71", 1));
    const after = afterUpdate(before, { note: "7", item: 1, state: "done" });
    expect(Object.keys(after.jobs)).toEqual([jobKey("7", 2), jobKey("71", 1)]);
    // The open entry of this take reads its pictures again.
    expect(after.done).toEqual({ "7": 1 });
  });

  // VN-022
  test("a failure stays with its picture until it is asked for again", () => {
    const after = afterUpdate(running(jobKey("7", 1)), {
      note: "7",
      item: 1,
      state: "failed",
      error: "timeout",
    });
    expect(after.jobs).toEqual({ [jobKey("7", 1)]: { error: "timeout" } });
    expect(after.done).toEqual({});
  });

  test("a failure without a reason still says that it failed", () => {
    const after = afterUpdate(running(), {
      note: "7",
      item: 1,
      state: "failed",
      error: null,
    });
    expect(after.jobs[jobKey("7", 1)]?.error).toBe("unknown");
  });

  // A late "running" of a description that was stopped would turn for ever.
  test("only a click starts the turning sign, not a late message", () => {
    const stopped = running();
    expect(afterUpdate(stopped, { note: "7", item: 1, state: "running" })).toBe(
      stopped,
    );
  });
});
