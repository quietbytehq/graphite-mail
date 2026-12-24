import { afterEach, describe, expect, it, vi } from "vitest";

describe("brand", () => {
  afterEach(() => { vi.unstubAllEnvs(); vi.resetModules(); });

  it("is Graphite Mail by default", async () => {
    vi.stubEnv("VITE_APP_NAME", "");
    vi.stubEnv("VITE_APP_LOGO", "");
    const b = await import("./brand");
    expect(b.APP_NAME).toBe("Graphite Mail");
    expect(b.APP_LOGO).toBe("/logo.png");
  });

  it("can be rebranded at build time by a host app", async () => {
    vi.stubEnv("VITE_APP_NAME", "QuietByte Post");
    vi.stubEnv("VITE_APP_LOGO", "/quietbyte-post.svg");
    const b = await import("./brand");
    expect(b.APP_NAME).toBe("QuietByte Post");
    expect(b.APP_LOGO).toBe("/quietbyte-post.svg");
  });

  it("uses the normal look unless built for a suite", async () => {
    vi.stubEnv("VITE_APP_STYLE", "");
    expect((await import("./brand")).SUITE).toBe(false);
    vi.resetModules();
    vi.stubEnv("VITE_APP_STYLE", "suite");
    expect((await import("./brand")).SUITE).toBe(true);
  });
});
