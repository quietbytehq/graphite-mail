/** Times offered for "Snooze" and "Send later", and how a time is shown. Times are Unix seconds. */
export type LaterChoice = { label: string; at: number };

const sec = (d: Date) => Math.floor(d.getTime() / 1000);
const dayAt = (base: Date, addDays: number, h: number) => new Date(base.getFullYear(), base.getMonth(), base.getDate() + addDays, h, 0, 0, 0);

export function laterChoices(now = new Date()): LaterChoice[] {
  const out: LaterChoice[] = [];
  // "Later today": three hours from now, rounded up to the next quarter hour, while it is still a sensible hour.
  const later = new Date(now.getTime() + 3 * 3600e3);
  later.setMinutes(Math.ceil(later.getMinutes() / 15) * 15, 0, 0);
  if (later.getDate() === now.getDate() && later.getHours() < 21) out.push({ label: "Later today", at: sec(later) });
  out.push({ label: "Tomorrow morning", at: sec(dayAt(now, 1, 8)) });
  const day = now.getDay(); // 0 Sunday … 6 Saturday
  if (day >= 1 && day <= 4) out.push({ label: "This weekend", at: sec(dayAt(now, 6 - day, 9)) });
  out.push({ label: "Next week", at: sec(dayAt(now, ((8 - day) % 7) || 7, 8)) });
  // On a Sunday, "Tomorrow morning" and "Next week" are the same Monday: keep the first.
  return out.filter((c, i) => out.findIndex((o) => o.at === c.at) === i);
}

/** "Thu 25 Dec, 08:00" (local time). */
export function fmtWhen(at: number): string {
  const d = new Date(at * 1000);
  const day = d.toLocaleDateString(undefined, { weekday: "short", day: "numeric", month: "short" });
  const time = d.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
  return `${day}, ${time}`;
}

/** The value of an `<input type="datetime-local">` as Unix seconds (null when empty or invalid). */
export function fromLocalInput(v: string): number | null {
  const t = new Date(v).getTime();
  return v && Number.isFinite(t) ? Math.floor(t / 1000) : null;
}

/** A time as the value for an `<input type="datetime-local">`. */
export function toLocalInput(at: number): string {
  const d = new Date(at * 1000);
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`;
}
