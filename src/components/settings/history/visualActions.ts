import type { TFunction } from "i18next";
import { save } from "@tauri-apps/plugin-dialog";
import { toast } from "sonner";
import { commands, type VisualItem } from "@/bindings";
import { isSure } from "@/lib/isSure";
import { visualErrorKey } from "@/lib/visualCodes";
import { copyName } from "./visualTime";

/** Deletes pictures or video after a yes. */
export const deleteVisual = async (
  t: TFunction,
  question: string,
  work: () => Promise<{ status: "ok" } | { status: "error"; error: string }>,
) => {
  if (!(await isSure(question, t("settings.history.visual.title")))) return;
  const result = await work();
  if (result.status === "error")
    toast.error(
      t("settings.history.visual.deleteFailed", {
        error: t(visualErrorKey(result.error)),
      }),
    );
};

/** Copies a picture or the video to the place picked in the system's dialog. */
export const saveCopy = async (
  t: TFunction,
  note: { id: string; started_unix: number },
  item: VisualItem | "video",
) => {
  const failed = (error: string) =>
    toast.error(t("settings.history.visual.copyFailed", { error }));
  try {
    const path = await save({
      defaultPath: copyName(note.started_unix, item),
      filters: [
        item === "video"
          ? { name: "MP4", extensions: ["mp4"] }
          : { name: "PNG", extensions: ["png"] },
      ],
    });
    if (!path) return;
    const result = await commands.saveVisualCopy(
      note.id,
      item === "video" ? item : String(item.id),
      path,
    );
    if (result.status === "error") failed(t(visualErrorKey(result.error)));
    else toast.success(t("settings.history.visual.copySaved"));
  } catch (e) {
    failed(String(e));
  }
};
