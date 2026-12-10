import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import { App } from "./App";
import { insideTauri, tauriBackend } from "./tauri-backend";
import { demoSnapshot, fakeBackend } from "./fake-backend";

// In the app window the real backend answers; in a plain browser (`npm run dev`) a demo mouse does.
const backend = insideTauri() ? tauriBackend : fakeBackend(demoSnapshot());

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App backend={backend} />
  </StrictMode>,
);
