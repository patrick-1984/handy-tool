import { describe, expect, test } from "bun:test";
import type { VisualItem, VisualNoteSummary } from "@/bindings";
import {
  copyName,
  fileSize,
  inOrder,
  intoTake,
  placeNotes,
  timeOfDay,
} from "./visualTime";

const picture = (id: number, taken_ms: number) =>
  ({ id, taken_ms }) as VisualItem;
const note = (id: string, recording: string | null) =>
  ({ id, recording }) as VisualNoteSummary;

describe("times of pictures and video", () => {
  // VN-003
  test("a picture 43 seconds into the take says 0:43", () => {
    expect(intoTake(43_000)).toBe("0:43");
    expect(intoTake(43_999)).toBe("0:43");
    expect(intoTake(0)).toBe("0:00");
    expect(intoTake(12_050)).toBe("0:12");
    expect(intoTake(59_999)).toBe("0:59");
    expect(intoTake(60_000)).toBe("1:00");
    expect(intoTake(754_000)).toBe("12:34");
    expect(intoTake(3_723_000)).toBe("1:02:03");
  });

  // VN-003
  test("the time of day is the PC's own, as the language writes it", () => {
    const unix = new Date(2026, 11, 23, 14, 5, 9).getTime() / 1000;
    expect(timeOfDay(unix, "de")).toBe("14:05");
    expect(timeOfDay(unix, "en")).toMatch(/^02:05\sPM$/);
  });

  // VN-014
  test("pictures stand in the order they were taken", () => {
    // The first one of a take can be saved late: it is the preview's.
    const items = [picture(3, 9_000), picture(1, 20_000), picture(2, 4_000)];
    expect(inOrder(items).map((i) => i.id)).toEqual([2, 3, 1]);
    expect(items.map((i) => i.id)).toEqual([3, 1, 2]);
    const together = [picture(5, 100), picture(4, 100)];
    expect(inOrder(together).map((i) => i.id)).toEqual([4, 5]);
  });
});

describe("which take a note belongs to", () => {
  const files = ["handy-10.opus", "handy-20.opus"];

  // VN-014
  test("an entry gets the note of its own recording only", () => {
    const { byRecording, unattached } = placeNotes(
      [note("20", "handy-20.opus"), note("10", "handy-10.opus")],
      files,
    );
    expect(byRecording.get("handy-10.opus")?.id).toBe("10");
    expect(byRecording.get("handy-20.opus")?.id).toBe("20");
    expect(unattached).toEqual([]);
  });

  // VN-006, VN-018
  test("every other note is listed without a recording, none is hidden", () => {
    const { byRecording, unattached } = placeNotes(
      [
        note("40", null),
        note("30", "handy-30.opus"),
        note("10-2", "handy-10.opus"),
        note("10", "handy-10.opus"),
      ],
      files,
    );
    expect([...byRecording.values()].map((n) => n.id)).toEqual(["10-2"]);
    expect(unattached.map((n) => n.id)).toEqual(["40", "30", "10"]);
  });
});

describe("saving a copy", () => {
  const started = new Date(2026, 0, 3, 4, 5, 6).getTime() / 1000;

  // VN-020
  test("the name offered can be a file name and tells copies apart", () => {
    expect(copyName(started, picture(1, 43_000))).toBe(
      "handy-2026-01-03-0405-picture-0-43.png",
    );
    expect(copyName(started, picture(1, 3_723_000))).toBe(
      "handy-2026-01-03-0405-picture-1-02-03.png",
    );
    expect(copyName(started, "video")).toBe("handy-2026-01-03-0405-video.mp4");
  });

  test("sizes are written as the language does it", () => {
    expect(fileSize(0, "en")).toBe("0 kB");
    expect(fileSize(71_000, "en")).toBe("71 kB");
    expect(fileSize(12_345_678, "en")).toBe("12.3 MB");
    expect(fileSize(12_345_678, "de")).toBe("12,3 MB");
    expect(fileSize(2_500_000_000, "en")).toBe("2.5 GB");
  });
});
