import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { toast } from "sonner";
import { AlertTriangle, CheckCircle, Download, Loader2, X } from "lucide-react";
import { Button } from "../../ui/Button";
import { SettingContainer } from "../../ui/SettingContainer";
import { useSettings } from "../../../hooks/useSettings";
import { commands, type FfmpegStatus } from "@/bindings";
import { ffmpegProblemKey, visualErrorKey } from "@/lib/visualCodes";
import { ffmpegLine } from "./ffmpegLine";

/** The release the fixed archive comes from (DOWNLOAD_URL in visual/ffmpeg.rs). */
const SOURCE_URL =
  "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/tag/autobuild-2026-11-30-12-45";
const LICENSE_URL = "https://ffmpeg.org/legal.html";

interface Props {
  status: FfmpegStatus | null;
  onStatus: (status: FfmpegStatus) => void;
}

/** Record a video file › FFmpeg: found where and which version, or missing with
 *  the two ways to get it. Mounted only while the video is switched on. */
export const FfmpegRow: React.FC<Props> = ({ status, onStatus }) => {
  const { t } = useTranslation();
  const { getSetting, refreshSettings } = useSettings();
  const [searching, setSearching] = useState(true);
  const looked = useRef(false);

  // The backend says "missing" until it has looked once, so look first and
  // tell then. It also looks by itself when the switch goes on.
  useEffect(() => {
    if (!status) return;
    if (status.state === "ready" || status.state === "downloading") {
      setSearching(false);
      return;
    }
    if (looked.current) return;
    looked.current = true;
    void commands
      .checkFfmpeg()
      .then((result) => {
        if (result.status === "ok") onStatus(result.data);
        else console.error("FFmpeg check failed:", result.error);
      })
      .finally(() => setSearching(false));
  }, [status, onStatus]);

  const line = ffmpegLine(
    status,
    searching,
    Boolean(getSetting("video_capture_ffmpeg_path")),
  );

  const download = async () => {
    if (status) onStatus({ ...status, state: "downloading", error: null });
    const result = await commands.downloadFfmpeg();
    if (result.status === "ok") {
      onStatus(result.data);
      return;
    }
    if (result.error !== "cancelled")
      toast.error(
        t("settings.videoCapture.ffmpeg.downloadFailed", {
          error: t(ffmpegProblemKey(result.error)),
        }),
      );
    const now = await commands.getVideoCaptureStatus();
    if (now.status === "ok") onStatus(now.data.ffmpeg);
  };

  /** Takes this file, or searches again with "". Null if that failed. */
  const apply = async (path: string) => {
    setSearching(true);
    const result = await commands.setVideoCaptureFfmpegPath(path);
    // The path is stored even if the test fails.
    await refreshSettings();
    setSearching(false);
    if (result.status === "error") {
      toast.error(t(visualErrorKey(result.error)));
      return null;
    }
    onStatus(result.data);
    return result.data;
  };

  const choose = async () => {
    const path = await open({
      multiple: false,
      directory: false,
      filters: [
        {
          name: t("settings.videoCapture.ffmpeg.fileType"),
          extensions: ["exe"],
        },
      ],
    });
    if (typeof path !== "string") return;
    const now = await apply(path);
    // Another FFmpeg may work while the chosen file does not: say so.
    if (now && (now.source !== "chosen" || now.state !== "ready"))
      toast.warning(t("settings.videoCapture.ffmpeg.notUsed"));
  };

  const Icon = line.ok
    ? CheckCircle
    : line.text === "searching" || line.text === "downloading"
      ? Loader2
      : AlertTriangle;

  return (
    <SettingContainer
      title={t("settings.videoCapture.ffmpeg.title")}
      description={t("settings.videoCapture.ffmpeg.description")}
      descriptionMode="tooltip"
      grouped={true}
      layout="stacked"
    >
      <div className="flex items-start gap-2 text-[13px] leading-[18px]">
        <Icon
          className={`w-4 h-4 mt-px shrink-0 ${
            Icon === Loader2
              ? "animate-spin text-text-secondary"
              : line.ok
                ? "text-ok-text"
                : "text-warn-text"
          }`}
          aria-hidden
        />
        <div className="min-w-0 flex-1">
          <p role="status">
            {t(`settings.videoCapture.ffmpeg.line.${line.text}`, {
              version: line.version ?? "",
            })}
          </p>
          {line.path && (
            <p
              dir="ltr"
              className="mt-0.5 font-mono text-xs text-text-secondary break-all select-text cursor-text"
            >
              {line.path}
            </p>
          )}
          {line.problem && (
            <p className="mt-0.5 text-text-secondary break-words">
              {t("settings.videoCapture.ffmpeg.problem", {
                error: t(ffmpegProblemKey(line.problem)),
              })}
            </p>
          )}
          {line.percent !== null && (
            <div className="mt-2 flex items-center gap-2">
              <div
                role="progressbar"
                aria-label={t("settings.videoCapture.ffmpeg.line.downloading")}
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={line.percent}
                className="h-1.5 flex-1 rounded bg-control-bottom overflow-hidden"
              >
                <div
                  className="h-full bg-accent transition-[width]"
                  style={{ width: `${line.percent}%` }}
                />
              </div>
              <span className="text-xs tabular-nums text-text-secondary">
                {line.percent}%
              </span>
              <Button
                variant="secondary"
                size="sm"
                onClick={() => void commands.cancelFfmpegDownload()}
              >
                <X className="w-3.5 h-3.5" aria-hidden />
                {t("common.cancel")}
              </Button>
            </div>
          )}
        </div>
      </div>
      {line.download && (
        <p className="mt-2 text-[13px] leading-[18px] text-text-secondary">
          {t("settings.videoCapture.ffmpeg.about", { size: line.megabytes })}{" "}
          <button
            type="button"
            className="text-accent-text underline cursor-pointer"
            onClick={() => void openUrl(SOURCE_URL)}
          >
            {t("settings.videoCapture.ffmpeg.source")}
          </button>{" "}
          <button
            type="button"
            className="text-accent-text underline cursor-pointer"
            onClick={() => void openUrl(LICENSE_URL)}
          >
            {t("settings.videoCapture.ffmpeg.license")}
          </button>
        </p>
      )}
      {(line.download || line.choose) && (
        <div className="mt-2.5 flex flex-wrap gap-2">
          {line.download && (
            <Button variant="primary" onClick={() => void download()}>
              <Download className="w-3.5 h-3.5" aria-hidden />
              {t("settings.videoCapture.ffmpeg.download", {
                size: line.megabytes,
              })}
            </Button>
          )}
          {line.choose && (
            <Button variant="secondary" onClick={() => void choose()}>
              {line.ok
                ? t("settings.videoCapture.ffmpeg.chooseOther")
                : t("settings.videoCapture.ffmpeg.choose")}
            </Button>
          )}
          {line.automatic && (
            <Button variant="ghost" onClick={() => void apply("")}>
              {t("settings.videoCapture.ffmpeg.automatic")}
            </Button>
          )}
        </div>
      )}
    </SettingContainer>
  );
};
