import { describe, expect, test } from "bun:test";
import type { VisualStatus } from "@/bindings";
import {
  cameraLook,
  cameraShown,
  messageToShow,
  needsSmallText,
} from "./cameraButton";

const status = (change: Partial<VisualStatus> = {}): VisualStatus => ({
  state: "capturing",
  app: "notepad",
  pictures: 0,
  video: "off",
  message: null,
  ...change,
});

describe("the camera button on the pill", () => {
  // VCAP-001, VCAP-018
  test("is there only while Video capture is on and a take runs", () => {
    expect(cameraShown(true, "recording", true)).toBe(true);
    expect(cameraShown(true, "paused", true)).toBe(true);
    // Paused before the microphone gave its first sound.
    expect(cameraShown(true, "paused", false)).toBe(true);
    expect(cameraShown(false, "recording", true)).toBe(false);
    expect(cameraShown(false, "paused", true)).toBe(false);
    for (const state of [
      "transcribing",
      "processing",
      "notice",
      "no-microphone",
      "microphone-blocked",
      "microphone-error",
    ])
      expect([state, cameraShown(true, state, true)]).toEqual([state, false]);
  });

  // G-459: the same moment as Pause, so no button moves under the pointer.
  test("comes with the Pause button, once the microphone is live", () => {
    expect(cameraShown(true, "recording", false)).toBe(false);
  });

  // VCAP-021, VCAP-006, VCAP-014
  test("shows whether a window is chosen, captured, paused or lost", () => {
    expect(cameraLook(status())).toBe("on");
    expect(cameraLook(status({ state: "paused" }))).toBe("paused");
    expect(cameraLook(status({ state: "lost" }))).toBe("lost");
    expect(cameraLook(status({ state: "off" }))).toBe("choose");
    expect(cameraLook(status({ state: "armed" }))).toBe("choose");
    expect(cameraLook(status({ state: "a later one" }))).toBe("choose");
    expect(cameraLook(null)).toBe("choose");
  });
});

describe("what the pill says about the capture", () => {
  const gone = status({ state: "lost", message: "window_gone" });

  // VCAP-006
  test("a new message is shown", () => {
    expect(messageToShow(status(), gone)).toBe(
      "overlay.visual.message.window_gone",
    );
    expect(messageToShow(null, gone)).toBe(
      "overlay.visual.message.window_gone",
    );
    expect(messageToShow(status(), status())).toBeNull();
  });

  // VCAP-010
  test("a second refused press says it again", () => {
    const refused = status({ message: "minimized" });
    expect(messageToShow(refused, { ...refused })).toBe(
      "overlay.visual.message.minimized",
    );
  });

  // VCAP-013
  test("an old message does not come back with the next picture", () => {
    const before = status({ message: "auto_limit_minute", pictures: 6 });
    expect(messageToShow(before, { ...before, pictures: 7 })).toBeNull();
    expect(messageToShow(before, { ...before, state: "paused" })).toBeNull();
  });

  // VCAP-009
  test("a second press right after the first says nothing", () => {
    expect(messageToShow(status(), status({ message: "too_soon" }))).toBeNull();
  });
});

describe("room on the pill", () => {
  test("a long text gets the smaller letters", () => {
    expect(needsSmallText("Picture saved")).toBe(false);
    expect(needsSmallText("This window cannot be captured")).toBe(false);
    expect(needsSmallText("Automatic pictures wait for a moment")).toBe(true);
    // 11 wide letters are as long as 22 others, 16 as 32.
    expect(needsSmallText("录".repeat(11))).toBe(false);
    expect(needsSmallText("録".repeat(16))).toBe(true);
    // Accents do not make a letter wider (Vietnamese).
    expect(needsSmallText("Đã lưu ảnh này rồi nhé bạn ạ")).toBe(false);
  });
});
