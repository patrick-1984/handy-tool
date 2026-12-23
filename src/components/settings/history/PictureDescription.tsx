import React from "react";
import { useTranslation } from "react-i18next";
import { Loader2, Sparkles, X } from "lucide-react";
import { Button } from "../../ui/Button";
import type { VisualItem } from "@/bindings";
import { highlightSetting } from "@/lib/settingsSearch";
import { visualErrorKey } from "@/lib/visualCodes";
import { useNavStore } from "@/stores/navStore";
import {
  jobKey,
  startDescribing,
  stopDescribing,
  useDescribeJobs,
} from "./describeJobs";

/** What the chosen model says about a picture, and the button that asks it. */
export const PictureDescription: React.FC<{
  note: string;
  item: VisualItem;
}> = ({ note, item }) => {
  const { t } = useTranslation();
  const navigateTo = useNavStore((s) => s.navigateTo);
  const job = useDescribeJobs((s) => s.jobs[jobKey(note, item.id)]);
  const running = job !== undefined && job.error === null;

  const chooseProvider = () => {
    navigateTo("general");
    highlightSetting(
      t("settings.videoCapture.describe.title"),
      0,
      // Shown instead while Video capture is off.
      t("settings.videoCapture.enabled.label"),
    );
  };

  return (
    <div className="space-y-1.5 text-[13px] leading-[18px]">
      {item.description && (
        <div>
          {/* The model's words as they are: text, never a page or a link. */}
          <p className="max-h-60 overflow-y-auto whitespace-pre-line break-words select-text cursor-text">
            {item.description}
          </p>
          <p className="mt-0.5 text-xs text-text-secondary break-words">
            {t("settings.history.visual.describedBy", {
              model: item.described_by ?? "",
            })}
          </p>
        </div>
      )}
      <div role="status">
        {running && (
          <span className="inline-flex items-center gap-1.5 text-text-secondary">
            <Loader2 className="w-3.5 h-3.5 animate-spin" aria-hidden />
            {t("settings.history.visual.describing")}
          </span>
        )}
        {job?.error && (
          <p className="text-err-text break-words">
            {job.error === "no_provider"
              ? t("settings.history.visual.noProvider")
              : t("settings.history.visual.describeFailed", {
                  error: t(visualErrorKey(job.error)),
                })}
          </p>
        )}
      </div>
      <div className="flex flex-wrap gap-1.5">
        {running ? (
          <Button
            variant="secondary"
            size="sm"
            onClick={() => stopDescribing(note, item.id)}
          >
            <X className="w-3.5 h-3.5" aria-hidden />
            {t("settings.history.visual.describeCancel")}
          </Button>
        ) : (
          <Button
            variant="secondary"
            size="sm"
            onClick={() => void startDescribing(note, item.id)}
          >
            <Sparkles className="w-3.5 h-3.5" aria-hidden />
            {t(
              item.description
                ? "settings.history.visual.describeAgain"
                : "settings.history.visual.describe",
            )}
          </Button>
        )}
        {(job?.error === "no_provider" ||
          job?.error === "provider_unsuitable") && (
          <Button variant="secondary" size="sm" onClick={chooseProvider}>
            {t("settings.history.visual.chooseProvider")}
          </Button>
        )}
      </div>
    </div>
  );
};
