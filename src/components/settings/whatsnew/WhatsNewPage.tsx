import React, { useEffect, useState } from "react";
import { takeShortcutsAvailable } from "@/lib/utils/keyboard";
import { useTranslation } from "react-i18next";
import { getVersion } from "@tauri-apps/api/app";
import { ArrowRight } from "lucide-react";
import { SettingsGroup, SectionTitle } from "../../ui/SettingsGroup";
import { Button } from "../../ui/Button";
import { useNavStore } from "../../../stores/navStore";
import { useOsType } from "../../../hooks/useOsType";
import { highlightSetting } from "../../../lib/settingsSearch";
import { useModelStore } from "../../../stores/modelStore";
import { getTranslatedModelName } from "../../../lib/utils/modelTranslation";
import type { SidebarSection } from "../../Sidebar";
import type { HistoryTab } from "../../../stores/navStore";

/** One new thing: its text (whatsNew.items.<key>) and where it lives. */
interface Item {
  key: string;
  section?: SidebarSection;
  /** The settings to outline there (their titles' i18n keys), as search does. */
  titleKeys?: string[];
  /** Outlined instead when the setting is hidden (its parent switch is off). */
  fallbackKey?: string;
  /** Outline the card of the model used for dictation. */
  dictationModel?: boolean;
  /** For History: the tab to open. */
  historyTab?: HistoryTab;
  /** Its setting exists on Windows only: no Show me elsewhere. */
  windowsOnly?: boolean;
  /** Its setting is hidden on Linux (take-only shortcuts): no Show me there. */
  notOnLinux?: boolean;
}

/**
 * The last three GitHub releases, newest first: what each brought to someone
 * updating from the one before. Add the next release on top and drop the oldest.
 */
const RELEASES: { version: string; items: Item[] }[] = [
  {
    version: "2.9.1",
    items: [
      {
        key: "windowMiniatures",
        section: "general",
        titleKeys: ["settings.videoCapture.window.title"],
        fallbackKey: "settings.videoCapture.enabled.label",
        windowsOnly: true,
      },
    ],
  },
  {
    version: "2.9.0",
    items: [
      {
        key: "pauseMusic",
        section: "general",
        titleKeys: ["settings.sound.pauseMusic.label"],
        windowsOnly: true,
      },
      {
        key: "videoCapture",
        section: "general",
        titleKeys: ["settings.videoCapture.enabled.label"],
        windowsOnly: true,
      },
      {
        key: "describePictures",
        section: "general",
        titleKeys: ["settings.videoCapture.describe.title"],
        fallbackKey: "settings.videoCapture.enabled.label",
        windowsOnly: true,
      },
      { key: "questionsWait", section: "history", historyTab: "recordings" },
    ],
  },
  {
    version: "2.8.1",
    items: [{ key: "liveWhisperFinish" }],
  },
  {
    version: "2.8.0",
    items: [
      { key: "nvidiaEngine", section: "models" },
      { key: "pillBars" },
      { key: "altGr", section: "shortcuts", windowsOnly: true },
    ],
  },
  {
    version: "2.7.1",
    items: [{ key: "autoLanguage" }],
  },
  {
    version: "2.7.0",
    items: [
      { key: "pinPages", section: "appearance" },
      { key: "backForward" },
      { key: "appearancePage", section: "appearance" },
      {
        key: "pillMicrophone",
        section: "general",
        titleKeys: ["settings.sound.microphone.title"],
      },
      { key: "filesBatch", section: "files" },
    ],
  },
  {
    version: "2.6.0",
    items: [
      { key: "historySearch", section: "history", historyTab: "recordings" },
    ],
  },
  {
    version: "2.5.2",
    items: [
      {
        key: "speakersModelFix",
        section: "speakers",
        titleKeys: ["settings.speakers.model.name"],
      },
    ],
  },
  {
    version: "2.5.1",
    items: [
      {
        key: "speakersPaste",
        section: "speakers",
        titleKeys: ["settings.speakers.paste.label"],
      },
      { key: "progressKept" },
      { key: "historyFixes", section: "history", historyTab: "recordings" },
    ],
  },
  {
    version: "2.5.0",
    items: [
      {
        key: "localSpeakers",
        section: "speakers",
        titleKeys: ["settings.speakers.afterTake.label"],
      },
      {
        key: "historyTour",
        section: "setups",
        titleKeys: ["setup.catalog.history.title"],
      },
      { key: "historyMenu", section: "history", historyTab: "recordings" },
      {
        key: "historyFavorites",
        section: "history",
        historyTab: "favorites",
      },
      {
        key: "combine",
        section: "combine",
        titleKeys: ["settings.combine.separator.title"],
      },
      { key: "onlineOnTheFly", section: "models" },
    ],
  },
  {
    version: "2.4.1",
    items: [
      { key: "parakeetVersions", section: "models" },
      { key: "logArchive" },
    ],
  },
  {
    version: "2.4.0",
    items: [
      {
        key: "sttServer",
        section: "sttServer",
        titleKeys: ["settings.sttServer.url.title"],
      },
      {
        key: "failover",
        section: "models",
        titleKeys: ["settings.models.fallback.second.title"],
      },
      { key: "huggingFace", section: "models" },
      { key: "modelSettings", section: "models" },
    ],
  },
  {
    version: "2.3.1",
    items: [{ key: "longTakes", section: "history", historyTab: "recordings" }],
  },
  {
    version: "2.3.0",
    items: [
      {
        key: "takeTextFile",
        section: "history",
        historyTab: "settings",
        titleKeys: ["settings.advanced.recordingTextFile.label"],
      },
      {
        key: "fileDrop",
        section: "files",
        titleKeys: ["settings.files.transcribe.choose.title"],
      },
      {
        key: "onlineFiles",
        section: "files",
        titleKeys: ["settings.files.model.title"],
      },
    ],
  },
  {
    version: "2.2.3",
    items: [
      { key: "playerSeek", section: "history", historyTab: "recordings" },
    ],
  },
  {
    version: "2.2.2",
    items: [
      {
        key: "proxy",
        section: "proxy",
        titleKeys: ["settings.advanced.proxy.auth.title"],
        windowsOnly: true,
      },
    ],
  },
  {
    version: "2.2.1",
    items: [
      {
        key: "foldersFollowFiles",
        section: "files",
        titleKeys: ["settings.translator.model.title"],
      },
    ],
  },
  {
    version: "2.2.0",
    items: [
      {
        key: "steadyMic",
        section: "general",
        titleKeys: ["settings.sound.micWarmup.title"],
      },
      { key: "segmentsWhileSpeaking" },
      {
        key: "flmFiles",
        section: "files",
        titleKeys: ["settings.files.model.title"],
        windowsOnly: true,
      },
      { key: "transcribeAgain", section: "history", historyTab: "recordings" },
    ],
  },
  {
    version: "2.1.4",
    items: [
      {
        key: "keeperRefresh",
        section: "shortcuts",
        titleKeys: ["settings.shortcuts.keeper.label"],
        windowsOnly: true,
      },
      { key: "vulkanOptional" },
    ],
  },
  {
    version: "2.1.2",
    items: [{ key: "hallucinationFilter" }, { key: "remoteClipboard" }],
  },
  {
    version: "2.1.1",
    items: [
      { key: "updateIcon" },
      {
        key: "keeperPasteLast",
        section: "setups",
        titleKeys: ["setup.catalog.remote.title"],
        windowsOnly: true,
      },
      { key: "calmerHints" },
    ],
  },
  {
    version: "2.1.0",
    items: [
      {
        key: "shortcutKeeper",
        section: "shortcuts",
        titleKeys: ["settings.shortcuts.keeper.label"],
        windowsOnly: true,
      },
      { key: "hotkeyRelease" },
    ],
  },
];

/** localStorage: the app version whose news were last opened (the sidebar's dot). */
export const WHATS_NEW_SEEN_KEY = "handy.whatsNewSeen";
export const WHATS_NEW_SEEN_EVENT = "handy:whats-new-seen";

/**
 * What's new (sidebar): the new and changed things of the last releases, each
 * with a "Show me" that opens its page and outlines the setting.
 */
export const WhatsNewPage: React.FC = () => {
  const { t } = useTranslation();
  const osType = useOsType();
  const navigateTo = useNavStore((s) => s.navigateTo);
  const models = useModelStore((s) => s.models);
  const currentModel = useModelStore((s) => s.currentModel);
  const [installed, setInstalled] = useState("");

  // Opened: the sidebar's dot goes until the next version.
  useEffect(() => {
    getVersion().then((version) => {
      setInstalled(version);
      try {
        localStorage.setItem(WHATS_NEW_SEEN_KEY, version);
      } catch {
        // No storage: the dot simply stays.
      }
      window.dispatchEvent(new Event(WHATS_NEW_SEEN_EVENT));
    });
  }, []);

  const show = (item: Item) => {
    if (!item.section) return;
    navigateTo(item.section, item.historyTab);
    const fallback = item.fallbackKey ? t(item.fallbackKey) : undefined;
    for (const key of item.titleKeys ?? [])
      highlightSetting(t(key), 0, fallback);
    if (item.dictationModel) {
      const model = models.find((m) => m.id === currentModel);
      if (model) highlightSetting(getTranslatedModelName(model, t));
    }
  };

  return (
    <div className="w-full space-y-6">
      <p className="text-sm text-text-secondary">{t("whatsNew.intro")}</p>
      {RELEASES.map((release) => (
        <div key={release.version} className="space-y-2">
          <div className="px-0.5 flex items-center gap-2">
            <SectionTitle
              title={t("whatsNew.release", { version: release.version })}
            />
            {release.version === installed && (
              <span className="inline-flex items-center h-5 px-1.5 rounded bg-accent-soft text-xs font-semibold text-accent-text">
                {t("whatsNew.installed")}
              </span>
            )}
          </div>
          <SettingsGroup>
            {release.items.map((item) => (
              <div
                key={item.key}
                className="flex items-center justify-between gap-4 px-4 py-3"
              >
                <div className="min-w-0">
                  <p className="text-sm font-semibold">
                    {t(`whatsNew.items.${item.key}.title`)}
                  </p>
                  <p className="text-[13px] leading-[18px] text-text-secondary">
                    {t(`whatsNew.items.${item.key}.description`)}
                  </p>
                </div>
                {item.section &&
                  (!item.windowsOnly || osType === "windows") &&
                  (!item.notOnLinux || takeShortcutsAvailable(osType)) && (
                    <Button
                      variant="secondary"
                      size="sm"
                      className="shrink-0"
                      onClick={() => show(item)}
                    >
                      {t("whatsNew.show")}
                      <ArrowRight
                        className="w-3.5 h-3.5 rtl:-scale-x-100"
                        aria-hidden
                      />
                    </Button>
                  )}
              </div>
            ))}
          </SettingsGroup>
        </div>
      ))}
    </div>
  );
};
