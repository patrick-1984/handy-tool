import type { CaptureWindow, Result } from "@/bindings";

/** Pictures as data URLs, by the id of their window. */
export type Miniatures = Record<number, string>;

/**
 * Asks for one miniature after the other, from the top of the list. A window
 * without one keeps its symbol: that is no error to the user, who can still
 * choose it.
 */
export const loadMiniatures = async (
  windows: CaptureWindow[],
  ask: (id: number) => Promise<Result<string | null, string>>,
  show: (id: number, picture: string) => void,
  isOver: () => boolean,
): Promise<void> => {
  for (const { id, minimized } of windows) {
    if (minimized) continue;
    if (isOver()) return;
    const result = await ask(id).catch(() => null);
    if (isOver()) return;
    if (result?.status === "ok" && result.data) show(id, result.data);
  }
};
