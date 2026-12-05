//! Three-state theme controller (system / light / dark) synced with
//! <meta name="color-scheme">, data-theme on <html>, and localStorage.

export type ThemeMode = "system" | "light" | "dark";

const KEY = "color-scheme";

export function readTheme(): ThemeMode {
  try {
    const v = localStorage.getItem(KEY);
    if (v === "light" || v === "dark") return v;
  } catch {
    // Ignore storage errors.
  }
  return "system";
}

export function applyTheme(mode: ThemeMode): void {
  const meta = document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]');
  const root = document.documentElement;
  if (mode === "system") {
    if (meta) meta.content = "light dark";
    root.removeAttribute("data-theme");
    try {
      localStorage.removeItem(KEY);
    } catch {}
  } else {
    if (meta) meta.content = mode;
    root.setAttribute("data-theme", mode);
    try {
      localStorage.setItem(KEY, mode);
    } catch {}
  }
}

export function nextTheme(current: ThemeMode): ThemeMode {
  if (current === "system") return "light";
  if (current === "light") return "dark";
  return "system";
}

export const THEME_LABELS: Record<ThemeMode, string> = {
  system: "Thème : Système",
  light: "Thème : Clair",
  dark: "Thème : Sombre",
};
