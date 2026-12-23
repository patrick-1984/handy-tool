import { listen } from "@tauri-apps/api/event";
import { create } from "zustand";
import { commands } from "@/bindings";

/**
 * Pictures that are being described. A description takes up to minutes, so this
 * is kept here and not in the entry: it is still there after the entry, or the
 * whole page, was closed and opened again.
 */
export interface DescribeState {
  /** By `jobKey`. Without an error it is being worked on. */
  jobs: Record<string, { error: string | null }>;
  /** Descriptions stored since the start, by take: an open one reads again. */
  done: Record<string, number>;
}

/** The backend's "visual-description" event. */
interface DescriptionUpdate {
  note: string;
  item: number;
  state: string;
  error?: string | null;
}

export const jobKey = (note: string, item: number) => `${note}/${item}`;

const without = (jobs: DescribeState["jobs"], key: string) => {
  const { [key]: _gone, ...rest } = jobs;
  return rest;
};

export const afterUpdate = (
  state: DescribeState,
  { note, item, state: outcome, error }: DescriptionUpdate,
): DescribeState => {
  const key = jobKey(note, item);
  if (outcome === "done")
    return {
      jobs: without(state.jobs, key),
      done: { ...state.done, [note]: (state.done[note] ?? 0) + 1 },
    };
  if (outcome === "failed")
    return {
      ...state,
      jobs: { ...state.jobs, [key]: { error: error || "unknown" } },
    };
  // "running": known since the click. After a stop it would come too late.
  return state;
};

export const useDescribeJobs = create<DescribeState>()(() => ({
  jobs: {},
  done: {},
}));

/** Listens from the first description on, for as long as the window lives. */
let listening: Promise<unknown> | null = null;

export const startDescribing = async (note: string, item: number) => {
  const { setState } = useDescribeJobs;
  setState((s) => ({
    jobs: { ...s.jobs, [jobKey(note, item)]: { error: null } },
  }));
  let error: string | null = null;
  try {
    listening ??= listen<DescriptionUpdate>("visual-description", (e) =>
      setState((s) => afterUpdate(s, e.payload)),
    );
    await listening;
    const result = await commands.describeVisualItem(note, item);
    if (result.status === "error") error = result.error;
  } catch (e) {
    console.error("Describing a picture could not start:", e);
    error = "unknown";
  }
  if (error)
    setState((s) => afterUpdate(s, { note, item, state: "failed", error }));
};

/** One that is stopped says nothing more, so it is forgotten here. */
export const stopDescribing = (note: string, item: number) => {
  void commands.cancelVisualDescription(note, item);
  useDescribeJobs.setState((s) => ({
    jobs: without(s.jobs, jobKey(note, item)),
  }));
};
