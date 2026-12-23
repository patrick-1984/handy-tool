import { ask } from "@tauri-apps/plugin-dialog";

/** Asks before something is deleted or replaced. Only a yes counts: not a closed dialog and
 *  not one that could not be shown. (Never `window.confirm`: Tauri's dialog
 *  plugin makes it answer later, so its answer always reads as a yes.) */
export const isSure = async (
  question: string,
  title: string,
): Promise<boolean> => {
  try {
    return (await ask(question, { title, kind: "warning" })) === true;
  } catch (e) {
    console.error("The question could not be asked:", e);
    return false;
  }
};
