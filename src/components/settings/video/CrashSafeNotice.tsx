import React from "react";
import { useTranslation } from "react-i18next";
import { Alert } from "../../ui/Alert";
import { Button } from "../../ui/Button";
import { useSettings } from "../../../hooks/useSettings";

/** Video capture works only while crash-safe recording is on. */
export const CrashSafeNotice: React.FC = () => {
  const { t } = useTranslation();
  const { updateSetting, isUpdating } = useSettings();
  return (
    <Alert variant="warning">
      <p>{t("settings.videoCapture.crashSafe.text")}</p>
      <Button
        variant="secondary"
        size="sm"
        className="mt-2"
        onClick={() => void updateSetting("crash_resilient_recording", true)}
        disabled={isUpdating("crash_resilient_recording")}
      >
        {t("settings.videoCapture.crashSafe.turnOn")}
      </Button>
    </Alert>
  );
};
