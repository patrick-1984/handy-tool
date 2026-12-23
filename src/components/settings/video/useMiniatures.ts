import { useEffect, useState } from "react";
import { commands, type CaptureWindow } from "@/bindings";
import { loadMiniatures, type Miniatures } from "./miniatures";

/**
 * The small pictures of the listed windows, by the window's id, as they come in.
 * They are gone with the list. While `wanted` is false no more are asked for.
 */
export const useMiniatures = (
  windows: CaptureWindow[] | null,
  wanted: boolean,
): Miniatures => {
  const [pictures, setPictures] = useState<Miniatures>({});

  // A new list has new ids, so nothing of the old one is worth keeping.
  useEffect(() => setPictures({}), [windows]);

  useEffect(() => {
    if (!windows || !wanted) return;
    let over = false;
    void loadMiniatures(
      windows,
      commands.getCaptureWindowMiniature,
      (id, picture) => setPictures((all) => ({ ...all, [id]: picture })),
      () => over,
    );
    return () => {
      over = true;
    };
  }, [windows, wanted]);

  return pictures;
};
