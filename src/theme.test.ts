// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { DEFAULT_THEME, THEMES, cachedChoice, hostDark, isChoice, isDark, isFirstStartInHost, resolveTheme, systemDark, systemLabel, toChoice } from "./theme";

describe("themes", () => {
  it("offers Dark and Light, and a new install starts in Dark", () => {
    expect(THEMES.map((t) => t.label)).toEqual(["Dark", "Light"]);
    expect(DEFAULT_THEME).toBe("dark");
  });
  it("system follows the desktop", () => {
    expect(resolveTheme("system", true)).toBe("dark");
    expect(resolveTheme("system", false)).toBe("light");
    expect(resolveTheme("light", true)).toBe("light");
  });
  it("knows which themes are dark", () => {
    expect(isDark("dark")).toBe(true);
    expect(isDark("light")).toBe(false);
  });
  it("maps the six older themes to the nearest of the two", () => {
    expect(["white", "lightgrey", "mediumgrey", "colourful"].map(toChoice)).toEqual(["light", "light", "light", "light"]);
    expect(["darkgrey", "black"].map(toChoice)).toEqual(["dark", "dark"]);
    expect(toChoice("system")).toBe("system");
  });
  it("rejects unknown values", () => {
    expect(toChoice("neon")).toBeNull();
    expect(toChoice(undefined)).toBeNull();
    expect(isChoice("white")).toBe(false);
    expect(isChoice("system") && isChoice("dark")).toBe(true);
  });
});

describe("host app theme (inside QuietByte Office)", () => {
  const host = (theme: object) => ({ RendererProcessVariable: { theme } });
  it("reads the host's light or dark theme", () => {
    expect(hostDark(host({ id: "theme-dark" }))).toBe(true);
    expect(hostDark(host({ id: "theme-contrast-dark" }))).toBe(true);
    expect(hostDark(host({ id: "theme-night" }))).toBe(true);
    expect(hostDark(host({ id: "theme-light" }))).toBe(false);
    expect(hostDark(host({ id: "theme-classic-light" }))).toBe(false);
  });
  it("follows the desktop when the host does, and prefers an explicit type", () => {
    expect(hostDark(host({ id: "theme-system", system: "dark" }))).toBe(true);
    expect(hostDark(host({ id: "theme-system", system: "light" }))).toBe(false);
    expect(hostDark(host({ id: "theme-custom", type: "dark" }))).toBe(true);
  });
  it("is null outside a host", () => {
    expect(hostDark({})).toBeNull();
    expect(hostDark(undefined)).toBeNull();
  });
  it("Match system follows the host inside it", () => {
    (window as unknown as { RendererProcessVariable?: object }).RendererProcessVariable = { theme: { id: "theme-dark" } };
    try {
      expect(systemDark()).toBe(true);
      expect(systemLabel()).toBe("Match the office suite");
    } finally {
      delete (window as unknown as { RendererProcessVariable?: object }).RendererProcessVariable;
    }
    expect(systemLabel()).toBe("Match system");
  });
  it("the first start inside a host follows the host; a saved choice still wins", () => {
    (window as unknown as { RendererProcessVariable?: object }).RendererProcessVariable = { theme: { id: "theme-light" } };
    try {
      localStorage.removeItem("themeChoice");
      expect(cachedChoice()).toBe("system");
      expect(isFirstStartInHost()).toBe(true);
      localStorage.setItem("themeChoice", "dark");
      expect(cachedChoice()).toBe("dark");
    } finally {
      delete (window as unknown as { RendererProcessVariable?: object }).RendererProcessVariable;
      localStorage.removeItem("themeChoice");
    }
  });
});
