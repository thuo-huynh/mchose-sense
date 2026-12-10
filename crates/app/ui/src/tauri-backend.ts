import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Backend } from "./bridge";

export const tauriBackend: Backend = {
  state: () => invoke("state"),
  act: (action) => invoke("act", { action }),
  subscribe(listener) {
    const stop = listen("state", (e) => listener(e.payload as never));
    return () => void stop.then((f) => f());
  },
  saveProfile: () => invoke("save_profile"),
  openProfile: () => invoke("open_profile"),
  window(command) {
    const w = getCurrentWindow();
    if (command === "minimize") void w.minimize();
    else void w.close();
  },
  dragWindow: () => void getCurrentWindow().startDragging(),
  openSource: () => void invoke("open_source"),
};

export const insideTauri = () => "__TAURI_INTERNALS__" in window;
