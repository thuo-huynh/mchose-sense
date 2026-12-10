import { useEffect, useMemo, useState } from "react";
import { MotionConfig } from "motion/react";
import type { Action, Backend, Snapshot } from "./bridge";
import { AppCtx, type Theme } from "./state";
import { Shell } from "./screens/Shell";

const THEME_KEY = "mchose-sense.theme";

function initialTheme(): Theme {
  const q = new URLSearchParams(window.location.search).get("theme");
  const saved = q ?? localStorage.getItem(THEME_KEY);
  return saved === "light" || saved === "dark" ? saved : "system";
}

function useDark(theme: Theme) {
  const query = useMemo(
    () => (typeof window.matchMedia === "function" ? window.matchMedia("(prefers-color-scheme: dark)") : null),
    [],
  );
  const [system, setSystem] = useState(query?.matches ?? true);
  useEffect(() => {
    if (!query) return;
    const on = (e: MediaQueryListEvent) => setSystem(e.matches);
    query.addEventListener("change", on);
    return () => query.removeEventListener("change", on);
  }, [query]);
  return theme === "dark" || (theme === "system" && system);
}

export function App({ backend }: { backend: Backend }) {
  const [s, setS] = useState<Snapshot | null>(null);
  const [theme, setThemeState] = useState<Theme>(initialTheme);

  useEffect(() => {
    const stop = backend.subscribe(setS);
    let timer: ReturnType<typeof setTimeout>;
    const load = () => backend.state().then(setS, () => (timer = setTimeout(load, 200)));
    load();
    return () => {
      stop();
      clearTimeout(timer);
    };
  }, [backend]);

  const dark = useDark(theme);
  useEffect(() => {
    document.documentElement.classList.toggle("dark", dark);
  }, [dark]);

  if (!s) return null;
  const act = (a: Action) => void backend.act(a).catch(() => {});
  const setTheme = (t: Theme) => {
    setThemeState(t);
    localStorage.setItem(THEME_KEY, t);
  };

  return (
    <MotionConfig reducedMotion="user">
      <AppCtx.Provider value={{ s, act, backend, theme, setTheme }}>
        <Shell />
      </AppCtx.Provider>
    </MotionConfig>
  );
}
