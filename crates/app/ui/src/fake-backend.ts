// A mouse that lives in the browser: for `npm run dev` previews and the tests.
import type { Action, Backend, Settings, Snapshot } from "./bridge";

export function defaultSettings(): Settings {
  return {
    buttons: { left: { type: "left_click" }, right: { type: "right_click" }, middle: { type: "middle_click" }, forward: { type: "forward" }, back: { type: "back" } },
    dpi_stages: [400, 800, 1600, 3200, 6400],
    active_stage: 1,
    polling_hz: 1000,
    lod: "mm1",
    debounce_ms: 4,
    motion_sync: true,
    angle_snapping: false,
    ripple_control: false,
    sleep_secs: 60,
    dpi_over_bluetooth: false,
  };
}

export function demoSnapshot(): Snapshot {
  return {
    connected: false,
    status: "idle",
    statusDetail: null,
    model: {
      name: "A5 V2 Ultra", image: "a5-v2-ultra.png", buttons: ["left", "right", "middle", "forward", "back"],
      dpiMin: 50, dpiMax: 30000, dpiStep: 50, maxDpiStages: 5, pollingRates: [500, 1000, 2000, 4000, 8000], maxDebounceMs: 20,
    },
    settings: defaultSettings(),
  };
}

export function fakeBackend(start: Snapshot): Backend & { acted: Action[] } {
  let s = structuredClone(start);
  const listeners = new Set<(s: Snapshot) => void>();
  const send = () => listeners.forEach((l) => l(structuredClone(s)));
  let timer: ReturnType<typeof setTimeout> | undefined;
  const acted: Action[] = [];
  return {
    acted,
    state: async () => structuredClone(s),
    async act(a) {
      acted.push(a);
      const t = s.settings;
      switch (a.type) {
        case "assignButton": t.buttons[a.button] = a.action; break;
        case "dpiStage": t.dpi_stages[a.stage] = a.dpi; break;
        case "activeStage": t.active_stage = a.stage; break;
        case "pollingRate": t.polling_hz = a.hz; break;
        case "debounce": t.debounce_ms = a.ms; break;
        case "lod": t.lod = a.lod; break;
        case "sensorFlag": t[a.flag] = a.on; break;
        case "sleep": t.sleep_secs = a.secs; break;
        case "dpiOverBluetooth": t.dpi_over_bluetooth = a.on; break;
        case "restoreDefaults": s.settings = defaultSettings(); break;
      }
      // Like the app: wait for a quiet moment, then try to write (the protocol is not captured yet).
      s.status = "pending";
      send();
      clearTimeout(timer);
      timer = setTimeout(() => { s.status = "notCaptured"; send(); }, 300);
    },
    subscribe(l) { listeners.add(l); return () => listeners.delete(l); },
    saveProfile: async () => null,
    openProfile: async () => false,
    window() {},
    dragWindow() {},
    openSource() {},
  };
}
