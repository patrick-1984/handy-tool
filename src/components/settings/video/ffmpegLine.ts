import type { FfmpegStatus } from "@/bindings";

/** Size of the archive Handy downloads, until the backend has said it. */
const DOWNLOAD_BYTES = 82_792_900;

export interface FfmpegLine {
  /** Key under settings.videoCapture.ffmpeg.line. */
  text: string;
  ok: boolean;
  version: string | null;
  /** The file the line is about. */
  path: string | null;
  /** Download is offered. */
  download: boolean;
  /** Choose a file is offered. */
  choose: boolean;
  /** The way back from a chosen file to the search is offered. */
  automatic: boolean;
  megabytes: number;
  /** While it downloads: 0 to 100. */
  percent: number | null;
  /** What went wrong last: a code for ffmpegProblemKey. */
  problem: string | null;
}

/** What the FFmpeg line shows: where it is and which version, or what is the
 *  matter and what helps. */
export const ffmpegLine = (
  status: FfmpegStatus | null,
  /** A search or a test is running. */
  searching: boolean,
  /** The user chose a file, even if another one is used because it fails. */
  fileChosen = false,
): FfmpegLine => {
  const size = status?.size_bytes || DOWNLOAD_BYTES;
  const line: FfmpegLine = {
    text: "searching",
    ok: false,
    version: null,
    path: null,
    download: false,
    choose: false,
    automatic: false,
    megabytes: Math.round(size / 1_000_000),
    percent: null,
    problem: null,
  };
  if (!status || searching) return line;
  const { path, error: problem } = status;
  switch (status.state) {
    case "ready":
      return {
        ...line,
        text:
          status.source === "downloaded" || status.source === "chosen"
            ? status.source
            : "found",
        ok: true,
        version: status.version,
        path,
        choose: true,
        automatic: fileChosen,
      };
    case "downloading":
      return {
        ...line,
        text: "downloading",
        percent: Math.min(
          100,
          Math.round((status.downloaded_bytes / size) * 100),
        ),
      };
    case "blocked":
      return {
        ...line,
        text: "blocked",
        path,
        problem,
        // Windows would block the same file again.
        download: status.source !== "downloaded",
        choose: true,
        automatic: fileChosen,
      };
    case "unusable":
      return {
        ...line,
        text: "unusable",
        path,
        problem,
        download: true,
        choose: true,
        automatic: fileChosen,
      };
    default:
      return {
        ...line,
        text: "missing",
        problem,
        download: true,
        choose: true,
        automatic: fileChosen,
      };
  }
};
