// @vitest-environment jsdom
import { render } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

const current = vi.hoisted(() => ({ win: null as null | object }));
vi.mock("./lib/bridge", () => ({ getCurrentWindow: () => current.win }));

import { TrafficLights } from "./WindowControls";

describe("TrafficLights", () => {
  it("renders window buttons when a native window exists", () => {
    current.win = { minimize() {}, toggleMaximize() {}, close() {} };
    const { container } = render(<TrafficLights />);
    expect(container.querySelectorAll(".traffic span")).toHaveLength(3);
  });

  it("renders nothing without a native window (Graphite Core / embedded)", () => {
    current.win = null;
    const { container } = render(<TrafficLights />);
    expect(container.querySelector(".traffic")).toBeNull();
  });
});
