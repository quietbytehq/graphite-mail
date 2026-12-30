/** Colour themes: the workspace look in Dark (the default) or Light. "system" follows the desktop's light/dark setting. */
export const THEMES = [
  { id: "dark", label: "Dark", dark: true },
  { id: "light", label: "Light", dark: false },
] as const;
export type ThemeId = (typeof THEMES)[number]["id"];
export type ThemeChoice = ThemeId | "system";

/** What a new install shows. */
export const DEFAULT_THEME: ThemeChoice = "dark";

/** The six themes of 1.8 to 1.12, mapped to the nearest of the two. */
const OLD_THEMES: Record<string, ThemeId> = {
  white: "light", lightgrey: "light", mediumgrey: "light", colourful: "light", darkgrey: "dark", black: "dark",
};

export const isChoice = (t: unknown): t is ThemeChoice => t === "system" || THEMES.some((x) => x.id === t);

/** A saved value as a theme choice: today's values as they are, older theme names mapped, anything else null. */
export const toChoice = (t: unknown): ThemeChoice | null =>
  isChoice(t) ? t : typeof t === "string" && t in OLD_THEMES ? OLD_THEMES[t] : null;

/** The theme actually shown for a choice. */
export const resolveTheme = (choice: ThemeChoice, systemDark: boolean): ThemeId =>
  choice === "system" ? (systemDark ? "dark" : "light") : choice;

export const isDark = (t: ThemeId) => THEMES.find((x) => x.id === t)!.dark;

/** Light or dark theme of the host app when the page runs inside the ONLYOFFICE-based desktop editors (QuietByte
 *  Office gives every page window.RendererProcessVariable.theme); null outside such a host. */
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

/** Running inside a host app that has its own light/dark theme. */
export const inHost = () => hostDark() !== null;

/** "Match system": the host app's theme inside a host, otherwise the desktop's setting. */
export const systemDark = () => {
  const h = hostDark();
  if (h !== null) return h;
  try { return matchMedia("(prefers-color-scheme: dark)").matches; } catch { return false; }
};

/** Label of the "system" choice: inside a host it follows the host app. */
export const systemLabel = () => (inHost() ? "Match the office suite" : "Match system");

let firstStartInHost = false;
/** True on the first start inside a host (nothing chosen yet): the host's theme is used and saved as the choice. */
export const isFirstStartInHost = () => firstStartInHost;

/** Puts a theme on the page (and remembers it locally, so the next start shows it before settings load). */
export function applyTheme(choice: ThemeChoice) {
  const t = resolveTheme(choice, systemDark());
  document.documentElement.dataset.theme = t;
  document.documentElement.dataset.mode = isDark(t) ? "dark" : "light";
  try { localStorage.setItem("themeChoice", choice); } catch { /* ignore */ }
  return t;
}

export function cachedChoice(): ThemeChoice {
  try {
    const saved = localStorage.getItem("themeChoice");
    const c = toChoice(saved);
    if (c) return c;
    if (saved === null && inHost()) { firstStartInHost = true; return "system"; }
  } catch { /* ignore */ }
  return DEFAULT_THEME;
}
