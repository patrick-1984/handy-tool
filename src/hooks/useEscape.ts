import { useEffect, useRef } from "react";
import { listen } from "@tauri-apps/api/event";
import { commands } from "@/bindings";

/** What closes each open dialog; the one on top is the last. */
const dialogs: (() => void)[] = [];
const closeTop = () => dialogs[dialogs.length - 1]?.();

/** One message after the other, so the last one always holds. */
let told: Promise<unknown> | null = null;
const tellBackend = () => {
  if (!told) {
    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape") closeTop();
    });
    told = listen("dialog-escape", closeTop);
  }
  told = told
    .then(() => commands.setDialogOpen(dialogs.length > 0))
    .catch((e) => console.error("Escape may cancel the take:", e));
};

/**
 * Escape for a dialog of the main window; of several only the one on top gets it.
 * During a take Escape can be Handy's Cancel shortcut, and then the key never
 * reaches the page. So the backend knows that a dialog is open and passes the key
 * on instead of ending the take.
 */
export const useEscape = (onEscape: () => void) => {
  const latest = useRef(onEscape);
  latest.current = onEscape;
  useEffect(() => {
    const close = () => latest.current();
    dialogs.push(close);
    tellBackend();
    return () => {
      dialogs.splice(dialogs.indexOf(close), 1);
      tellBackend();
    };
  }, []);
};
