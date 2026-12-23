import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
  FFMPEG_CODES,
  VIDEO_STOP_CODES,
  VISUAL_CODES,
  ffmpegProblemKey,
  videoStopTextKey,
  visualTextKey,
} from "./visualCodes";

const LOCALES = join(import.meta.dir, "..", "i18n", "locales");
const textOf = (locale: unknown, key: string): unknown =>
  key
    .split(".")
    .reduce<unknown>(
      (at, part) => (at as Record<string, unknown>)?.[part],
      locale,
    );

describe("what the backend reports about pictures and video", () => {
  test("every code has a text in every language", () => {
    const languages = readdirSync(LOCALES);
    expect(languages.length).toBe(17);
    const keys = [
      ...[...VISUAL_CODES, "a code of a later version"].map(visualTextKey),
      ...[...VIDEO_STOP_CODES, null].map(videoStopTextKey),
      ...[...FFMPEG_CODES, "a sentence"].map(ffmpegProblemKey),
    ];
    for (const language of languages) {
      const texts = JSON.parse(
        readFileSync(join(LOCALES, language, "translation.json"), "utf8"),
      );
      for (const key of keys)
        expect([language, key, typeof textOf(texts, key!)]).toEqual([
          language,
          key,
          "string",
        ]);
    }
  });

  test("a second press right after the first shows nothing", () => {
    expect(visualTextKey("too_soon")).toBeNull();
    expect(visualTextKey(null)).toBeNull();
    expect(visualTextKey(undefined)).toBeNull();
  });

  test("an unknown code gets a general text", () => {
    expect(visualTextKey("window_gone")).toBe(
      "overlay.visual.message.window_gone",
    );
    expect(visualTextKey("toString")).toBe("overlay.visual.message.unknown");
  });

  // "no_answer" and "not_saved" are also codes of a description.
  test("a problem with FFmpeg has its own text", () => {
    expect(ffmpegProblemKey("no_answer")).toBe(
      "settings.videoCapture.ffmpeg.problems.no_answer",
    );
    expect(ffmpegProblemKey("off")).toBe("overlay.visual.message.off");
    expect(ffmpegProblemKey("a sentence")).toBe(
      "overlay.visual.message.unknown",
    );
  });

  test("a video without a known reason was interrupted", () => {
    expect(videoStopTextKey("disk_low")).toBe(
      "settings.history.visual.stopped.disk_low",
    );
    for (const reason of [null, undefined, "", "new"])
      expect(videoStopTextKey(reason)).toBe(
        "settings.history.visual.stopped.interrupted",
      );
  });
});
