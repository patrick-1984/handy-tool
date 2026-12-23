import { listen, type EventCallback } from "@tauri-apps/api/event";
import {
  CheckMenuItem,
  Menu,
  MenuItem,
  PredefinedMenuItem,
  Submenu,
} from "@tauri-apps/api/menu";
import React, { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  AlertCircle,
  Camera,
  CameraOff,
  Check,
  Lock,
  Mic,
  MicOff,
  Volume2,
  X,
} from "lucide-react";
import "./RecordingOverlay.css";
import {
  cameraLook,
  cameraShown,
  messageToShow,
  needsSmallText,
} from "./cameraButton";
import { PauseGlyph, PlayGlyph, TGlyph } from "./glyphs";
import { progressColorVars } from "./progressColor";
import {
  commands,
  type CancelBehavior,
  type CaptureSource,
  type LiveTextMode,
  type ProgressStyle,
  type VisualStatus,
} from "@/bindings";
import i18n, { syncLanguageFromSettings } from "@/i18n";
import { getLanguageDirection } from "@/lib/utils/rtl";
import { useOsType } from "@/hooks/useOsType";
import { takeShortcutsAvailable } from "@/lib/utils/keyboard";
import { visualTextKey } from "@/lib/visualCodes";

type OverlayState =
  | "recording"
  | "paused"
  | "transcribing"
  | "processing"
  | "no-microphone"
  | "microphone-blocked"
  | "microphone-error"
  // Shown with no take running, just for a sound source change.
  | "notice";

/** A sound source change from the shortcut or the menu, shown for a moment. */
interface CaptureSourceNotice {
  source: CaptureSource;
  /** The take in progress keeps its source; the next one uses the new one. */
  next_take: boolean;
  /** Set for a microphone change (2.7.0): its name ("" = the default). */
  microphone?: string;
}

/** The backend's "microphone-notice" event. */
interface MicrophoneNotice {
  name: string;
  next_take: boolean;
}

/**
 * The backend numbers every show and hide of the pill ("rev"). A show comes as
 * the "show-overlay" event, and the page can also ask for the current one
 * (`overlaySync`): an event is lost when the page was not alive to hear it, as
 * after hours idle.
 */
interface ShowPayload {
  state: OverlayState;
  rev: number;
  /** The sound source change of a notice-only pill. */
  notice?: CaptureSourceNotice | null;
}
const CAPTURE_NOTICE_MS = 1500;

// The pill's own short names, so the change fits on it.
const CAPTURE_SOURCE_LABELS: Record<CaptureSource, string> = {
  microphone: "overlay.captureSource.microphone",
  system_audio: "overlay.captureSource.systemAudio",
  microphone_and_system_audio: "overlay.captureSource.both",
};

// Why a take could not start; each is shown briefly, then the overlay hides.
const MICROPHONE_PROBLEMS: Partial<Record<OverlayState, string>> = {
  "no-microphone": "overlay.noMicrophone",
  "microphone-blocked": "overlay.microphoneBlocked",
  "microphone-error": "overlay.microphoneError",
};

// The sound bars: the voice range (400 Hz - 4 kHz) in 16 bands, low to high
// pitch, in the middle of the pill.
const BAR_BANDS = 16;
/** Below this level a band is drawn in the darker cyan. */
const QUIET_BAND = 0.12;

/** How long the pill says that a picture was saved, and what went wrong. */
const SAVED_MS = 1200;
const VISUAL_MESSAGE_MS = 3500;
/** `hoverLabel` while the pointer is on the camera button, whose name changes
 *  with what is captured. */
const CAMERA_HOVER = "camera";

const RecordingOverlay: React.FC = () => {
  const { t } = useTranslation();
  const osType = useOsType();
  const [isVisible, setIsVisible] = useState(false);
  const [state, setState] = useState<OverlayState>("recording");
  // The overlay appears the moment the shortcut is pressed, but a microphone that
  // has been idle can take most of a second to deliver audio - and some then fade
  // in, too quiet for speech to be kept. Show "starting" rather than a waveform
  // the user talks over until a mic-level update says the microphone is live.
  const [micLive, setMicLive] = useState(false);
  // How far the transcription is after stop (percent); null until the backend
  // reports one (it waits half a second, and has no figure for the online API
  // and OpenRouter engines).
  const [progress, setProgress] = useState<number | null>(null);
  // The figure on screen counts up to each new one instead of jumping: 1% per
  // step, bigger steps for a bigger gap, so even a jump rolls up smoothly.
  const [shownProgress, setShownProgress] = useState<number | null>(null);
  // The backend sends 100 the moment the transcript exists, and the figure shows
  // it at once. A pill hidden before its figure got to 100% (the text was ready
  // but none was sent) runs it up in a quick burst, then fades.
  const [finishing, setFinishing] = useState(false);
  const shownProgressRef = useRef<number | null>(null);
  shownProgressRef.current = shownProgress;
  useEffect(() => {
    const target = finishing ? 100 : progress;
    if (target === null) {
      setShownProgress(null);
      return;
    }
    if (shownProgress !== null && shownProgress >= target) {
      if (!finishing) return;
      const timer = setTimeout(() => setIsVisible(false), 120);
      return () => clearTimeout(timer);
    }
    // The backend's 100 means the text is ready and is being pasted: show it at
    // once rather than counting up to it.
    if (
      (target === 100 && !finishing) ||
      window.matchMedia("(prefers-reduced-motion: reduce)").matches
    ) {
      setShownProgress(target);
      return;
    }
    const timer = setTimeout(
      () => {
        const from = shownProgress ?? 0;
        const gap = target - from;
        const step = finishing
          ? Math.max(2, Math.round(gap / 3))
          : Math.max(1, Math.round(gap / 6));
        setShownProgress(Math.min(target, from + step));
      },
      finishing ? 16 : 30,
    );
    return () => clearTimeout(timer);
  }, [progress, shownProgress, finishing]);
  // Voice-like sound too quiet to be kept was heard just now.
  const [tooQuiet, setTooQuiet] = useState(false);
  // Progress Style: a line along the bottom, or the light round the edge.
  const [progressStyle, setProgressStyle] = useState<ProgressStyle>("line");
  // Glow strength in percent, and whether the line glows too.
  const [glow, setGlow] = useState(100);
  const [lineGlow, setLineGlow] = useState(false);
  // Progress Colour ("" = the default cyan).
  const [progressColor, setProgressColor] = useState("");
  // Wide sound bars (2.5 px bars and gaps).
  const [soundBarsWide, setSoundBarsWide] = useState(false);
  // Pause button (optional) and the live text box switch (the T button).
  const [pauseEnabled, setPauseEnabled] = useState(false);
  const [liveTextBox, setLiveTextBox] = useState(false);
  // What the button under the mouse does, shown in the middle of the pill.
  const [hoverLabel, setHoverLabel] = useState<string | null>(null);
  // A sound source change, shown for a moment: in the middle of a take's pill,
  // over the whole pill when it appears just for the change.
  const [notice, setNotice] = useState<CaptureSourceNotice | null>(null);
  // A take's state is on the pill (set as its show arrives, cleared on hide): a
  // notice-only show racing a take's start must not replace the take's state.
  const takeShownRef = useRef(false);
  const noticeTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  // Shown on its own, the pill keeps the notice until it fades out.
  const lastNoticeRef = useRef<CaptureSourceNotice | null>(null);
  const [levels, setLevels] = useState<number[]>(Array(BAR_BANDS).fill(0));
  const direction = getLanguageDirection(i18n.language);

  // The last show or hide of the backend this page drew (0 = none yet).
  const appliedRevRef = useRef(0);

  // Video capture (Windows): whether the pill has the camera button, and what is
  // captured.
  const [videoCapture, setVideoCapture] = useState(false);
  const [visual, setVisual] = useState<VisualStatus | null>(null);
  const visualRef = useRef<VisualStatus | null>(null);
  // Counts what was asked and told: an answer that something newer overtook is
  // dropped.
  const visualRevRef = useRef(0);
  // What the capture has to say, for a moment.
  const [visualNote, setVisualNote] = useState<{
    key: string;
    ms: number;
  } | null>(null);
  // Above 0: a picture was just saved, and the button shows a tick.
  const [justSaved, setJustSaved] = useState(0);
  useEffect(() => {
    if (justSaved === 0) return;
    const timer = setTimeout(() => setJustSaved(0), SAVED_MS);
    return () => clearTimeout(timer);
  }, [justSaved]);

  const followVideoCapture = async (on: boolean) => {
    const asked = ++visualRevRef.current;
    let shown = false;
    // While it is off, nothing more is asked.
    if (on && osType === "windows") {
      const result = await commands.getVideoCaptureStatus();
      if (asked !== visualRevRef.current) return;
      shown = result.status !== "ok" || result.data.supported;
      if (result.status === "ok") {
        visualRef.current = result.data.visual;
        setVisual(result.data.visual);
      }
    }
    setVideoCapture(shown);
    // A button that goes away tells nobody that the pointer left it.
    if (!shown) setHoverLabel((l) => (l === CAMERA_HOVER ? null : l));
  };
  const refreshVideoCapture = async () => {
    if (osType !== "windows") return;
    try {
      const settings = await commands.getAppSettings();
      if (settings.status === "ok")
        await followVideoCapture(settings.data.video_capture_enabled ?? false);
    } catch (e) {
      console.warn("Failed to ask about Video capture:", e);
    }
  };

  useEffect(() => {
    let disposed = false;
    const unlisteners: Array<() => void> = [];
    const on = async <T,>(name: string, handler: EventCallback<T>) => {
      const unlisten = await listen<T>(name, handler);
      if (disposed) unlisten();
      else unlisteners.push(unlisten);
    };

    const showNotice = (next: CaptureSourceNotice) => {
      lastNoticeRef.current = next;
      setNotice(next);
      if (noticeTimerRef.current) clearTimeout(noticeTimerRef.current);
      noticeTimerRef.current = setTimeout(
        () => setNotice(null),
        CAPTURE_NOTICE_MS,
      );
    };

    // The language and the look settings of the pill. Not awaited before the
    // pill is shown: a slow or stuck call must not keep the pill off the screen.
    const refreshFromSettings = async () => {
      await syncLanguageFromSettings();
      const settings = await commands.getAppSettings();
      if (disposed || settings.status !== "ok") return;
      setPauseEnabled(settings.data.pause_button_enabled ?? false);
      setLiveTextBox(settings.data.live_text_box_enabled ?? false);
      // Reduce motion: the circling light becomes the line.
      const style = settings.data.progress_style ?? "line";
      setProgressStyle(
        style === "lap" &&
          window.matchMedia("(prefers-reduced-motion: reduce)").matches
          ? "line"
          : style,
      );
      setSoundBarsWide(settings.data.sound_bars_wide ?? false);
      setProgressColor(settings.data.progress_color ?? "");
      setGlow(settings.data.progress_glow ?? 100);
      setLineGlow(settings.data.progress_line_glow ?? false);
      // Overlay Size: the window is already that size; the page follows.
      document.documentElement.style.zoom = String(
        (settings.data.pill_scale ?? 100) / 100,
      );
      await followVideoCapture(settings.data.video_capture_enabled ?? false);
    };

    // A show of the backend: from its event, or from asking. Each is drawn once
    // (the backend sends a show again until it is confirmed).
    const applyShow = ({
      state: overlayState,
      rev,
      notice: next,
    }: ShowPayload) => {
      if (rev <= appliedRevRef.current) return;
      appliedRevRef.current = rev;
      if (next) showNotice(next);
      if (overlayState !== "notice") takeShownRef.current = true;
      else if (takeShownRef.current) return;
      setState(overlayState);
      setHoverLabel(null);
      setMicLive(false);
      setTooQuiet(false);
      setProgress(null);
      setFinishing(false);
      // A new take starts from flat bars, not from where the last one ended.
      setLevels(Array(BAR_BANDS).fill(0));
      // Recording is over, and with it what the capture had to say.
      if (overlayState !== "recording" && overlayState !== "paused")
        setVisualNote(null);
      setIsVisible(true);
      refreshFromSettings().catch((e) =>
        console.warn("Failed to refresh the pill's settings:", e),
      );
    };

    const applyHide = (rev: number) => {
      if (rev <= appliedRevRef.current) return;
      appliedRevRef.current = rev;
      takeShownRef.current = false;
      setVisualNote(null);
      const shown = shownProgressRef.current;
      if (shown !== null && shown < 100) {
        setFinishing(true); // hides once the figure reaches 100%
      } else {
        setIsVisible(false);
      }
    };

    // Says which show or hide this page drew (which confirms it to the backend,
    // or the backend sends it again) and draws what the backend has on the pill
    // now. Asked when the page loads, when it becomes visible, and after every
    // event: this is what brings the pill back when an event was lost.
    const syncWithBackend = async () => {
      try {
        const snapshot = await commands.overlaySync(appliedRevRef.current);
        if (disposed) return;
        if (snapshot.state) {
          applyShow({
            state: snapshot.state as OverlayState,
            rev: snapshot.rev,
            notice: snapshot.notice,
          });
        } else {
          applyHide(snapshot.rev);
        }
      } catch (e) {
        console.warn("Failed to sync the pill with the backend:", e);
      }
    };

    const setupEventListeners = async () => {
      await on<ShowPayload>("show-overlay", (event) => {
        applyShow(event.payload);
        void syncWithBackend();
      });

      await on<number>("hide-overlay", (event) => {
        applyHide(event.payload);
        void syncWithBackend();
      });

      await on<boolean>("live-text-box-changed", (event) =>
        setLiveTextBox(event.payload),
      );

      await on<CaptureSourceNotice>("capture-source-notice", (event) =>
        showNotice(event.payload),
      );
      // A microphone picked during the take (from this menu or Settings).
      await on<MicrophoneNotice>("microphone-notice", (event) =>
        showNotice({
          source: "microphone",
          next_take: event.payload.next_take,
          microphone: event.payload.name,
        }),
      );

      // Transcription progress after stop, only meaningful in "transcribing"
      await on<number>("transcription-progress", (event) =>
        setProgress(event.payload),
      );

      // Listen for mic-level updates
      await on<{
        levels: number[];
        live: boolean;
        too_quiet: boolean;
      }>("mic-level", (event) => {
        const { levels: newLevels, live, too_quiet } = event.payload;
        setTooQuiet(too_quiet);
        // Already shaped by the backend (rise at once, fall back slowly, the same
        // scale as the "Too quiet" hint): drawn as they come.
        setLevels(
          Array.from({ length: BAR_BANDS }, (_, i) => newLevels[i] || 0),
        );
        if (live) setMicLive(true);
      });

      // What Video capture does (Windows).
      await on<VisualStatus>("visual-status", ({ payload: now }) => {
        const before = visualRef.current;
        visualRevRef.current++;
        visualRef.current = now;
        setVisual(now);
        const key = messageToShow(before, now);
        if (key) setVisualNote({ key, ms: VISUAL_MESSAGE_MS });
        if (before && now.pictures > before.pictures)
          setJustSaved(now.pictures);
        if (now.state !== "off") {
          setVideoCapture(true);
          return;
        }
        // No window, or the whole of it was switched off: that is stored a
        // moment after this is told.
        setTimeout(() => {
          if (!disposed) void refreshVideoCapture();
        }, 300);
      });

      // Everything is listened to: whatever was shown before that is drawn now.
      await syncWithBackend();
    };

    // The window comes up from hidden: the page may have been asleep for hours.
    const onVisibility = () => {
      if (document.visibilityState === "visible") void syncWithBackend();
    };
    document.addEventListener("visibilitychange", onVisibility);

    setupEventListeners();

    return () => {
      disposed = true;
      document.removeEventListener("visibilitychange", onVisibility);
      unlisteners.forEach((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    // The WebView's own menu (Refresh, Save as, Print) has no place on the pill.
    const noMenu = (e: MouseEvent) => e.preventDefault();
    // A hover label must not outlive the pointer: no mouseleave reaches the
    // button when the pointer leaves through a menu or the window loses focus.
    const clearHover = () => setHoverLabel(null);
    document.addEventListener("contextmenu", noMenu);
    document.documentElement.addEventListener("mouseleave", clearHover);
    window.addEventListener("blur", clearHover);
    return () => {
      document.removeEventListener("contextmenu", noMenu);
      document.documentElement.removeEventListener("mouseleave", clearHover);
      window.removeEventListener("blur", clearHover);
    };
  }, []);

  useEffect(() => {
    // Windows: a click on the pill, and every right-click menu (the native menu
    // brings its window to the front), can take the foreground from the app the
    // user dictates into - the paste at stop would then miss it. Note that app
    // while the pointer comes onto the pill (hovering never activates it) and
    // hand the foreground back after a click; menus do it in popup().
    if (osType !== "windows") return;
    const note = () => {
      commands.overlayNoteFocus();
    };
    const restore = (e: MouseEvent) => {
      if (e.button === 0) commands.overlayRestoreFocus();
    };
    // Video capture switched on during a take: nobody tells the pill, so it asks
    // when the pointer comes.
    const refresh = () => void refreshVideoCapture();
    document.documentElement.addEventListener("mouseenter", note);
    document.documentElement.addEventListener("mouseenter", refresh);
    document.addEventListener("mousedown", note, true);
    document.addEventListener("mouseup", restore);
    return () => {
      document.documentElement.removeEventListener("mouseenter", note);
      document.documentElement.removeEventListener("mouseenter", refresh);
      document.removeEventListener("mousedown", note, true);
      document.removeEventListener("mouseup", restore);
    };
  }, [osType]);

  // Hovering a button names it in the middle of the pill.
  const hoverProps = (label: string) => ({
    onMouseEnter: () => setHoverLabel(label),
    onMouseLeave: () => setHoverLabel(null),
  });

  // Right-click menus. Native, so the small pill window does not clip them.
  type MenuEntry = MenuItem | CheckMenuItem | PredefinedMenuItem | Submenu;
  const popup = async (entries: Promise<MenuEntry>[]) => {
    setHoverLabel(null);
    const menu = await Menu.new({ items: await Promise.all(entries) });
    // On Windows this returns once the menu has closed.
    await menu.popup();
    if (osType === "windows") commands.overlayRestoreFocus();
  };
  const openAt = (section: string, titleKey: string) => () => {
    commands.openSettingsAt(section, titleKey);
  };
  const changeShortcut = (shortcutId: string) =>
    MenuItem.new({
      text: t("overlay.menu.changeShortcut"),
      action: openAt(
        "shortcuts",
        `settings.general.shortcut.bindings.${shortcutId}.name`,
      ),
    });
  const separator = () => PredefinedMenuItem.new({ item: "Separator" });
  const currentSettings = async () => {
    const result = await commands.getAppSettings();
    return result.status === "ok" ? result.data : null;
  };

  const liveTextMenu = async () => {
    const mode = (await currentSettings())?.live_text_mode ?? "last_words";
    const style = (value: LiveTextMode, key: string) =>
      CheckMenuItem.new({
        text: t(key),
        checked: mode === value,
        action: () => {
          commands.changeLiveTextModeSetting(value);
        },
      });
    await popup([
      style("last_words", "settings.general.liveTextMode.lastWords"),
      style("full_text", "settings.general.liveTextMode.fullText"),
      separator(),
      MenuItem.new({
        text: t("overlay.menu.liveTextSettings"),
        action: openAt("general", "settings.general.liveTextBox.label"),
      }),
      changeShortcut("toggle_live_text_box"),
    ]);
  };

  const pauseMenu = () =>
    popup([
      // Take-only shortcuts are never registered on Linux, so not offered there.
      ...(takeShortcutsAvailable(osType) ? [changeShortcut("pause")] : []),
      // Not while paused: without the button a paused take could only be stopped.
      ...(state === "recording"
        ? [
            MenuItem.new({
              text: t("overlay.menu.hidePause"),
              action: () => {
                setHoverLabel(null);
                setPauseEnabled(false);
                commands.changePauseButtonSetting(false);
              },
            }),
          ]
        : []),
    ]);

  const cancelMenu = async () => {
    const behavior =
      (await currentSettings())?.cancel_behavior ?? "finish_silently";
    const option = (value: CancelBehavior, key: string) =>
      CheckMenuItem.new({
        text: t(key),
        checked: behavior === value,
        action: () => {
          commands.changeCancelBehaviorSetting(value);
        },
      });
    await popup([
      option(
        "finish_silently",
        "settings.general.cancelBehavior.options.finishSilently",
      ),
      option(
        "discard_recording",
        "settings.general.cancelBehavior.options.discardRecording",
      ),
      ...(takeShortcutsAvailable(osType)
        ? [separator(), changeShortcut("cancel")]
        : []),
    ]);
  };
  // The sound bars' menu: the microphone (every system) and what takes record
  // from (Windows only, like the setting). A change during a take applies to
  // that take at once where it can.
  const soundMenu = async () => {
    const settings = await currentSettings();
    const source = settings?.capture_source ?? "microphone";
    const selected = settings?.selected_microphone ?? null;
    const devices = await commands.getAvailableMicrophones();
    const microphones = devices.status === "ok" ? devices.data : [];
    const micItems = microphones.map((device) => {
      const isDefault = device.index === "default";
      return CheckMenuItem.new({
        text: isDefault ? t("overlay.menu.defaultMicrophone") : device.name,
        checked: isDefault ? selected === null : device.name === selected,
        action: () => {
          commands.setSelectedMicrophone(isDefault ? "default" : device.name);
        },
      });
    });
    const option = (value: CaptureSource, key: string) =>
      CheckMenuItem.new({
        text: t(key),
        checked: source === value,
        action: () => {
          commands.chooseCaptureSource(value);
        },
      });
    const windows = osType === "windows";
    await popup([
      Submenu.new({
        text: t("overlay.menu.microphone"),
        items: await Promise.all(micItems),
      }),
      ...(windows
        ? [
            separator(),
            MenuItem.new({
              text: t("settings.advanced.captureSource.title"),
              enabled: false,
            }),
            option(
              "microphone",
              "settings.advanced.captureSource.options.microphone",
            ),
            option(
              "system_audio",
              "settings.advanced.captureSource.options.systemAudio",
            ),
            option(
              "microphone_and_system_audio",
              "settings.advanced.captureSource.options.both",
            ),
          ]
        : []),
      separator(),
      MenuItem.new({
        text: t("overlay.menu.soundSettings"),
        action: windows
          ? openAt("general", "settings.advanced.captureSource.title")
          : openAt("general", "settings.sound.microphone.title"),
      }),
      ...(windows ? [changeShortcut("cycle_capture_source")] : []),
    ]);
  };
  const look = cameraLook(visual);
  const cameraMenu = () =>
    popup([
      ...(look === "on" || look === "paused"
        ? [
            MenuItem.new({
              text: t("settings.videoCapture.window.stop"),
              action: () => {
                commands.clearCaptureApproval();
              },
            }),
            separator(),
          ]
        : []),
      MenuItem.new({
        text: t("overlay.visual.settings"),
        action: openAt("general", "settings.videoCapture.enabled.label"),
      }),
      changeShortcut("pin_picture"),
    ]);
  // Without a window the backend opens the window list instead.
  const takePicture = async () => {
    const result = await commands.pinPicture();
    const saved = result.status === "ok" && result.data.outcome === "saved";
    const key = saved
      ? "overlay.visual.saved"
      : visualTextKey(
          result.status === "ok" ? result.data.reason : result.error,
        );
    if (key) setVisualNote({ key, ms: saved ? SAVED_MS : VISUAL_MESSAGE_MS });
  };

  const shownNotice =
    notice ?? (state === "notice" ? lastNoticeRef.current : null);
  // On its own the notice takes the whole pill; during a take only the middle,
  // so cancel, pause and T stay usable.
  const noticeOnly = state === "notice";
  const noticeView = shownNotice && (
    <div className="capture-notice" role="status">
      <span className="capture-notice-icons" aria-hidden>
        {shownNotice.source !== "system_audio" && <Mic size={13} />}
        {shownNotice.source !== "microphone" && <Volume2 size={13} />}
      </span>
      <span className="capture-notice-text">
        <span className="capture-notice-caption">
          {t(
            shownNotice.next_take
              ? "overlay.captureSource.nextTake"
              : shownNotice.microphone !== undefined
                ? "overlay.menu.microphone"
                : "overlay.captureSource.now",
          )}
        </span>
        <span className="capture-notice-source">
          {shownNotice.microphone !== undefined
            ? shownNotice.microphone || t("overlay.menu.defaultMicrophone")
            : t(CAPTURE_SOURCE_LABELS[shownNotice.source])}
        </span>
      </span>
    </div>
  );
  // The camera button, and what it has to say: after a sound source notice, and
  // never over the name of another button under the pointer.
  const camera = cameraShown(videoCapture, state, micLive);
  const pictures = visual?.pictures ?? 0;
  const cameraName = {
    choose: [t("overlay.visual.chooseWindow")],
    on: [
      t("overlay.visual.takePicture"),
      t("overlay.visual.capturing", {
        app: visual?.app || t("settings.videoCapture.now.unknownApp"),
      }),
    ],
    paused: [
      t("overlay.visual.takePicture"),
      t("overlay.visual.message.paused"),
    ],
    lost: [
      t("overlay.visual.message.window_gone"),
      t("overlay.visual.chooseWindow"),
    ],
  }[look];
  const onCamera = hoverLabel === CAMERA_HOVER;
  const free = camera && !shownNotice && (!hoverLabel || onCamera);
  const noteShown = free && visualNote !== null;
  const visualText = noteShown
    ? t(visualNote.key)
    : free && onCamera
      ? cameraName.join("\n")
      : null;
  useEffect(() => {
    if (!visualNote || !noteShown) return;
    const timer = setTimeout(() => setVisualNote(null), visualNote.ms);
    return () => clearTimeout(timer);
  }, [visualNote, noteShown]);

  const onMenu = (open: () => void) => (e: React.MouseEvent) => {
    e.preventDefault();
    open();
  };

  return (
    // The pill sits in transparent room of its own (the window's margin), so
    // the edge light can run centred on its border.
    <div
      dir={direction}
      className={`pill-frame ${isVisible ? "fade-in" : ""}`}
      style={
        {
          "--glow": glow / 100,
          ...progressColorVars(progressColor),
        } as React.CSSProperties
      }
    >
      <div
        className={`recording-overlay ${noticeOnly && shownNotice ? "noticing" : ""} ${
          camera && pauseEnabled ? "tight" : ""
        } ${visualText ? "telling" : ""}`}
      >
        {/* A sound source change on its own covers the pill. */}
        {noticeOnly && noticeView}
        {/* A microphone problem takes the whole pill: no buttons then. */}
        {!MICROPHONE_PROBLEMS[state] && state !== "notice" && (
          <div className="overlay-float-btn">
            <button
              type="button"
              className={`float-button ${liveTextBox ? "active" : ""}`}
              aria-label={t("overlay.liveTextBox")}
              aria-pressed={liveTextBox}
              {...hoverProps(t("overlay.liveTextBox"))}
              onContextMenu={onMenu(liveTextMenu)}
              onClick={async () => {
                const result = await commands.toggleLiveTextBox();
                if (result.status === "ok") setLiveTextBox(result.data);
              }}
            >
              <TGlyph />
            </button>
          </div>
        )}
        <div
          className={`overlay-middle ${!noticeOnly && shownNotice ? "noticing" : ""}`}
          onContextMenu={
            state === "recording" || state === "paused"
              ? onMenu(soundMenu)
              : undefined
          }
        >
          {/* During a take: in the middle for a moment, like a button's name. */}
          {!noticeOnly && noticeView}
          {visualText && (
            <div
              className={`visual-note ${needsSmallText(visualText) ? "small" : ""}`}
              role={noteShown ? "status" : undefined}
            >
              {visualText}
            </div>
          )}
          {hoverLabel && !onCamera && (
            <div className="overlay-message hover-label">{hoverLabel}</div>
          )}
          {!hoverLabel && state === "recording" && !micLive && (
            <div className="transcribing-text">
              <span className="overlay-spinner" aria-hidden />
              <span className="text">{t("overlay.startingMic")}</span>
            </div>
          )}
          {!hoverLabel && state === "recording" && micLive && tooQuiet && (
            <div className="overlay-message too-quiet">
              {t("overlay.tooQuiet")}
            </div>
          )}
          {!hoverLabel && state === "recording" && micLive && !tooQuiet && (
            <div className={`bars-container ${soundBarsWide ? "wide" : ""}`}>
              {levels.map((v, i) => (
                <div
                  key={i}
                  className="bar"
                  style={{
                    // 0..1 of the travel from 4 px (silence) to 20 px, linear: the
                    // backend's level is the curve.
                    height: `${4 + Math.min(1, Math.max(0, v)) * 16}px`,
                    transition:
                      "height 60ms ease-out, background 120ms ease-out",
                    // Quiet bands in a darker cyan: the level reads without motion.
                    background:
                      v < QUIET_BAND ? "var(--overlay-bar-low)" : undefined,
                  }}
                />
              ))}
            </div>
          )}
          {!hoverLabel && state === "paused" && (
            <div className="overlay-message paused-message">
              {t("overlay.paused")}
            </div>
          )}
          {!hoverLabel && state === "transcribing" && (
            <div className="transcribing-text">
              {/* With a percentage the figure (and the progress light) show it
                  working; the spinner's room goes to the words. */}
              {shownProgress === null && (
                <span className="overlay-spinner" aria-hidden />
              )}
              <span className="text">
                {shownProgress === null
                  ? t("overlay.transcribing")
                  : t("overlay.transcribingProgress", {
                      percent: shownProgress,
                    })}
              </span>
            </div>
          )}
          {!hoverLabel && state === "processing" && (
            <div className="transcribing-text">
              <span className="overlay-spinner" aria-hidden />
              <span className="text">{t("overlay.processing")}</span>
            </div>
          )}
          {MICROPHONE_PROBLEMS[state] && (
            <div className="overlay-message problem">
              {state === "no-microphone" ? (
                <MicOff size={13} aria-hidden />
              ) : state === "microphone-blocked" ? (
                <Lock size={13} aria-hidden />
              ) : (
                <AlertCircle size={13} aria-hidden />
              )}
              {t(MICROPHONE_PROBLEMS[state]!)}
            </div>
          )}
        </div>

        <div className="overlay-right">
          {camera && (
            <button
              type="button"
              className={`cancel-button camera ${look} ${pictures > 0 || look === "choose" ? "counting" : ""}`}
              aria-label={[
                ...cameraName,
                t("settings.history.visual.pictures", { count: pictures }),
              ].join(". ")}
              {...hoverProps(CAMERA_HOVER)}
              onContextMenu={onMenu(cameraMenu)}
              onClick={() => void takePicture()}
            >
              {justSaved > 0 ? (
                <Check size={13} strokeWidth={3} aria-hidden />
              ) : look === "lost" ? (
                <CameraOff size={13} aria-hidden />
              ) : (
                <Camera size={13} aria-hidden />
              )}
              {(pictures > 0 || look === "choose") && (
                <span className="camera-count" aria-hidden>
                  {pictures > 0 ? pictures : "+"}
                </span>
              )}
            </button>
          )}
          {/* Not while the microphone starts (nothing to pause yet): its room
              goes to "Starting mic...". While transcribing it is gone too. */}
          {pauseEnabled &&
            ((state === "recording" && micLive) || state === "paused") && (
              <button
                type="button"
                className={`cancel-button ${state === "paused" ? "resume" : ""}`}
                aria-label={t(
                  state === "paused" ? "overlay.resume" : "overlay.pause",
                )}
                {...hoverProps(
                  t(state === "paused" ? "overlay.resume" : "overlay.pause"),
                )}
                onContextMenu={onMenu(pauseMenu)}
                onClick={() => commands.togglePauseRecording()}
              >
                {state === "paused" ? <PlayGlyph /> : <PauseGlyph />}
              </button>
            )}
          {/* Cancel, also while transcribing: the text is then not pasted. */}
          {(state === "recording" ||
            state === "paused" ||
            state === "transcribing" ||
            state === "processing") && (
            <button
              type="button"
              className="cancel-button"
              aria-label={t("common.cancel")}
              {...hoverProps(t("common.cancel"))}
              onContextMenu={onMenu(cancelMenu)}
              onClick={() => {
                commands.cancelOperation();
              }}
            >
              <X size={12} strokeWidth={2.5} aria-hidden />
            </button>
          )}
        </div>
      </div>
      {/* How far the transcription is (Progress Style: line), clipped to the
          pill's inside; outside the pill so its glow is not cut off. */}
      {progressStyle === "line" &&
        state === "transcribing" &&
        shownProgress !== null && (
          <div
            className={`progress-line ${lineGlow ? "glow" : ""}`}
            aria-hidden
          >
            <div className="progress-line-clip">
              <div
                className="overlay-progress"
                style={{ width: `${shownProgress}%` }}
              />
            </div>
          </div>
        )}
      {progressStyle === "ring" &&
        state === "transcribing" &&
        shownProgress !== null && (
          // Progress Style: ring - the light running round the pill, centred
          // on its border, clockwise from the bottom centre; its trail stays
          // lit, one even colour and glow up to the figure.
          <div className="progress-ring" aria-hidden>
            <div
              className="progress-ring-light"
              style={{ "--ring-p": shownProgress } as React.CSSProperties}
            />
          </div>
        )}
      {state === "transcribing" &&
        (progressStyle === "lap" ||
          // Line and ring need a figure; until there is one (no timings for
          // this model yet, or the first half second) the lap shows it working.
          (shownProgress === null &&
            (progressStyle === "line" || progressStyle === "ring"))) && (
          // Progress Style: lap - a thin light with a fading tail circling the
          // edge, one lap every 1.6 s; the figure is in the words.
          <div className="progress-lap" aria-hidden />
        )}
    </div>
  );
};

export default RecordingOverlay;
