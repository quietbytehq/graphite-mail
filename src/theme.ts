import { SUITE } from "./lib/brand";

/** Colour themes. "system" follows the desktop's light/dark setting. */
export const THEMES = [
  { id: "white", label: "White", dark: false },
  { id: "lightgrey", label: "Light Grey", dark: false },
  { id: "mediumgrey", label: "Medium Grey", dark: false },
  { id: "darkgrey", label: "Dark Grey", dark: true },
  { id: "black", label: "Black", dark: true },
  { id: "colourful", label: "Colourful", dark: false },
] as const;
export type ThemeId = (typeof THEMES)[number]["id"];
export type ThemeChoice = ThemeId | "system";

export const isChoice = (t: unknown): t is ThemeChoice => t === "system" || THEMES.some((x) => x.id === t);

/** The theme actually shown for a choice. */
export const resolveTheme = (choice: ThemeChoice, systemDark: boolean): ThemeId =>
  choice === "system" ? (systemDark ? "darkgrey" : "white") : choice;

export const isDark = (t: ThemeId) => THEMES.find((x) => x.id === t)!.dark;

const systemDark = () => { try { return matchMedia("(prefers-color-scheme: dark)").matches; } catch { return false; } };

/** Light or dark theme of the host app, when running inside the ONLYOFFICE-based desktop editors
 *  (they give every page window.RendererProcessVariable.theme); null when there is no such host. */
export function hostDark(w: unknown = typeof window === "undefined" ? undefined : window): boolean | null {
  try {
    const t = (w as { RendererProcessVariable?: { theme?: { id?: string; type?: string; system?: string } } })?.RendererProcessVariable?.theme;
    if (!t) return null;
    if (t.type === "dark" || t.type === "light") return t.type === "dark";
    const id = String(t.id ?? "");
    if (id === "theme-system") return t.system === "dark";
    return /dark|night/.test(id);
  } catch { return null; }
}

/** Whether the page is dark for a choice. In the suite style the host's theme decides. */
export function isDarkFor(choice: ThemeChoice, sysDark: boolean): boolean {
  return SUITE ? (hostDark() ?? sysDark) : isDark(resolveTheme(choice, sysDark));
}

/** Puts a theme on the page (and remembers it locally, so the next start shows it before settings load).
 *  In the suite style the flat suite look is used and its light/dark follows the host app. */
export function applyTheme(choice: ThemeChoice) {
  const root = document.documentElement;
  const t = SUITE ? (isDarkFor("system", systemDark()) ? "darkgrey" : "white") : resolveTheme(choice, systemDark());
  root.dataset.theme = t;
  root.dataset.mode = isDark(t) ? "dark" : "light";
  if (SUITE) root.dataset.style = "suite";
  try { localStorage.setItem("themeChoice", choice); } catch { /* ignore */ }
  return t;
}

/** Suite style: check the host's theme again when the window comes back, so a theme change shows up. */
export function followHostTheme() {
  if (!SUITE) return;
  const again = () => applyTheme(cachedChoice());
  window.addEventListener("focus", again);
  document.addEventListener("visibilitychange", () => { if (!document.hidden) again(); });
  try { matchMedia("(prefers-color-scheme: dark)").addEventListener("change", again); } catch { /* ignore */ }
}

export function cachedChoice(): ThemeChoice {
  try { const c = localStorage.getItem("themeChoice"); if (isChoice(c)) return c; } catch { /* ignore */ }
  return "system";
}
