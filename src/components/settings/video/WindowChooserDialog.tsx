import React, { useCallback, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { AppWindow, Loader2, RefreshCw, X } from "lucide-react";
import { Alert } from "../../ui/Alert";
import { Button } from "../../ui/Button";
import { useEscape } from "../../../hooks/useEscape";
import { useSettings } from "../../../hooks/useSettings";
import {
  commands,
  type CapturePreview,
  type CaptureWindow,
  type CropRect,
} from "@/bindings";
import { visualErrorKey } from "@/lib/visualCodes";
import { captureLine } from "./captureLine";
import { CrashSafeNotice } from "./CrashSafeNotice";
import { CropBox } from "./CropBox";
import { cropPixels, FULL_CROP, isFull, minSize } from "./cropMath";
import { useMiniatures } from "./useMiniatures";
import { useWindowChooser } from "./windowChooserStore";

/**
 * Choose what is captured: a window from the list, then its preview with the
 * crop frame. Nothing is captured before "Use this window".
 */
export const WindowChooserDialog: React.FC<{ onClose: () => void }> = ({
  onClose,
}) => {
  const { t } = useTranslation();
  const { getSetting } = useSettings();
  const crashSafe = getSetting("crash_resilient_recording") ?? true;
  const goesBack = useWindowChooser((s) => s.stood !== null);

  const [windows, setWindows] = useState<CaptureWindow[] | null>(null);
  /** The window whose preview is being taken. */
  const [waitingFor, setWaitingFor] = useState<number | null>(null);
  const [chosen, setChosen] = useState<{
    window: CaptureWindow;
    preview: CapturePreview;
  } | null>(null);
  const [crop, setCrop] = useState<CropRect>(FULL_CROP);
  const [saving, setSaving] = useState(false);
  /** Key of the text that says what went wrong. */
  const [problem, setProblem] = useState<string | null>(null);
  // Not beside the preview, which asks the same window for a picture.
  const miniatures = useMiniatures(
    windows,
    chosen === null && waitingFor === null,
  );

  const load = useCallback(async () => {
    setWindows(null);
    const result = await commands.listCaptureWindows();
    if (result.status === "error") setProblem(visualErrorKey(result.error));
    setWindows(result.status === "ok" ? result.data : []);
  }, []);
  useEffect(() => {
    if (crashSafe) void load();
  }, [crashSafe, load]);

  const dialogRef = useRef<HTMLDivElement>(null);
  const titleRef = useRef<HTMLHeadingElement>(null);
  // Back to the button that opened it.
  useEffect(() => {
    const opener = document.activeElement;
    return () => {
      if (opener instanceof HTMLElement) opener.focus();
    };
  }, []);
  // Each step starts at its title, so a screen reader reads it.
  useEffect(() => titleRef.current?.focus(), [chosen]);

  // Once "Use this window" is on its way it can no longer be taken back here.
  const close = () => {
    if (!saving) onClose();
  };
  useEscape(close);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Tab") return;
      // Tab stays in the dialog.
      const stops = dialogRef.current?.querySelectorAll<HTMLElement>(
        'button:not(:disabled), [tabindex="0"]',
      );
      if (!stops?.length) return;
      const [first, last] = [stops[0], stops[stops.length - 1]];
      const at = document.activeElement;
      // A button that was switched off or went away leaves the focus outside.
      const lost = !dialogRef.current?.contains(at);
      if (e.shiftKey && (lost || at === first || at === titleRef.current)) {
        e.preventDefault();
        last.focus();
      } else if (!e.shiftKey && (lost || at === last)) {
        e.preventDefault();
        first.focus();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const pick = async (window: CaptureWindow) => {
    setProblem(null);
    setWaitingFor(window.id);
    const result = await commands.previewCaptureWindow(window.id);
    setWaitingFor(null);
    if (result.status === "error") {
      setProblem(visualErrorKey(result.error));
      void load();
      return;
    }
    setCrop(FULL_CROP);
    setChosen({ window, preview: result.data });
  };

  const backToList = () => {
    setProblem(null);
    setChosen(null);
    void load();
  };

  const use = async () => {
    if (!chosen) return;
    setProblem(null);
    setSaving(true);
    const result = await commands.approveCaptureWindow(
      chosen.preview.preview_id,
      crop,
    );
    setSaving(false);
    if (result.status === "ok") {
      toast.success(captureLine(t, result.data));
      onClose();
      return;
    }
    // A mark that is too small can be corrected here; anything else needs a
    // new preview.
    if (result.error !== "bad_area") backToList();
    setProblem(visualErrorKey(result.error));
  };

  const pixels =
    chosen && cropPixels(crop, chosen.preview.width, chosen.preview.height);

  return createPortal(
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-scrim p-4"
      onClick={close}
      role="presentation"
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="window-chooser-title"
        aria-describedby="window-chooser-text"
        className="w-[720px] max-w-full max-h-[92vh] flex flex-col rounded-lg bg-surface border border-border shadow-float overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-start justify-between gap-3 px-5 pt-4 pb-3 border-b border-border">
          <div className="min-w-0">
            <h2
              ref={titleRef}
              tabIndex={-1}
              id="window-chooser-title"
              // Room for the focus frame.
              className="w-fit mb-1 text-[15px] font-semibold text-text"
            >
              {chosen
                ? t("settings.videoCapture.chooser.markTitle")
                : t("settings.videoCapture.chooser.title")}
            </h2>
            <p
              id="window-chooser-text"
              className="text-[13px] leading-[18px] text-text-secondary"
            >
              {chosen
                ? t("settings.videoCapture.chooser.markDescription")
                : t("settings.videoCapture.chooser.description")}
            </p>
          </div>
          <button
            type="button"
            onClick={close}
            disabled={saving}
            aria-label={t("common.cancel")}
            className="inline-flex items-center justify-center h-7 w-7 shrink-0 rounded-md text-text-secondary hover:bg-hover cursor-pointer disabled:cursor-default disabled:text-dis-text disabled:hover:bg-transparent"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="overflow-y-auto px-5 py-4 space-y-3 min-h-40">
          {problem && crashSafe && (
            <div role="alert">
              <Alert variant="warning">{t(problem)}</Alert>
            </div>
          )}
          {!crashSafe ? (
            <CrashSafeNotice />
          ) : chosen && pixels ? (
            <>
              <p className="text-[13px] font-medium truncate">
                {chosen.window.title}
              </p>
              {/* Room for the handles, which stand half outside the picture. */}
              <div className="px-2 py-1">
                <CropBox
                  src={chosen.preview.data_url}
                  alt={t("settings.videoCapture.chooser.previewAlt", {
                    title: chosen.window.title,
                  })}
                  crop={crop}
                  min={minSize(chosen.preview.width, chosen.preview.height)}
                  onChange={setCrop}
                />
              </div>
              <div className="flex flex-wrap items-center justify-between gap-2 text-[13px]">
                <span className="tabular-nums text-text-secondary">
                  {t("settings.videoCapture.chooser.area", pixels)}
                </span>
                <Button
                  variant="secondary"
                  size="sm"
                  onClick={() => setCrop(FULL_CROP)}
                  disabled={isFull(crop)}
                >
                  {t("settings.videoCapture.chooser.whole")}
                </Button>
              </div>
              <Alert variant="info">
                <p className="font-medium">
                  {t("settings.videoCapture.chooser.note")}
                </p>
                <p className="mt-1">
                  {t("settings.videoCapture.chooser.visibleHint")}
                </p>
                {!goesBack && (
                  <p className="mt-1">
                    {t("settings.videoCapture.chooser.focusHint")}
                  </p>
                )}
              </Alert>
            </>
          ) : (
            <>
              <div className="flex justify-end">
                <Button
                  variant="secondary"
                  size="sm"
                  onClick={() => {
                    setProblem(null);
                    void load();
                  }}
                  disabled={windows === null || waitingFor !== null}
                >
                  <RefreshCw className="w-3.5 h-3.5" aria-hidden />
                  {t("settings.videoCapture.chooser.refresh")}
                </Button>
              </div>
              <p role="status" className="text-[13px] text-text-secondary">
                {windows === null
                  ? t("settings.videoCapture.chooser.loading")
                  : waitingFor !== null
                    ? t("settings.videoCapture.chooser.previewing")
                    : windows.length === 0
                      ? t("settings.videoCapture.chooser.empty")
                      : ""}
              </p>
              {windows !== null && windows.length > 0 && (
                <ul className="card divide-y divide-border">
                  {windows.map((w) => (
                    <li key={w.id}>
                      <button
                        type="button"
                        onClick={() => void pick(w)}
                        disabled={w.minimized || waitingFor !== null}
                        className="w-full flex items-center gap-3 px-3 py-2 text-start rounded-lg cursor-pointer hover:bg-hover disabled:cursor-not-allowed disabled:hover:bg-transparent disabled:text-dis-text"
                      >
                        {/* Its title stands beside it, so it needs no text. */}
                        <span className="w-32 h-20 shrink-0 flex items-center justify-center overflow-hidden rounded-md border border-border bg-surface2 text-text-secondary">
                          {miniatures[w.id] ? (
                            <img
                              src={miniatures[w.id]}
                              alt=""
                              draggable={false}
                              className="max-w-full max-h-full"
                            />
                          ) : (
                            <AppWindow className="w-6 h-6" aria-hidden />
                          )}
                        </span>
                        <span className="min-w-0 flex-1">
                          <span className="block text-sm font-medium truncate">
                            {w.title}
                          </span>
                          <span
                            className={`block text-xs tabular-nums truncate ${w.minimized ? "" : "text-text-secondary"}`}
                          >
                            {[
                              w.app,
                              w.minimized
                                ? t("settings.videoCapture.chooser.minimized")
                                : `${w.width} × ${w.height}`,
                            ]
                              .filter(Boolean)
                              .join(" · ")}
                          </span>
                        </span>
                        {waitingFor === w.id && (
                          <Loader2
                            className="w-4 h-4 shrink-0 animate-spin text-text-secondary"
                            aria-hidden
                          />
                        )}
                      </button>
                    </li>
                  ))}
                </ul>
              )}
            </>
          )}
        </div>

        <div className="flex items-center gap-2 px-5 py-3 bg-surface2 border-t border-border">
          {chosen && (
            <Button variant="secondary" onClick={backToList} disabled={saving}>
              {t("settings.videoCapture.chooser.back")}
            </Button>
          )}
          <span className="flex-1" />
          <Button variant="secondary" onClick={close} disabled={saving}>
            {t("common.cancel")}
          </Button>
          {chosen && crashSafe && (
            <Button
              variant="primary"
              onClick={() => void use()}
              disabled={saving}
            >
              {t("settings.videoCapture.chooser.use")}
            </Button>
          )}
        </div>
      </div>
    </div>,
    document.body,
  );
};
