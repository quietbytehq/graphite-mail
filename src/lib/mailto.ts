/**
 * Email links handed to Graphite Mail by a host app (QuietByte Office opens the Mail page as
 * `/?mailto=<mailto URL>`). Only the address is used, and only if it is one plausible address;
 * the same rules as `mailto_address` in src-tauri/src/links.rs.
 */

/** The address of a mailto URL ("mailto:a@b.c?subject=x" → "a@b.c"), or null if it isn't one plausible address. */
export function mailtoAddress(raw: string): string | null {
  if (!/^mailto:/i.test(raw)) return null;
  const first = raw.slice("mailto:".length).split("?")[0].split(",")[0];
  let addr: string;
  try {
    addr = decodeURIComponent(first);
  } catch {
    return null;
  }
  const ok =
    addr.length > 0 &&
    addr.length <= 320 &&
    addr.split("@").length === 2 &&
    !addr.startsWith("@") &&
    !addr.endsWith("@") &&
    // No control characters, whitespace or quoting/markup characters.
    !/[\u0000-\u001f\u007f-\u009f\s<>"'\\;]/u.test(addr);
  return ok ? addr : null;
}

/**
 * Reads `?mailto=` from the page address once, removes it (so a reload doesn't start the message again)
 * and returns the address, or null when there is none or it isn't valid.
 */
export function takeMailtoParam(loc: Location = window.location, hist: History = window.history): string | null {
  const params = new URLSearchParams(loc.search);
  const raw = params.get("mailto");
  if (raw === null) return null;
  params.delete("mailto");
  const rest = params.toString();
  hist.replaceState(hist.state, "", loc.pathname + (rest ? `?${rest}` : "") + loc.hash);
  return mailtoAddress(raw);
}
