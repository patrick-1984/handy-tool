/**
 * Pictures and video of a window: the backend reports codes, never sentences.
 * This is the one place that turns a code into the key of its text, for the
 * settings, the chooser, History and the recording overlay.
 */

/** VisualStatus.message, PinResult.reason, VideoCaptureStatus.reason, the errors
 *  of the commands, and why a description failed. */
export const VISUAL_CODES = [
  "off",
  "no_take",
  "paused",
  "crash_safe_off",
  "crash_safe_next_take",
  "unsupported",
  "minimized",
  "window_gone",
  "cannot_capture",
  "no_picture",
  "limit",
  "auto_limit_minute",
  "auto_limit_take",
  "video_stopped",
  "disk_low",
  "preview_expired",
  "bad_area",
  "save_failed",
  "delete_failed",
  "not_found",
  "provider_unsuitable",
  // Describing a picture: the event visual-description and its command.
  "no_provider",
  "picture_gone",
  "unreachable",
  "timeout",
  "refused",
  "no_answer",
  "not_saved",
];

/** VisualVideo.stopped_reason. */
export const VIDEO_STOP_CODES = [
  "ffmpeg_ended",
  "ffmpeg_behind",
  "ffmpeg_unfinished",
  "picture_size",
  "disk_low",
  "interrupted",
];

/** FfmpegStatus.error, and why a download of FFmpeg failed. */
export const FFMPEG_CODES = [
  "not_started",
  "no_answer",
  "unsuitable",
  "test_failed",
  "network",
  "wrong_file",
  "not_saved",
  "already_downloading",
];

/** The text of a code; null when there is nothing to show. A code this version
 *  does not know gets a general text. */
export const visualTextKey = (
  code: string | null | undefined,
): string | null => {
  // A second press right after the first: not worth a word.
  if (!code || code === "too_soon") return null;
  return `overlay.visual.message.${VISUAL_CODES.includes(code) ? code : "unknown"}`;
};

/** The same for the error of a command, which always deserves a word. */
export const visualErrorKey = (error: string): string =>
  visualTextKey(error) ?? "overlay.visual.message.unknown";

export const ffmpegProblemKey = (code: string): string =>
  FFMPEG_CODES.includes(code)
    ? `settings.videoCapture.ffmpeg.problems.${code}`
    : visualErrorKey(code);

/** Why a video that is not complete stopped. Without a reason, Handy itself was
 *  interrupted. */
export const videoStopTextKey = (reason: string | null | undefined): string =>
  `settings.history.visual.stopped.${
    reason && VIDEO_STOP_CODES.includes(reason) ? reason : "interrupted"
  }`;
