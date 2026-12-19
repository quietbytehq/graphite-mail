import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen as tauriListen, type EventCallback, type EventName } from "@tauri-apps/api/event";
import { getCurrentWindow as tauriGetCurrentWindow } from "@tauri-apps/api/window";
import { ask as tauriAsk, open as tauriOpen, save as tauriSave } from "@tauri-apps/plugin-dialog";
import type { OpenDialogOptions, OpenDialogReturn } from "@tauri-apps/plugin-dialog";

const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
const bootstrap = typeof window !== "undefined" && !inTauri ? bootstrapCookie() : undefined;
// The page may finish loading before anything invokes a command. Callers still receive bootstrap errors.
void bootstrap?.catch(() => {});

async function bootstrapCookie(): Promise<void> {
  const response = await fetch("/token-bootstrap", { credentials: "same-origin", cache: "no-store" });
  if (!response.ok) throw `Graphite Core authentication failed (HTTP ${response.status})`;
}

async function post<T>(path: string, args: unknown): Promise<T> {
  await bootstrap;
  const response = await fetch(path, {
    method: "POST",
    credentials: "same-origin",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(args),
  });
  if (response.ok) return response.json() as Promise<T>;

  const body = await response.json().catch(() => null);
  throw typeof body?.error === "string" ? body.error : `Graphite Core request failed (HTTP ${response.status})`;
}

export const invoke: typeof tauriInvoke = inTauri ? tauriInvoke : <T>(command: string, args = {}) => {
  const result = post<T>(`/cmd/${encodeURIComponent(command)}`, args);
  // The global error handler reports through log_js. A failed report must not trigger the same handler.
  if (command === "log_js") void result.catch(() => {});
  return result;
};

let source: EventSource | undefined;
let nextListenerId = 0;
let activeListeners = 0;

export const listen: typeof tauriListen = inTauri ? tauriListen : async <T>(
  event: EventName,
  handler: EventCallback<T>,
) => {
  await bootstrap;
  const stream = source ??= new EventSource("/events");
  const id = nextListenerId++;
  const onMessage = (message: MessageEvent<string>) => {
    let payload: T;
    try {
      payload = JSON.parse(message.data) as T;
    } catch {
      return;
    }
    handler({ event, id, payload });
  };
  stream.addEventListener(event, onMessage);
  activeListeners++;

  let listening = true;
  return () => {
    if (!listening) return;
    listening = false;
    stream.removeEventListener(event, onMessage);
    if (--activeListeners === 0) {
      stream.close();
      source = undefined;
    }
  };
};

export const open: typeof tauriOpen = inTauri ? tauriOpen : <T extends OpenDialogOptions>(options?: T) =>
  post<OpenDialogReturn<T>>("/dialog/open", options ?? {});

export const save: typeof tauriSave = inTauri ? tauriSave : (options) =>
  post<string | null>("/dialog/save", options ?? {});

export const ask: typeof tauriAsk = inTauri ? tauriAsk : async (message) => window.confirm(message);

export const getCurrentWindow = inTauri ? tauriGetCurrentWindow : () => null;
