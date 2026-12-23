import type { TFunction } from "i18next";
import type { VisualStatus } from "@/bindings";
import { visualTextKey } from "@/lib/visualCodes";

const STATES = ["armed", "capturing", "paused", "lost"];

/** What Video capture is doing now, in one sentence. */
export const captureLine = (
  t: TFunction,
  visual: VisualStatus | null,
): string =>
  t(
    `settings.videoCapture.now.${visual && STATES.includes(visual.state) ? visual.state : "off"}`,
    { app: visual?.app || t("settings.videoCapture.now.unknownApp") },
  );

/** What belongs to it: how much there is, and the last message. A message also
 *  comes while nothing is captured, as when the chosen window was minimized at
 *  the start of the take. */
export const captureDetails = (
  t: TFunction,
  visual: VisualStatus,
): string[] => {
  const { state, pictures, video, message } = visual;
  const details: string[] = [];
  if (state === "capturing" || state === "paused" || pictures > 0)
    details.push(t("settings.videoCapture.now.pictures", { count: pictures }));
  if (video === "recording")
    details.push(t("settings.videoCapture.now.videoRecording"));
  // These two messages say it with the reason.
  if (
    video === "stopped" &&
    message !== "video_stopped" &&
    message !== "disk_low"
  )
    details.push(t("settings.videoCapture.now.videoStopped"));
  // The sentence of `captureLine` says these already.
  const said =
    (state === "lost" && message === "window_gone") ||
    (state === "paused" && message === "paused");
  const text = visualTextKey(message);
  if (text && !said) details.push(t(text));
  return details;
};
