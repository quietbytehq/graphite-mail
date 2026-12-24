import { describe, expect, it } from "vitest";
import { DEFAULT_THEME, THEMES, isChoice, isDark, resolveTheme, toChoice } from "./theme";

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
