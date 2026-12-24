import { describe, expect, it } from "vitest";
import { THEMES, hostDark, isChoice, isDark, isDarkFor, resolveTheme } from "./theme";

describe("themes", () => {
  it("offers the six themes", () => {
    expect(THEMES.map((t) => t.label)).toEqual(["White", "Light Grey", "Medium Grey", "Dark Grey", "Black", "Colourful"]);
  });
  it("system follows the desktop", () => {
    expect(resolveTheme("system", true)).toBe("darkgrey");
    expect(resolveTheme("system", false)).toBe("white");
    expect(resolveTheme("colourful", true)).toBe("colourful");
  });
  it("knows which themes are dark", () => {
    expect(isDark("black") && isDark("darkgrey")).toBe(true);
    expect(isDark("colourful") || isDark("white")).toBe(false);
  });
  it("rejects old or unknown values", () => {
    expect(isChoice("dark")).toBe(false);
    expect(isChoice("system") && isChoice("lightgrey")).toBe(true);
  });
});

describe("host theme (suite style)", () => {
  const host = (theme: object) => ({ RendererProcessVariable: { theme } });
  it("reads the host's light or dark theme", () => {
    expect(hostDark(host({ id: "theme-dark" }))).toBe(true);
    expect(hostDark(host({ id: "theme-contrast-dark" }))).toBe(true);
    expect(hostDark(host({ id: "theme-night" }))).toBe(true);
    expect(hostDark(host({ id: "theme-light" }))).toBe(false);
    expect(hostDark(host({ id: "theme-classic-light" }))).toBe(false);
  });
  it("follows the system when the host does", () => {
    expect(hostDark(host({ id: "theme-system", system: "dark" }))).toBe(true);
    expect(hostDark(host({ id: "theme-system", system: "light" }))).toBe(false);
  });
  it("prefers an explicit type", () => {
    expect(hostDark(host({ id: "theme-custom", type: "dark" }))).toBe(true);
  });
  it("is null without a host", () => {
    expect(hostDark({})).toBeNull();
    expect(hostDark(undefined)).toBeNull();
  });
  it("normal builds are not in the suite style", () => {
    expect(isDarkFor("white", true)).toBe(false);
    expect(isDarkFor("system", true)).toBe(true);
  });
});
