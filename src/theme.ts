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

const systemDark = () => { try { return matchMedia("(prefers-color-scheme: dark)").matches; } catch { return false; } };

/** Puts a theme on the page (and remembers it locally, so the next start shows it before settings load). */
export function applyTheme(choice: ThemeChoice) {
  const t = resolveTheme(choice, systemDark());
  document.documentElement.dataset.theme = t;
  document.documentElement.dataset.mode = isDark(t) ? "dark" : "light";
  try { localStorage.setItem("themeChoice", choice); } catch { /* ignore */ }
  return t;
}

export function cachedChoice(): ThemeChoice {
  try { const c = toChoice(localStorage.getItem("themeChoice")); if (c) return c; } catch { /* ignore */ }
  return DEFAULT_THEME;
}
