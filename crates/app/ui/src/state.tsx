import { createContext, useContext } from "react";
import type { Action, Backend, Snapshot } from "./bridge";

export type Theme = "system" | "light" | "dark";

export type Ctx = {
  s: Snapshot;
  act(a: Action): void;
  backend: Backend;
  theme: Theme;
  setTheme(t: Theme): void;
};

export const AppCtx = createContext<Ctx | null>(null);

export function useApp(): Ctx {
  const c = useContext(AppCtx);
  if (!c) throw new Error("useApp outside <App>");
  return c;
}
