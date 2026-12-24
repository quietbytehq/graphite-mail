import { describe, expect, it } from "vitest";
import { suiteApp } from "./suite";

describe("sister apps", () => {
  it("picks the QuietByte Office app by file type", () => {
    expect(suiteApp("Term 2 timetable.DOCX")?.name).toBe("Write");
    expect(suiteApp("budget.xlsx")?.name).toBe("Ledger");
    expect(suiteApp("marks.csv")?.name).toBe("Ledger");
    expect(suiteApp("talk.pptx")?.name).toBe("Deck");
    expect(suiteApp("scan.pdf")).toEqual({ name: "Proof", colour: "#C9473B" });
    expect(suiteApp("photo.jpg")).toBeNull();
    expect(suiteApp("README")).toBeNull();
  });
});
