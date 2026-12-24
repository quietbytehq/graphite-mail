/** QuietByte Office apps that open attachments (same choice as the backend's suite.rs), with their colours. */
export type SuiteApp = { name: "Write" | "Ledger" | "Deck" | "Proof"; colour: string };

const BY_EXT: Record<string, SuiteApp["name"]> = {
  docx: "Write", doc: "Write", docm: "Write", dotx: "Write", dot: "Write", odt: "Write", ott: "Write", rtf: "Write",
  xlsx: "Ledger", xls: "Ledger", xlsm: "Ledger", xltx: "Ledger", xlt: "Ledger", ods: "Ledger", ots: "Ledger", csv: "Ledger",
  pptx: "Deck", ppt: "Deck", pptm: "Deck", potx: "Deck", pot: "Deck", ppsx: "Deck", pps: "Deck", odp: "Deck", otp: "Deck",
  pdf: "Proof",
};
const COLOUR: Record<SuiteApp["name"], string> = { Write: "#2F6FD6", Ledger: "#1E8C74", Deck: "#E8803A", Proof: "#C9473B" };

export function suiteApp(fileName: string): SuiteApp | null {
  const ext = fileName.includes(".") ? fileName.split(".").pop()!.toLowerCase() : "";
  const name = BY_EXT[ext];
  return name ? { name, colour: COLOUR[name] } : null;
}
