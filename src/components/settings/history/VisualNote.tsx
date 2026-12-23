import React, { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { convertFileSrc } from "@tauri-apps/api/core";
import { readFile } from "@tauri-apps/plugin-fs";
import {
  ChevronRight,
  Download,
  Images,
  Loader2,
  Play,
  Trash2,
} from "lucide-react";
import { Button } from "../../ui/Button";
import {
  commands,
  type VisualItem,
  type VisualNote as Note,
  type VisualNoteSummary,
  type VisualVideo,
} from "@/bindings";
import { videoStopTextKey, visualErrorKey } from "@/lib/visualCodes";
import { useDescribeJobs } from "./describeJobs";
import { PictureDescription } from "./PictureDescription";
import { PictureViewer } from "./PictureViewer";
import { deleteVisual, saveCopy } from "./visualActions";
import { fileSize, inOrder, intoTake, timeOfDay } from "./visualTime";

const ICON_BUTTON =
  "inline-flex items-center justify-center h-7 w-7 shrink-0 rounded-md text-text-secondary hover:bg-hover hover:text-text transition-colors cursor-pointer";

/** The pictures and the video of one take: one line, and all of it once that is
 *  opened. Nothing of it is read before. */
export const VisualNote: React.FC<{
  summary: VisualNoteSummary;
  /** Key of the question before all of it is deleted. */
  deleteQuestion: string;
}> = ({ summary, deleteQuestion }) => {
  const { t, i18n } = useTranslation();
  const [open, setOpen] = useState(false);
  return (
    <div>
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        aria-expanded={open}
        className="inline-flex max-w-full items-center gap-1.5 h-7 px-1.5 -mx-1.5 rounded-md text-[13px] text-accent-text hover:bg-hover cursor-pointer"
      >
        <ChevronRight
          className={`w-3.5 h-3.5 shrink-0 ${open ? "rotate-90" : "rtl:-scale-x-100"}`}
          aria-hidden
        />
        <Images className="w-3.5 h-3.5 shrink-0" aria-hidden />
        <span className="truncate tabular-nums">
          {[
            summary.pictures > 0 &&
              t("settings.history.visual.pictures", {
                count: summary.pictures,
              }),
            summary.has_video && t("settings.history.visual.video"),
            fileSize(summary.bytes, i18n.language),
          ]
            .filter(Boolean)
            .join(" · ")}
        </span>
      </button>
      {open && <Opened summary={summary} deleteQuestion={deleteQuestion} />}
    </div>
  );
};

const Opened: React.FC<{
  summary: VisualNoteSummary;
  deleteQuestion: string;
}> = ({ summary, deleteQuestion }) => {
  const { t } = useTranslation();
  const [note, setNote] = useState<Note | null>(null);
  const [error, setError] = useState<string | null>(null);
  /** The picture that is shown large. */
  const [large, setLarge] = useState<number | null>(null);
  const described = useDescribeJobs((s) => s.done[summary.id] ?? 0);

  // Read again when something of it changed: the list of notes comes anew then
  // (so `summary` is another one), and a finished description is counted.
  useEffect(() => {
    let gone = false;
    void commands.getVisualNote(summary.id).then((result) => {
      if (gone) return;
      if (result.status === "ok") setNote(result.data);
      setError(result.status === "error" ? result.error : null);
    });
    return () => {
      gone = true;
    };
  }, [summary, described]);

  const closeLarge = useCallback(() => setLarge(null), []);

  if (error)
    return (
      <p className="mt-2 text-[13px] text-err-text">
        {t("settings.history.visual.loadFailed", {
          error: t(visualErrorKey(error)),
        })}
      </p>
    );
  if (!note)
    return (
      <Loader2
        className="mt-2 w-4 h-4 animate-spin text-text-secondary"
        aria-label={t("common.loading")}
      />
    );

  const items = inOrder(note.items);
  const at = items.findIndex((item) => item.id === large);
  return (
    <div className="mt-2 space-y-3">
      {note.video && <TakeVideo note={note} video={note.video} />}
      {items.length > 0 && (
        <ul className="grid grid-cols-[repeat(auto-fill,minmax(200px,1fr))] items-start gap-3">
          {items.map((item) => (
            <Picture
              key={item.id}
              note={note}
              item={item}
              onOpen={() => setLarge(item.id)}
            />
          ))}
        </ul>
      )}
      <Button
        variant="danger-ghost"
        size="sm"
        onClick={() =>
          void deleteVisual(t, t(deleteQuestion), () =>
            commands.deleteVisualNote(note.id),
          )
        }
      >
        <Trash2 className="w-3.5 h-3.5" aria-hidden />
        {t("settings.history.visual.deleteAll")}
      </Button>
      {at >= 0 && (
        <PictureViewer
          note={note}
          items={items}
          index={at}
          onIndex={(index) => setLarge(items[index].id)}
          onClose={closeLarge}
        />
      )}
    </div>
  );
};

/** Whether an element is in or near the visible part of the page. */
const useNearby = <T extends Element>() => {
  const ref = useRef<T>(null);
  const [nearby, setNearby] = useState(false);
  useEffect(() => {
    if (!ref.current) return;
    const observer = new IntersectionObserver(
      (seen) => setNearby(seen[seen.length - 1].isIntersecting),
      { rootMargin: "300px" },
    );
    observer.observe(ref.current);
    return () => observer.disconnect();
  }, []);
  return [ref, nearby] as const;
};

const Picture: React.FC<{
  note: Note;
  item: VisualItem;
  onOpen: () => void;
}> = ({ note, item, onOpen }) => {
  const { t, i18n } = useTranslation();
  const [ref, nearby] = useNearby<HTMLLIElement>();
  const offset = intoTake(item.taken_ms);
  const alt = t("settings.history.visual.pictureAlt", { offset });
  return (
    <li ref={ref} className="rounded-lg border border-border overflow-hidden">
      <button
        type="button"
        onClick={onOpen}
        title={t("settings.history.visual.openLarge")}
        aria-label={`${t("settings.history.visual.openLarge")}: ${alt}`}
        className="block w-full aspect-video bg-surface2 cursor-pointer"
      >
        {/* A take can have 300 full-size pictures: only those in sight are in
            memory, and the frame keeps its size without them. */}
        {nearby && (
          <img
            src={convertFileSrc(item.path)}
            alt={alt}
            decoding="async"
            className="w-full h-full object-contain"
          />
        )}
      </button>
      <div className="px-2.5 py-1.5 space-y-1.5 border-t border-border">
        <div className="flex items-center gap-0.5">
          <span className="min-w-0 flex-1 text-xs text-text-secondary tabular-nums">
            {t("settings.history.visual.takenAt", {
              offset,
              time: timeOfDay(item.taken_unix, i18n.language),
            })}
          </span>
          <button
            type="button"
            className={ICON_BUTTON}
            onClick={() => void saveCopy(t, note, item)}
            title={t("settings.history.visual.saveCopy")}
            aria-label={t("settings.history.visual.saveCopy")}
          >
            <Download className="w-4 h-4" aria-hidden />
          </button>
          <button
            type="button"
            className={ICON_BUTTON}
            onClick={() =>
              void deleteVisual(
                t,
                t("settings.history.visual.deletePictureConfirm"),
                () => commands.deleteVisualItem(note.id, item.id),
              )
            }
            title={t("settings.history.visual.deletePicture")}
            aria-label={t("settings.history.visual.deletePicture")}
          >
            <Trash2 className="w-4 h-4" aria-hidden />
          </button>
        </div>
        <PictureDescription note={note.id} item={item} />
      </div>
    </li>
  );
};

/** A video up to this size is read into memory: only then the slider reaches
 *  every point (WebView2 can hardly jump in a file it streams, see the
 *  recordings in HistorySettings). A larger one is streamed. */
const MOST_IN_MEMORY = 300_000_000;

const videoUrl = async (video: VisualVideo, bytes: number): Promise<string> => {
  if (bytes <= MOST_IN_MEMORY) {
    try {
      const data = await readFile(video.path);
      return URL.createObjectURL(new Blob([data], { type: "video/mp4" }));
    } catch {
      // The reason would name the file's path.
      console.warn("The video could not be read, so it is streamed.");
    }
  }
  return convertFileSrc(video.path);
};

const letGo = (url: string) => {
  if (url.startsWith("blob:")) URL.revokeObjectURL(url);
};

/** Only the video played last is kept in memory. */
let unloadPlayed: (() => void) | null = null;

const TakeVideo: React.FC<{ note: Note; video: VisualVideo }> = ({
  note,
  video,
}) => {
  const { t } = useTranslation();
  const [state, setState] = useState<"idle" | "loading" | "failed">("idle");
  const [src, setSrc] = useState<string | null>(null);
  const shown = useRef(true);
  useEffect(() => {
    shown.current = true;
    return () => {
      shown.current = false;
    };
  }, []);
  useEffect(() => {
    if (!src) return;
    const unload = () => setSrc(null);
    unloadPlayed?.();
    unloadPlayed = unload;
    return () => {
      if (unloadPlayed === unload) unloadPlayed = null;
      letGo(src);
    };
  }, [src]);

  const play = async () => {
    setState("loading");
    const url = await videoUrl(video, note.bytes);
    // Closed while it was read.
    if (!shown.current) return letGo(url);
    setSrc(url);
    setState("idle");
  };

  // Found after a crash without a word about it: nothing is known then.
  const known = video.fps > 0;
  const facts = [
    video.duration_ms > 0 && intoTake(video.duration_ms),
    known &&
      t("settings.history.visual.videoStarts", {
        offset: intoTake(video.start_ms),
      }),
    t("settings.history.visual.noSound"),
  ].filter(Boolean);

  return (
    <div className="max-w-[640px] rounded-lg border border-border overflow-hidden">
      <div
        className="flex items-center justify-center w-full max-h-[60vh] bg-surface2"
        style={{
          aspectRatio: known ? `${video.width} / ${video.height}` : "16 / 9",
        }}
      >
        {src ? (
          <video
            src={src}
            controls
            controlsList="nodownload"
            disablePictureInPicture
            autoPlay
            className="w-full h-full"
            onError={() => {
              setSrc(null);
              setState("failed");
            }}
          />
        ) : (
          <Button
            variant="secondary"
            onClick={() => void play()}
            disabled={state === "loading"}
          >
            {state === "loading" ? (
              <Loader2 className="w-4 h-4 animate-spin" aria-hidden />
            ) : (
              <Play className="w-4 h-4" aria-hidden />
            )}
            {t("settings.history.visual.video")}
          </Button>
        )}
      </div>
      <div className="flex items-center gap-0.5 px-2.5 py-1.5 border-t border-border">
        <div className="min-w-0 flex-1 text-xs text-text-secondary">
          <p className="tabular-nums">{facts.join(" · ")}</p>
          {!video.complete && (
            <p className="text-warn-text">
              {[
                t("settings.history.visual.stoppedEarly"),
                t(videoStopTextKey(video.stopped_reason)),
              ].join(" · ")}
            </p>
          )}
          {state === "failed" && (
            <p role="alert" className="text-err-text">
              {t("settings.history.visual.playFailed")}
            </p>
          )}
        </div>
        <button
          type="button"
          className={ICON_BUTTON}
          onClick={() => void saveCopy(t, note, "video")}
          title={t("settings.history.visual.saveCopy")}
          aria-label={t("settings.history.visual.saveCopy")}
        >
          <Download className="w-4 h-4" aria-hidden />
        </button>
        <button
          type="button"
          className={ICON_BUTTON}
          onClick={() =>
            void deleteVisual(
              t,
              t("settings.history.visual.deleteVideoConfirm"),
              () => commands.deleteVisualVideo(note.id),
            )
          }
          title={t("settings.history.visual.deleteVideo")}
          aria-label={t("settings.history.visual.deleteVideo")}
        >
          <Trash2 className="w-4 h-4" aria-hidden />
        </button>
      </div>
    </div>
  );
};
