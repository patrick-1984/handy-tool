import { describe, expect, test } from "bun:test";
import type { VisualStatus } from "@/bindings";
import { captureDetails, captureLine } from "./captureLine";

const t = ((key: string, values?: object) =>
  values ? `${key} ${JSON.stringify(values)}` : key) as never;
const status = (more: Partial<VisualStatus>): VisualStatus => ({
  state: "capturing",
  app: "EXCEL",
  pictures: 0,
  video: "off",
  message: null,
  ...more,
});
const MESSAGE = "overlay.visual.message.";
const NOW = "settings.videoCapture.now.";

describe("what the Window row says", () => {
  // VCAP-001
  test("the program that is captured is named, also when Windows does not tell", () => {
    expect(captureLine(t, status({}))).toBe(`${NOW}capturing {"app":"EXCEL"}`);
    expect(captureLine(t, status({ app: "" }))).toContain(`${NOW}unknownApp`);
    expect(captureLine(t, null)).toStartWith(`${NOW}off`);
    expect(captureLine(t, status({ state: "new" }))).toStartWith(`${NOW}off`);
  });

  // VCAP-016
  test("a window that could not be captured when the take began says why", () => {
    for (const code of ["minimized", "cannot_capture", "crash_safe_off"])
      expect(
        captureDetails(t, status({ state: "off", message: code })),
      ).toEqual([MESSAGE + code]);
  });

  test("nothing is said twice", () => {
    const lost = status({ state: "lost", app: null, message: "window_gone" });
    expect(captureLine(t, lost)).toStartWith(`${NOW}lost`);
    expect(captureDetails(t, lost)).toEqual([]);
    const paused = status({ state: "paused", message: "paused" });
    expect(captureDetails(t, paused)).toEqual([`${NOW}pictures {"count":0}`]);
    for (const code of ["video_stopped", "disk_low"])
      expect(
        captureDetails(t, status({ video: "stopped", message: code })),
      ).toEqual([`${NOW}pictures {"count":0}`, MESSAGE + code]);
  });

  test("pictures stay counted after the window is gone", () => {
    const gone = status({ state: "lost", pictures: 4, video: "stopped" });
    expect(captureDetails(t, gone)).toEqual([
      `${NOW}pictures {"count":4}`,
      `${NOW}videoStopped`,
    ]);
    expect(captureDetails(t, status({ state: "armed" }))).toEqual([]);
  });
});
