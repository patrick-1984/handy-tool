import type { VisualStatus } from "@/bindings";
import { visualTextKey } from "@/lib/visualCodes";

/** What the camera button shows: a window has to be chosen, it is captured, the
 *  take is paused, or the window is gone. */
export type CameraLook = "choose" | "on" | "paused" | "lost";

/** Together with the Pause button, once the microphone is live: a button that
 *  comes later would move the others under the pointer. */
export const cameraShown = (
  videoCapture: boolean,
  state: string,
  micLive: boolean,
): boolean =>
  videoCapture && ((state === "recording" && micLive) || state === "paused");

export const cameraLook = (status: VisualStatus | null): CameraLook => {
  switch (status?.state) {
    case "capturing":
      return "on";
    case "paused":
    case "lost":
      return status.state;
    default:
      return "choose";
  }
};

/**
 * The key of what a new status has to say, or null. The status keeps its last
 * message, so the same one counts again only when nothing else changed: that is
 * how the backend answers a second refused press.
 */
export const messageToShow = (
  before: VisualStatus | null,
  now: VisualStatus,
): string | null => {
  const known = before !== null && before.message === now.message;
  const changed =
    before?.state !== now.state ||
    before.pictures !== now.pictures ||
    before.video !== now.video ||
    before.app !== now.app;
  return known && changed ? null : visualTextKey(now.message);
};

/** Whether a text needs three small lines on the pill instead of two. Chinese,
 *  Japanese and Korean letters are about twice as wide as Latin ones. */
export const needsSmallText = (text: string): boolean =>
  Array.from(text).reduce((n, c) => n + (c >= "\u2e80" ? 2 : 1), 0) > 30;
