import type { VisualItem, VisualNoteSummary } from "@/bindings";

const pad2 = (n: number) => String(n).padStart(2, "0");

/** How far into the take something happened, as a clock reads it: "0:43",
 *  "1:02:03". Not a position in the recording, which leaves pauses out. */
export const intoTake = (ms: number): string => {
  const s = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  return h > 0 ? `${h}:${pad2(m)}:${pad2(s % 60)}` : `${m}:${pad2(s % 60)}`;
};

export const timeOfDay = (unix: number, locale: string): string =>
  new Intl.DateTimeFormat(locale, {
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(unix * 1000));

export const fileSize = (bytes: number, locale: string): string => {
  const [size, unit] =
    bytes >= 1e9
      ? [bytes / 1e9, "gigabyte"]
      : bytes >= 1e6
        ? [bytes / 1e6, "megabyte"]
        : [Math.ceil(bytes / 1e3), "kilobyte"];
  return new Intl.NumberFormat(locale, {
    style: "unit",
    unit,
    maximumFractionDigits: 1,
  }).format(size);
};

/** In the order they were taken. */
export const inOrder = (items: VisualItem[]): VisualItem[] =>
  [...items].sort((a, b) => a.taken_ms - b.taken_ms || a.id - b.id);

/** Which entry shows which note. A note no entry shows is listed without a
 *  recording, so that nothing on the disk is out of the user's sight. */
export const placeNotes = (
  notes: VisualNoteSummary[],
  recordings: string[],
): {
  byRecording: Map<string, VisualNoteSummary>;
  unattached: VisualNoteSummary[];
} => {
  const known = new Set(recordings);
  const byRecording = new Map<string, VisualNoteSummary>();
  const unattached: VisualNoteSummary[] = [];
  for (const note of notes) {
    const { recording } = note;
    if (recording && known.has(recording) && !byRecording.has(recording))
      byRecording.set(recording, note);
    else unattached.push(note);
  }
  return { byRecording, unattached };
};

/** The file name offered for a copy; ":" cannot be in one. */
export const copyName = (
  startedUnix: number,
  item: VisualItem | "video",
): string => {
  const d = new Date(startedUnix * 1000);
  const day = `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
  const take = `handy-${day}-${pad2(d.getHours())}${pad2(d.getMinutes())}`;
  return item === "video"
    ? `${take}-video.mp4`
    : `${take}-picture-${intoTake(item.taken_ms).replace(/:/g, "-")}.png`;
};
