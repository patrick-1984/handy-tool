import React from "react";
import { useTranslation } from "react-i18next";
import { Dropdown } from "../../ui/Dropdown";
import { SettingContainer } from "../../ui/SettingContainer";
import { useSettings } from "../../../hooks/useSettings";
import { useNavStore } from "../../../stores/navStore";
import { providerProblem, sentTo } from "./describeProviders";

/** Which provider describes a picture, and where the pictures go with it. All
 *  are listed; one that cannot do it cannot be picked and says why. */
export const DescribeProvider: React.FC = () => {
  const { t } = useTranslation();
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const navigateTo = useNavStore((s) => s.navigateTo);

  const providers = (getSetting("llm_providers") ?? [])
    // Only counts tokens: it answers nothing.
    .filter((p) => p.kind !== "openai_local")
    .map((provider) => ({ provider, problem: providerProblem(provider) }));
  const chosen = getSetting("video_capture_describe_provider") ?? "";
  const usable = providers.filter((p) => p.problem === null);
  const used = usable.find((p) => p.provider.id === chosen)?.provider;
  const lost = chosen !== "" && !used;
  const target = sentTo(used?.base_url);

  return (
    <>
      <SettingContainer
        title={t("settings.videoCapture.describe.title")}
        description={t("settings.videoCapture.describe.description")}
        descriptionMode="tooltip"
        grouped={true}
      >
        <Dropdown
          // One width: a long model name is cut, not the reason next to it.
          className="w-[320px] max-w-full [&>button]:w-full"
          options={[
            { value: "", label: t("settings.videoCapture.describe.none") },
            ...providers.map(({ provider, problem }) => ({
              value: provider.id,
              label: provider.model
                ? `${provider.name} · ${provider.model}`
                : provider.name,
              disabled: problem !== null,
              hint: problem
                ? t(`settings.videoCapture.describe.problems.${problem}`)
                : undefined,
            })),
          ]}
          selectedValue={chosen}
          onSelect={(id) =>
            void updateSetting("video_capture_describe_provider", id || null)
          }
          disabled={isUpdating("video_capture_describe_provider")}
        />
      </SettingContainer>
      {target && (
        <p className="px-4 py-2.5 text-[13px] leading-[18px] text-text-secondary break-words">
          {target === "thisPc"
            ? t("settings.videoCapture.describe.staysHere")
            : t("settings.videoCapture.describe.sentTo", target)}
        </p>
      )}
      {(lost || usable.length === 0) && (
        <p className="px-4 py-2.5 text-[13px] leading-[18px] text-warn-text">
          {lost
            ? t("settings.videoCapture.describe.lost")
            : t("settings.videoCapture.describe.noneUsable")}{" "}
          <button
            type="button"
            className="text-accent-text underline cursor-pointer"
            onClick={() => navigateTo("llmProviders")}
          >
            {t("settings.videoCapture.describe.openProviders")}
          </button>
        </p>
      )}
    </>
  );
};
