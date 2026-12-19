"""Run the Graphite Mail HTTP smoke test on Linux.

Build first with `npm run build` and
`cargo build --manifest-path src-tauri/Cargo.toml --bin graphite-core`.
Use a Python environment with playwright and its Chromium browser, or pass
`--chromium /path/to/chromium`. Requires dbus-daemon, gdbus,
gnome-keyring-daemon and secret-tool. Run with `python scripts/graphite-core-smoke.py`.
"""

import argparse
from contextlib import closing, contextmanager
import json
import os
from pathlib import Path
import selectors
import sqlite3
import subprocess
import tempfile
from urllib.request import ProxyHandler, Request, build_opener

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]
ACCOUNT = {"email": "smoke@example.test", "display_name": "Smoke Test", "provider": "imap"}
FOLDER = "HTTP Smoke Inbox"


@contextmanager
def service(command, env):
    with subprocess.Popen(
        command, cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
    ) as process:
        try:
            yield process
        finally:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()


def startup_line(process):
    with selectors.DefaultSelector() as ready:
        ready.register(process.stdout, selectors.EVENT_READ)
        if not ready.select(timeout=10):
            raise RuntimeError(f"Timed out starting {process.args[0]}")
        line = process.stdout.readline().strip()
    if not line:
        raise RuntimeError(f"{process.args[0]} exited during startup")
    return line


def seed_keyring(env):
    subprocess.run(
        ["gdbus", "wait", "--session", "--timeout", "5", "org.freedesktop.secrets"],
        env=env, check=True, timeout=6,
    )
    # Store the fixture in the temporary bus's unlocked session collection.
    subprocess.run(
        [
            "gdbus", "call", "--session", "--dest", "org.freedesktop.secrets",
            "--object-path", "/org/freedesktop/secrets", "--method",
            "org.freedesktop.Secret.Service.SetAlias", "default",
            "/org/freedesktop/secrets/collection/session",
        ],
        env=env, check=True, timeout=5, stdout=subprocess.DEVNULL,
    )
    subprocess.run(
        ["secret-tool", "store", "--label=Graphite smoke account",
         "service", "graphite-mail", "username", "accounts", "target", "default"],
        env=env, check=True, timeout=5, text=True, input=json.dumps([ACCOUNT]),
    )


def seed_mailbox(base_url, runtime):
    token = (runtime / "graphite-core" / "token").read_text()
    vault = runtime / "vault"
    request = Request(
        f"{base_url}/cmd/initialize_storage", method="POST",
        headers={"X-Graphite-Token": token, "Content-Type": "application/json"},
        data=json.dumps({"path": str(vault)}).encode(),
    )
    local_http = build_opener(ProxyHandler({}))
    with local_http.open(request, timeout=5) as response:
        assert json.load(response) is None

    with closing(sqlite3.connect(vault / "db" / "mail_core.sqlite")) as db, db:
        db.execute(
            "INSERT INTO accounts (id, email, display_name, created_at) VALUES (?, ?, ?, ?)",
            ("smoke", ACCOUNT["email"], ACCOUNT["display_name"], 0),
        )
        db.execute(
            "INSERT INTO folders (id, account_id, remote_id, display_name, well_known_name) "
            "VALUES (?, ?, ?, ?, ?)",
            ("smoke-inbox", "smoke", "inbox", FOLDER, "inbox"),
        )


def check_browser(base_url, chromium):
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=chromium)
        try:
            page = browser.new_page()
            errors = []
            bootstrap_requests = []
            def track_request(request):
                if request.url == f"{base_url}/token-bootstrap":
                    bootstrap_requests.append(request)

            page.on("pageerror", lambda error: errors.append(error))
            page.on("request", track_request)

            with (
                page.expect_response(lambda response: response.url == f"{base_url}/cmd/list_folders") as folders,
                page.expect_response(lambda response: response.url == f"{base_url}/events") as events,
            ):
                root = page.goto(base_url, timeout=10000)
                assert root is not None and root.ok
                expect(page.locator(".folder").get_by_text(FOLDER, exact=True)).to_be_visible()

            assert folders.value.ok
            assert events.value.ok and events.value.headers["content-type"] == "text/event-stream"
            assert folders.value.request.method == "POST"
            assert any(folder["name"] == FOLDER for folder in folders.value.json())
            assert not page.evaluate('"__TAURI_INTERNALS__" in window')
            assert len(bootstrap_requests) == 1
            cookie = next(cookie for cookie in page.context.cookies() if cookie["name"] == "graphite_token")
            assert cookie["httpOnly"] and cookie["sameSite"] == "Strict" and cookie["path"] == "/"
            assert not errors, errors
        finally:
            browser.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chromium", help="Path to a system Chromium executable")
    parser.add_argument("--core", type=Path, default=ROOT / "src-tauri/target/debug/graphite-core")
    options = parser.parse_args()

    with tempfile.TemporaryDirectory(prefix="graphite-core-smoke-") as temp:
        runtime = Path(temp)
        env = os.environ | {
            "XDG_RUNTIME_DIR": temp,
            "XDG_CONFIG_HOME": str(runtime / "config"),
            "XDG_DATA_HOME": str(runtime / "data"),
            "XDG_CACHE_HOME": str(runtime / "cache"),
            "GRAPHITE_CORE_PORT": "0",
        }
        with service(["dbus-daemon", "--session", "--nofork", "--print-address"], env) as bus:
            env["DBUS_SESSION_BUS_ADDRESS"] = startup_line(bus)
            with service([
                "gnome-keyring-daemon", "--foreground", "--components=secrets",
                f"--control-directory={runtime / 'keyring'}",
            ], env):
                seed_keyring(env)
                with service([str(options.core.resolve())], env) as core:
                    line = startup_line(core)
                    prefix = "[graphite-core] listening at http://127.0.0.1:"
                    assert line.startswith(prefix), line
                    base_url = line.removeprefix("[graphite-core] listening at ")
                    seed_mailbox(base_url, runtime)
                    check_browser(base_url, options.chromium)
    print("Graphite Mail loaded the seeded inbox from graphite-core in HTTP mode.")


if __name__ == "__main__":
    main()
