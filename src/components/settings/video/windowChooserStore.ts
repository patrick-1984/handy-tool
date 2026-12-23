import { create } from "zustand";

/** The window chooser is one dialog for the whole app: General opens it, and so
 *  does a pin during a take that has no window yet, whatever page is open. */
export const useWindowChooser = create<{
  open: boolean;
  show: () => void;
  hide: () => void;
}>()((set) => ({
  open: false,
  show: () => set({ open: true }),
  hide: () => set({ open: false }),
}));
