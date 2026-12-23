import React, { useRef } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { Button } from "../../ui/Button";
import { SettingContainer } from "../../ui/SettingContainer";
import { commands, type VisualStatus } from "@/bindings";
import { visualErrorKey } from "@/lib/visualCodes";
import { captureDetails, captureLine } from "./captureLine";
import { useWindowChooser } from "./windowChooserStore";

/** Which window is captured, what is happening now, and the way to change it. */
export const CaptureNow: React.FC<{ visual: VisualStatus | null }> = ({
  visual,
}) => {
  const { t } = useTranslation();
  const showChooser = useWindowChooser((s) => s.show);
  const chooseRef = useRef<HTMLDivElement>(null);

  const running = visual?.state === "capturing" || visual?.state === "paused";
  const armed = visual?.state === "armed";
  const details = visual ? captureDetails(t, visual) : [];

  const stop = async () => {
    const result = await commands.clearCaptureApproval();
    if (result.status === "error") {
      toast.error(t(visualErrorKey(result.error)));
      return;
    }
    // The button that had the keyboard focus goes away.
    chooseRef.current?.querySelector("button")?.focus();
  };

  return (
    <SettingContainer
      title={t("settings.videoCapture.window.title")}
      description={t("settings.videoCapture.window.description")}
      descriptionMode="tooltip"
      grouped={true}
      layout="stacked"
    >
      <div role="status" className="text-[13px] leading-[18px]">
        <p className="flex items-start gap-2">
          {visual?.state === "capturing" && (
            <span
              className="mt-[5px] w-2 h-2 shrink-0 rounded-full bg-recording"
              aria-hidden
            />
          )}
          <span className="min-w-0 break-words">{captureLine(t, visual)}</span>
        </p>
        {details.length > 0 && (
          <p className="mt-0.5 text-text-secondary">{details.join(" · ")}</p>
        )}
      </div>
      <div className="mt-2.5 flex flex-wrap items-center gap-2">
        <div ref={chooseRef}>
          <Button
            variant={running || armed ? "secondary" : "primary"}
            onClick={showChooser}
          >
            {running || armed
              ? t("settings.videoCapture.window.chooseOther")
              : t("settings.videoCapture.window.choose")}
          </Button>
        </div>
        {(running || armed) && (
          <Button
            variant={running ? "danger-ghost" : "secondary"}
            onClick={() => void stop()}
          >
            {running
              ? t("settings.videoCapture.window.stop")
              : t("settings.videoCapture.window.drop")}
          </Button>
        )}
      </div>
    </SettingContainer>
  );
};
