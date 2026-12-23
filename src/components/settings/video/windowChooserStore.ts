import { create } from "zustand";
import { commands } from "@/bindings";

/** The window chooser is one dialog for the whole app: General opens it, and so
 *  does a pin during a take that has no window yet, whatever page is open. */
export const useWindowChooser = create<{
  open: boolean;
  /** For a pin only: how Handy's window stood before it came to the front for
   *  this. When the chooser closes, the window the user works in comes back. */
  stood: string | null;
  show: () => void;
  showForPin: (stood: string) => void;
  hide: () => void;
}>()((set, get) => ({
  open: false,
  stood: null,
  show: () => set({ open: true, stood: null }),
  // A second press while it is open: how the window stood before the first counts.
  showForPin: (stood) => set((s) => (s.open ? s : { open: true, stood })),
  hide: () => {
    const { stood } = get();
    set({ open: false, stood: null });
    if (stood !== null)
      commands
        .leaveWindowChooser(stood)
        .catch((e) => console.error("Handy's window stays in front:", e));
  },
}));
