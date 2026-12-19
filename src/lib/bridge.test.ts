// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const native = vi.hoisted(() => ({
  invoke: vi.fn(),
  listen: vi.fn(),
  getCurrentWindow: vi.fn(),
  open: vi.fn(),
  save: vi.fn(),
  ask: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: native.invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: native.listen }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: native.getCurrentWindow }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: native.open, save: native.save, ask: native.ask }));

class MockEventSource extends EventTarget {
  static streams: MockEventSource[] = [];
  readonly close = vi.fn();

  constructor(readonly url: string) {
    super();
    MockEventSource.streams.push(this);
  }

  emit(name: string, payload: unknown) {
    this.dispatchEvent(new MessageEvent(name, { data: JSON.stringify(payload) }));
  }
}

const fetchMock = vi.fn<typeof fetch>();
const confirm = vi.fn();
const reply = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status });

beforeEach(() => {
  vi.resetModules();
  vi.clearAllMocks();
  MockEventSource.streams = [];
  fetchMock.mockReset().mockResolvedValueOnce(new Response(null, { status: 204 }));
  vi.stubGlobal("fetch", fetchMock);
  vi.stubGlobal("EventSource", MockEventSource);
  vi.stubGlobal("confirm", confirm);
});

afterEach(() => {
  Reflect.deleteProperty(window, "__TAURI_INTERNALS__");
  vi.unstubAllGlobals();
});

describe("Tauri bridge", () => {
  it("uses the original functions, including their native arguments and return values", async () => {
    Object.defineProperty(window, "__TAURI_INTERNALS__", { configurable: true, value: {} });
    const bridge = await import("./bridge");

    for (const name of Object.keys(native) as Array<keyof typeof native>) {
      expect(bridge[name]).toBe(native[name]);
    }
    native.invoke.mockResolvedValueOnce(["Inbox"]);
    const headers = { "X-Example": "value" };
    await expect(bridge.invoke("list_folders", { accountId: "a" }, { headers })).resolves.toEqual(["Inbox"]);
    expect(native.invoke).toHaveBeenCalledWith("list_folders", { accountId: "a" }, { headers });
    const unlisten = vi.fn();
    native.listen.mockResolvedValueOnce(unlisten);
    const handler = vi.fn();
    expect(await bridge.listen("mailto", handler, { target: "main" })).toBe(unlisten);
    expect(native.listen).toHaveBeenCalledWith("mailto", handler, { target: "main" });
    expect(fetchMock).not.toHaveBeenCalled();
    expect(MockEventSource.streams).toHaveLength(0);
  });
});

describe("HTTP bridge", () => {
  it("bootstraps once on load and waits before making requests or opening SSE", async () => {
    let complete!: (value: Response) => void;
    fetchMock.mockReset()
      .mockReturnValueOnce(new Promise((resolve) => { complete = resolve; }))
      .mockResolvedValueOnce(reply([{ name: "Inbox" }]))
      .mockResolvedValueOnce(reply(null));
    const bridge = await import("./bridge");
    const folders = bridge.invoke("list_folders");
    const messages = bridge.invoke("list_messages", { folderId: "inbox", offset: 0, limit: 50 });
    const subscribed = bridge.listen("sync-finished", vi.fn());

    expect(fetchMock.mock.calls).toEqual([["/token-bootstrap", { credentials: "same-origin", cache: "no-store" }]]);
    expect(MockEventSource.streams).toHaveLength(0);

    complete(new Response(null, { status: 204 }));
    await expect(folders).resolves.toEqual([{ name: "Inbox" }]);
    await expect(messages).resolves.toBeNull();
    expect(fetchMock).toHaveBeenCalledTimes(3);
    expect(fetchMock).toHaveBeenNthCalledWith(2, "/cmd/list_folders", {
      method: "POST",
      credentials: "same-origin",
      headers: { "Content-Type": "application/json" },
      body: "{}",
    });
    expect(fetchMock).toHaveBeenNthCalledWith(3, "/cmd/list_messages", {
      method: "POST",
      credentials: "same-origin",
      headers: { "Content-Type": "application/json" },
      body: '{"folderId":"inbox","offset":0,"limit":50}',
    });
    expect(MockEventSource.streams.map((stream) => stream.url)).toEqual(["/events"]);
    (await subscribed)();
  });

  it("preserves command errors and gives a fallback for responses without JSON", async () => {
    fetchMock.mockResolvedValueOnce(reply({ error: "Not signed in" }, 400))
      .mockResolvedValueOnce(new Response(null, { status: 401 }));
    const { invoke } = await import("./bridge");
    await expect(invoke("sync_now")).rejects.toBe("Not signed in");
    await expect(invoke("list_folders")).rejects.toBe("Graphite Core request failed (HTTP 401)");
  });

  it("reports a failed bootstrap without issuing an unauthenticated command", async () => {
    fetchMock.mockReset().mockResolvedValueOnce(new Response(null, { status: 403 }));
    const { invoke } = await import("./bridge");
    await expect(invoke("list_folders")).rejects.toBe("Graphite Core authentication failed (HTTP 403)");
    expect(fetchMock).toHaveBeenCalledTimes(1);
  });

  it("shares the event stream, adapts payloads, and closes only when the last listener leaves", async () => {
    const { listen } = await import("./bridge");
    const mailto = vi.fn();
    const migration = vi.fn();
    const stopMailto = await listen<string>("mailto", mailto);
    const stopMigration = await listen<{ phase: number }>("migration-progress", migration);
    const [source] = MockEventSource.streams;
    expect(MockEventSource.streams).toHaveLength(1);

    source.emit("mailto", "contact@example.test");
    source.emit("migration-progress", { phase: 2 });
    expect(mailto).toHaveBeenCalledWith({ event: "mailto", id: expect.any(Number), payload: "contact@example.test" });
    expect(migration).toHaveBeenCalledWith({ event: "migration-progress", id: expect.any(Number), payload: { phase: 2 } });

    stopMailto();
    stopMailto();
    source.emit("mailto", "ignored@example.test");
    expect(mailto).toHaveBeenCalledTimes(1);
    expect(source.close).not.toHaveBeenCalled();
    stopMigration();
    expect(source.close).toHaveBeenCalledOnce();

    const stopSync = await listen("sync-finished", vi.fn());
    expect(MockEventSource.streams).toHaveLength(2);
    stopSync();
    expect(fetchMock).toHaveBeenCalledOnce();
  });

  it("uses native dialog routes for paths and browser confirmations without a window handle", async () => {
    const paths = ["/mail/first.pdf", "/mail/second.pdf"];
    fetchMock.mockResolvedValueOnce(reply(paths)).mockResolvedValueOnce(reply(null));
    confirm.mockReturnValueOnce(true);
    const { open, save, ask, getCurrentWindow } = await import("./bridge");
    const options = { multiple: true, title: "Attach files" } as const;
    await expect(open(options)).resolves.toEqual(paths);
    await expect(save({ defaultPath: "report.pdf" })).resolves.toBeNull();
    expect(fetchMock).toHaveBeenNthCalledWith(2, "/dialog/open", expect.objectContaining({
      method: "POST", credentials: "same-origin", body: JSON.stringify(options),
    }));
    expect(fetchMock).toHaveBeenNthCalledWith(3, "/dialog/save", expect.objectContaining({
      method: "POST", credentials: "same-origin", body: '{"defaultPath":"report.pdf"}',
    }));
    await expect(ask("Delete this draft?")).resolves.toBe(true);
    expect(confirm).toHaveBeenCalledWith("Delete this draft?");
    expect(getCurrentWindow()).toBeNull();
  });
});
