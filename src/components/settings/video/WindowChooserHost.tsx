import React, { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import { useWindowChooser } from "./windowChooserStore";
import { WindowChooserDialog } from "./WindowChooserDialog";

/** Shows the window chooser over any page. The backend asks for it when a
 *  picture is to be taken and no window was chosen. */
export const WindowChooserHost: React.FC = () => {
  const { open, show, hide } = useWindowChooser();

  useEffect(() => {
    const unlisten = listen("visual-choose-window", show);
    return () => {
      void unlisten.then((f) => f());
    };
  }, [show]);

  return open ? <WindowChooserDialog onClose={hide} /> : null;
};
