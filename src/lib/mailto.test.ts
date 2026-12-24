// @vitest-environment jsdom
import { afterEach, describe, expect, it } from "vitest";
import { mailtoAddress, takeMailtoParam } from "./mailto";

describe("mailtoAddress", () => {
  it("takes the first plain address", () => {
    expect(mailtoAddress("mailto:boss@example.com")).toBe("boss@example.com");
    expect(mailtoAddress("mailto:boss@example.com?subject=Hi%20there")).toBe("boss@example.com");
    expect(mailtoAddress("mailto:a%40b.com")).toBe("a@b.com");
    expect(mailtoAddress("mailto:a@b.com,c@d.com")).toBe("a@b.com");
    expect(mailtoAddress("MAILTO:a@b.com")).toBe("a@b.com");
  });

  it("refuses anything that isn't one plausible address (same cases as links.rs)", () => {
    for (const bad of ["mailto:", "mailto:@x.com", "mailto:x@", "mailto:a@b@c.com", "mailto:a b@c.com",
      "mailto:a%0Ab@c.com", "mailto:%3Cscript%3E@x.com", "mailto:a%3Bb@c.com", "mailto:%E0%A4%A", "https://a@b.com",
      "javascript:alert(1)//@x.com", `mailto:${"a".repeat(320)}@x.com`]) {
      expect(mailtoAddress(bad), bad).toBeNull();
    }
  });
});

describe("takeMailtoParam", () => {
  afterEach(() => window.history.replaceState(null, "", "/"));

  it("returns the address once and removes it from the page address", () => {
    window.history.replaceState(null, "", "/?mailto=" + encodeURIComponent("mailto:a@b.com?subject=x") + "&keep=1#h");
    expect(takeMailtoParam()).toBe("a@b.com");
    expect(window.location.search).toBe("?keep=1");
    expect(window.location.hash).toBe("#h");
    expect(takeMailtoParam()).toBeNull();
  });

  it("removes an invalid value too and returns null", () => {
    window.history.replaceState(null, "", "/?mailto=" + encodeURIComponent("mailto:<x>@y.com"));
    expect(takeMailtoParam()).toBeNull();
    expect(window.location.search).toBe("");
  });

  it("returns null when there is no mailto", () => {
    window.history.replaceState(null, "", "/");
    expect(takeMailtoParam()).toBeNull();
  });
});
