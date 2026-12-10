// The shapes the Rust side sends (`bridge.rs`) and the actions it accepts.
// Keep in step with crates/app/src/bridge.rs.

export type ButtonId = "left" | "right" | "middle" | "forward" | "back";
export type KeyCombo = { ctrl: boolean; shift: boolean; alt: boolean; meta: boolean; key: string };
export type ButtonAction =
  | { type: "left_click" | "right_click" | "middle_click" | "forward" | "back" | "scroll_up" | "scroll_down"
      | "dpi_up" | "dpi_down" | "dpi_cycle" | "dpi_sniper" | "play_pause" | "mute" | "volume_up"
      | "volume_down" | "next_track" | "prev_track" | "disabled" }
  | { type: "key"; combo: KeyCombo };
export type Lod = "mm07" | "mm1" | "mm2";
export type SensorFlag = "motion_sync" | "angle_snapping" | "ripple_control";

export type Settings = {
  buttons: Partial<Record<ButtonId, ButtonAction>>;
  dpi_stages: number[];
  active_stage: number;
  polling_hz: number;
  lod: Lod;
  debounce_ms: number;
  motion_sync: boolean;
  angle_snapping: boolean;
  ripple_control: boolean;
  sleep_secs: number;
  dpi_over_bluetooth: boolean;
};

export type Model = {
  name: string;
  image: string;
  buttons: ButtonId[];
  dpiMin: number;
  dpiMax: number;
  dpiStep: number;
  maxDpiStages: number;
  pollingRates: number[];
  maxDebounceMs: number;
};

export type Status = "idle" | "pending" | "saved" | "notCaptured" | "noPermission" | "failed";

export type Snapshot = {
  connected: boolean;
  status: Status;
  statusDetail: string | null;
  model: Model;
  settings: Settings;
};

export type Action =
  | { type: "assignButton"; button: ButtonId; action: ButtonAction }
  | { type: "dpiStage"; stage: number; dpi: number }
  | { type: "activeStage"; stage: number }
  | { type: "pollingRate"; hz: number }
  | { type: "debounce"; ms: number }
  | { type: "lod"; lod: Lod }
  | { type: "sensorFlag"; flag: SensorFlag; on: boolean }
  | { type: "sleep"; secs: number }
  | { type: "dpiOverBluetooth"; on: boolean }
  | { type: "restoreDefaults" };

/** Everything the UI needs from the app. The Tauri build and the browser preview provide one each. */
export interface Backend {
  state(): Promise<Snapshot>;
  act(action: Action): Promise<void>;
  /** Calls `listener` with every new snapshot; returns a function that stops listening. */
  subscribe(listener: (s: Snapshot) => void): () => void;
  /** Saves the settings to a file the user picks: its path, or null if cancelled. */
  saveProfile(): Promise<string | null>;
  /** Loads settings from a file the user picks: false if cancelled. */
  openProfile(): Promise<boolean>;
  window(command: "minimize" | "close"): void;
  dragWindow(): void;
  openSource(): void;
}
