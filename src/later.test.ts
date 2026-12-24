import { describe, expect, it } from "vitest";
import { fromLocalInput, laterChoices, toLocalInput } from "./later";

const at = (y: number, m: number, d: number, h: number, min = 0) => new Date(y, m - 1, d, h, min);
const when = (c: { at: number }) => new Date(c.at * 1000);

describe("later choices", () => {
  it("on a weekday morning offers later today, tomorrow, the weekend and next week", () => {
    const c = laterChoices(at(2026, 12, 24, 9, 10)); // Thursday
    expect(c.map((x) => x.label)).toEqual(["Later today", "Tomorrow morning", "This weekend", "Next week"]);
    expect(when(c[0])).toEqual(at(2026, 12, 24, 12, 15));
    expect(when(c[1])).toEqual(at(2026, 12, 25, 8));
    expect(when(c[2])).toEqual(at(2026, 12, 26, 9)); // Saturday
    expect(when(c[3])).toEqual(at(2026, 12, 28, 8)); // Monday
  });
  it("leaves out later today in the evening, and the weekend from Friday", () => {
    const c = laterChoices(at(2026, 12, 25, 19, 0)); // Friday evening
    expect(c.map((x) => x.label)).toEqual(["Tomorrow morning", "Next week"]);
  });
  it("on a Sunday doesn't offer the same Monday twice", () => {
    const c = laterChoices(at(2026, 12, 27, 10, 0));
    expect(c.map((x) => x.label)).toEqual(["Later today", "Tomorrow morning"]);
    expect(when(c[1])).toEqual(at(2026, 12, 28, 8));
  });
  it("reads and writes the date-and-time box", () => {
    const t = Math.floor(at(2026, 12, 31, 17, 45).getTime() / 1000);
    expect(toLocalInput(t)).toBe("2026-12-31T17:45");
    expect(fromLocalInput("2026-12-31T17:45")).toBe(t);
    expect(fromLocalInput("")).toBeNull();
  });
});
