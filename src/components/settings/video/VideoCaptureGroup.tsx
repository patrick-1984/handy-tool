import React from "react";
import { useTranslation } from "react-i18next";
import { Video } from "lucide-react";
import { Alert } from "../../ui/Alert";
import { Dropdown } from "../../ui/Dropdown";
import { SettingContainer } from "../../ui/SettingContainer";
import { SettingsGroup, SubSettings } from "../../ui/SettingsGroup";
import { ToggleSwitch } from "../../ui/ToggleSwitch";
import { useOsType } from "../../../hooks/useOsType";
import { useSettings } from "../../../hooks/useSettings";
import { ShortcutInput } from "../ShortcutInput";
import { CaptureNow } from "./CaptureNow";
import { CrashSafeNotice } from "./CrashSafeNotice";
import { DescribeProvider } from "./DescribeProvider";
import { FfmpegRow } from "./FfmpegRow";
import { useVideoCaptureStatus } from "./useVideoCaptureStatus";

/** Pictures per second on offer; the backend reads anything else as the first. */
const RATES = [5, 10, 15];

/** General › Video capture: pictures and a video of one window during a take.
 *  Windows only, and off until it is switched on. */
export const VideoCaptureGroup: React.FC = () => {
  const { t } = useTranslation();
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const osType = useOsType();
  if (osType !== "windows") return null;

  const enabled = getSetting("video_capture_enabled") ?? false;
  const crashSafe = getSetting("crash_resilient_recording") ?? true;

  return (
    <SettingsGroup
      icon={Video}
      title={t("settings.videoCapture.title")}
      tag={t("setup.catalog.windowsOnly")}
    >
      <ToggleSwitch
        lead
        // Without crash-safe recording, switching it on shows nothing more.
        noRevealHint={!crashSafe}
        checked={enabled}
        onChange={(value) => void updateSetting("video_capture_enabled", value)}
        isUpdating={isUpdating("video_capture_enabled")}
        label={t("settings.videoCapture.enabled.label")}
        description={t("settings.videoCapture.enabled.description")}
        descriptionMode="tooltip"
        grouped={true}
      />
      {!crashSafe ? (
        <div className="card-break mt-4">
          <CrashSafeNotice />
        </div>
      ) : (
        // Once it is stored: before that the backend still has it off.
        enabled && !isUpdating("video_capture_enabled") && <Options />
      )}
    </SettingsGroup>
  );
};

const Options: React.FC = () => {
  const { t } = useTranslation();
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const { support, visual, ffmpeg, setFfmpeg } = useVideoCaptureStatus();
  const recordVideo = getSetting("video_capture_record_video") ?? false;
  const fps = getSetting("video_capture_fps") ?? RATES[0];

  if (support && !support.supported)
    return (
      <div className="card-break mt-4">
        <Alert variant="warning">
          {t("overlay.visual.message.unsupported")}
        </Alert>
      </div>
    );

  return (
    <SubSettings>
      <CaptureNow visual={visual} />
      <ShortcutInput shortcutId="pin_picture" grouped={true} />
      <ToggleSwitch
        checked={getSetting("video_capture_auto_stills") ?? false}
        onChange={(value) =>
          void updateSetting("video_capture_auto_stills", value)
        }
        isUpdating={isUpdating("video_capture_auto_stills")}
        label={t("settings.videoCapture.autoStills.label")}
        description={t("settings.videoCapture.autoStills.description")}
        descriptionMode="tooltip"
        grouped={true}
      />
      <ToggleSwitch
        lead
        checked={recordVideo}
        onChange={(value) =>
          void updateSetting("video_capture_record_video", value)
        }
        isUpdating={isUpdating("video_capture_record_video")}
        label={t("settings.videoCapture.recordVideo.label")}
        description={t("settings.videoCapture.recordVideo.description")}
        descriptionMode="tooltip"
        grouped={true}
      />
      {recordVideo && !isUpdating("video_capture_record_video") && (
        <>
          <FfmpegRow status={ffmpeg} onStatus={setFfmpeg} />
          <SettingContainer
            title={t("settings.videoCapture.fps.title")}
            description={t("settings.videoCapture.fps.description")}
            descriptionMode="tooltip"
            grouped={true}
          >
            <Dropdown
              options={RATES.map((rate) => ({
                value: String(rate),
                label: t("settings.videoCapture.fps.option", { fps: rate }),
              }))}
              selectedValue={String(RATES.includes(fps) ? fps : RATES[0])}
              onSelect={(value) =>
                void updateSetting("video_capture_fps", Number(value))
              }
              disabled={isUpdating("video_capture_fps")}
            />
          </SettingContainer>
        </>
      )}
      <DescribeProvider />
    </SubSettings>
  );
};
