import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  commands,
  type FfmpegStatus,
  type VideoCaptureStatus,
  type VisualStatus,
} from "@/bindings";

/** What Video capture is doing. Used only while it is on: off, Handy does not
 *  even ask. */
export const useVideoCaptureStatus = () => {
  const [support, setSupport] = useState<Pick<
    VideoCaptureStatus,
    "supported" | "reason"
  > | null>(null);
  const [visual, setVisual] = useState<VisualStatus | null>(null);
  const [ffmpeg, setFfmpeg] = useState<FfmpegStatus | null>(null);

  useEffect(() => {
    let gone = false;
    const subscriptions = [
      listen<VisualStatus>("visual-status", (e) => setVisual(e.payload)),
      listen<FfmpegStatus>("ffmpeg-status", (e) => setFfmpeg(e.payload)),
    ];
    // Asked for once, after subscribing: a change in between comes as an event,
    // which is newer than the answer and stays.
    void Promise.all(subscriptions)
      .then(() => commands.getVideoCaptureStatus())
      .then((result) => {
        if (gone) return;
        if (result.status === "error") {
          console.error("No Video capture status:", result.error);
          return;
        }
        const { supported, reason } = result.data;
        setSupport({ supported, reason });
        setVisual((newer) => newer ?? result.data.visual);
        setFfmpeg((newer) => newer ?? result.data.ffmpeg);
      });
    return () => {
      gone = true;
      subscriptions.forEach((s) => void s.then((f) => f()));
    };
  }, []);

  return { support, visual, setVisual, ffmpeg, setFfmpeg };
};
