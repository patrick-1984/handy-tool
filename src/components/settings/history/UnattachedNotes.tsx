import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { ChevronRight } from "lucide-react";
import type { VisualNoteSummary } from "@/bindings";
import { VisualNote } from "./VisualNote";

/** Pictures and videos of takes that have no entry in History, for example
 *  because nothing was said. Closed at first: it stands above the recordings. */
export const UnattachedNotes: React.FC<{
  notes: VisualNoteSummary[];
  /** The time of a take, written like that of an entry. */
  when: (unix: number) => string;
}> = ({ notes, when }) => {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  return (
    <section className="card px-4 py-3">
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        aria-expanded={open}
        className="flex w-full items-center gap-1.5 text-start text-[13px] font-semibold text-text cursor-pointer"
      >
        <ChevronRight
          className={`w-3.5 h-3.5 shrink-0 ${open ? "rotate-90" : "rtl:-scale-x-100"}`}
          aria-hidden
        />
        {t("settings.history.visual.unattached.title")}
        <span className="font-normal text-text-secondary tabular-nums">
          {notes.length}
        </span>
      </button>
      {open && (
        <>
          <p className="mt-1 text-[13px] leading-[18px] text-text-secondary">
            {t("settings.history.visual.unattached.description")}
          </p>
          <ul className="mt-2 divide-y divide-border">
            {notes.map((note) => (
              <li key={note.id} className="py-2 last:pb-0">
                <p className="text-[13px] font-semibold">
                  {when(note.started_unix)}
                </p>
                <VisualNote
                  summary={note}
                  deleteQuestion="settings.history.visual.unattached.deleteConfirm"
                />
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  );
};
