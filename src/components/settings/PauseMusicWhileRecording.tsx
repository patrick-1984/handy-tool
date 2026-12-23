import React from "react";
import { useTranslation } from "react-i18next";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { useSettings } from "../../hooks/useSettings";
import { useOsType } from "../../hooks/useOsType";

interface PauseMusicWhileRecordingToggleProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

/**
 * Windows-only: only there can Handy ask other programs' players to pause and
 * continue. Hidden elsewhere, as the sound source is.
 */
export const PauseMusicWhileRecording: React.FC<PauseMusicWhileRecordingToggleProps> =
  React.memo(({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting, isUpdating } = useSettings();
    const osType = useOsType();

    if (osType !== "windows") return null;

    const pauseEnabled = getSetting("pause_music_while_recording") ?? false;

    return (
      <ToggleSwitch
        checked={pauseEnabled}
        onChange={(enabled) =>
          updateSetting("pause_music_while_recording", enabled)
        }
        isUpdating={isUpdating("pause_music_while_recording")}
        label={t("settings.sound.pauseMusic.label")}
        description={t("settings.sound.pauseMusic.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      />
    );
  });
