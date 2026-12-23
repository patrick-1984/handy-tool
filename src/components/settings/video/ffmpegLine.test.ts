import { describe, expect, test } from "bun:test";
import en from "../../../i18n/locales/en/translation.json";
import { ffmpegLine } from "./ffmpegLine";
import type { FfmpegStatus } from "@/bindings";

const status = (over: Partial<FfmpegStatus>): FfmpegStatus => ({
  state: "missing",
  path: null,
  version: null,
  encoder: null,
  source: null,
  downloaded_bytes: 0,
  size_bytes: 82_792_900,
  error: null,
  ...over,
});
const texts = en.settings.videoCapture.ffmpeg.line as Record<string, string>;

// Rules VCAP-025, 026 and 027: the line says what is the matter, and offers
// only what helps.
describe("the FFmpeg line", () => {
  test("nothing is offered while Handy looks for it", () => {
    for (const line of [ffmpegLine(null, false), ffmpegLine(status({}), true)])
      expect(line).toMatchObject({
        text: "searching",
        download: false,
        choose: false,
      });
  });

  test("found: says where it comes from, which version and the file", () => {
    for (const source of ["found", "downloaded", "chosen"]) {
      const line = ffmpegLine(
        status({
          state: "ready",
          source,
          version: "9.1",
          path: "C:\\tools\\ffmpeg.exe",
        }),
        false,
      );
      expect(line).toMatchObject({
        text: source,
        ok: true,
        version: "9.1",
        path: "C:\\tools\\ffmpeg.exe",
        download: false,
        // A chosen file comes before Handy's own download.
        choose: true,
      });
    }
  });

  test("a chosen file has a way back, also while another one is used", () => {
    const back = (over: Partial<FfmpegStatus>, fileChosen: boolean) =>
      ffmpegLine(status(over), false, fileChosen).automatic;
    expect(back({ state: "ready", source: "chosen" }, true)).toBe(true);
    // The chosen file does not work or is gone, so the search found this one.
    expect(back({ state: "ready", source: "found" }, true)).toBe(true);
    for (const state of ["missing", "unusable", "blocked"])
      expect([state, back({ state }, true)]).toEqual([state, true]);
    expect(back({ state: "ready", source: "found" }, false)).toBe(false);
    expect(back({ state: "downloading" }, true)).toBe(false);
    expect(ffmpegLine(status({}), true, true).automatic).toBe(false);
  });

  test("missing: one download with its size, or a file of one's own", () => {
    expect(ffmpegLine(status({}), false)).toMatchObject({
      text: "missing",
      ok: false,
      download: true,
      choose: true,
      megabytes: 83,
    });
  });

  test("the size is known before the backend has said it", () => {
    expect(ffmpegLine(status({ size_bytes: 0 }), false).megabytes).toBe(83);
  });

  test("not usable: the file is named and Handy's own is offered", () => {
    expect(
      ffmpegLine(
        status({
          state: "unusable",
          source: "found",
          path: "C:\\old\\ffmpeg.exe",
        }),
        false,
      ),
    ).toMatchObject({
      text: "unusable",
      path: "C:\\old\\ffmpeg.exe",
      download: true,
      choose: true,
    });
  });

  test("blocked by Windows: the blocked download is not offered again", () => {
    const blocked = (source: string) =>
      ffmpegLine(status({ state: "blocked", source }), false);
    expect(blocked("downloaded")).toMatchObject({
      text: "blocked",
      download: false,
      choose: true,
    });
    expect(blocked("found").download).toBe(true);
  });

  test("while it downloads: how far it is, and nothing but Cancel", () => {
    const line = ffmpegLine(
      status({ state: "downloading", downloaded_bytes: 41_396_450 }),
      false,
    );
    expect(line).toMatchObject({
      text: "downloading",
      percent: 50,
      download: false,
      choose: false,
    });
    expect(
      ffmpegLine(
        status({ state: "downloading", downloaded_bytes: 99_000_000 }),
        false,
      ).percent,
    ).toBe(100);
  });

  test("a refused download says why and can be tried again", () => {
    expect(ffmpegLine(status({ error: "wrong_file" }), false)).toMatchObject({
      text: "missing",
      problem: "wrong_file",
      download: true,
    });
  });

  test("an old problem is not shown once FFmpeg works", () => {
    expect(
      ffmpegLine(status({ state: "ready", error: "x" }), false).problem,
    ).toBeNull();
  });

  test("every line has its text", () => {
    for (const state of ["missing", "unusable", "blocked", "downloading"])
      expect(texts[ffmpegLine(status({ state }), false).text]).toBeTruthy();
    for (const source of ["found", "downloaded", "chosen", null])
      expect(
        texts[ffmpegLine(status({ state: "ready", source }), false).text],
      ).toBeTruthy();
    expect(texts[ffmpegLine(null, false).text]).toBeTruthy();
  });
});
