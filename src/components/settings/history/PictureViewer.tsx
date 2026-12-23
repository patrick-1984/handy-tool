import React, { useEffect, useRef } from "react";
import { createPortal } from "react-dom";
import { useTranslation } from "react-i18next";
import { convertFileSrc } from "@tauri-apps/api/core";
import { ChevronLeft, ChevronRight, Download, X } from "lucide-react";
import type { VisualItem, VisualNote } from "@/bindings";
import { useEscape } from "@/hooks/useEscape";
import { PictureDescription } from "./PictureDescription";
import { saveCopy } from "./visualActions";
import { intoTake, timeOfDay } from "./visualTime";

const BUTTON =
  "inline-flex items-center justify-center h-8 w-8 shrink-0 rounded-md text-text-secondary hover:bg-hover hover:text-text transition-colors cursor-pointer disabled:cursor-default disabled:text-dis-text disabled:hover:bg-transparent";

/** One picture of a take, as large as the window allows. Previous and next also
 *  with the arrow keys; Escape or a click beside it closes. */
export const PictureViewer: React.FC<{
  note: VisualNote;
  /** In the order they were taken. */
  items: VisualItem[];
  index: number;
  onIndex: (index: number) => void;
  onClose: () => void;
}> = ({ note, items, index, onIndex, onClose }) => {
  const { t, i18n } = useTranslation();
  const dialogRef = useRef<HTMLDivElement>(null);
  const item = items[index];

  // The keyboard goes to the picture, and back to where it was.
  useEffect(() => {
    const opener = document.activeElement;
    dialogRef.current?.focus();
    return () => {
      if (opener instanceof HTMLElement) opener.focus();
    };
  }, []);

  useEscape(onClose);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const go = (to: number) => {
        e.preventDefault();
        if (to >= 0 && to < items.length) onIndex(to);
      };
      const ahead = document.documentElement.dir === "rtl" ? -1 : 1;
      if (e.key === "ArrowLeft") go(index - ahead);
      if (e.key === "ArrowRight") go(index + ahead);
      if (e.key !== "Tab") return;
      // Tab stays in the dialog.
      const stops = dialogRef.current?.querySelectorAll<HTMLElement>(
        "button:not(:disabled)",
      );
      if (!stops?.length) return;
      const [first, last] = [stops[0], stops[stops.length - 1]];
      const at = document.activeElement;
      // On no button: at the start, or its button was just switched off.
      const lost = !Array.from(stops).some((stop) => stop === at);
      if (e.shiftKey ? lost || at === first : lost || at === last) {
        e.preventDefault();
        (e.shiftKey ? last : first).focus();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [index, items.length, onIndex]);

  const alt = t("settings.history.visual.pictureAlt", {
    offset: intoTake(item.taken_ms),
  });
  return createPortal(
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-scrim p-4"
      onClick={onClose}
      role="presentation"
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-label={alt}
        tabIndex={-1}
        className="w-full h-full flex flex-col rounded-lg bg-surface border border-border shadow-float overflow-hidden focus:outline-none"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="shrink-0 flex items-center gap-1 px-3 py-2 border-b border-border text-[13px]">
          <span className="min-w-0 flex-1 truncate tabular-nums">
            {t("settings.history.visual.takenAt", {
              offset: intoTake(item.taken_ms),
              time: timeOfDay(item.taken_unix, i18n.language),
            })}
          </span>
          <button
            type="button"
            className={BUTTON}
            onClick={() => onIndex(index - 1)}
            disabled={index === 0}
            title={t("settings.history.visual.previous")}
            aria-label={t("settings.history.visual.previous")}
          >
            <ChevronLeft className="w-4 h-4 rtl:-scale-x-100" aria-hidden />
          </button>
          <span
            className="tabular-nums text-text-secondary whitespace-nowrap"
            aria-live="polite"
          >
            {t("settings.history.visual.position", {
              index: index + 1,
              total: items.length,
            })}
          </span>
          <button
            type="button"
            className={BUTTON}
            onClick={() => onIndex(index + 1)}
            disabled={index === items.length - 1}
            title={t("settings.history.visual.next")}
            aria-label={t("settings.history.visual.next")}
          >
            <ChevronRight className="w-4 h-4 rtl:-scale-x-100" aria-hidden />
          </button>
          <button
            type="button"
            className={BUTTON}
            onClick={() => void saveCopy(t, note, item)}
            title={t("settings.history.visual.saveCopy")}
            aria-label={t("settings.history.visual.saveCopy")}
          >
            <Download className="w-4 h-4" aria-hidden />
          </button>
          <button
            type="button"
            className={BUTTON}
            onClick={onClose}
            title={t("common.close")}
            aria-label={t("common.close")}
          >
            <X className="w-4 h-4" aria-hidden />
          </button>
        </div>
        <div className="flex-1 min-h-0 bg-surface2">
          {/* The key: never the last picture under the next one's time. */}
          <img
            key={item.id}
            src={convertFileSrc(item.path)}
            alt={alt}
            className="w-full h-full object-scale-down"
          />
        </div>
        <div className="shrink-0 max-h-[35%] overflow-y-auto px-3 py-2 border-t border-border">
          <PictureDescription note={note.id} item={item} />
        </div>
      </div>
    </div>,
    document.body,
  );
};
