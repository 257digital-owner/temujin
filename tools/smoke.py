"""CI check: start the web build in headless Chromium, report errors, and log small screenshots."""
import base64, functools, http.server, threading, sys
from playwright.sync_api import sync_playwright

class Quiet(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".wasm": "application/wasm", ".js": "text/javascript"}
    def log_message(self, *a): pass
    def send_error(self, code, *a, **k):
        print("MISSING", code, self.path)
        super().send_error(code, *a, **k)

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 8765), functools.partial(Quiet, directory="dist"))
threading.Thread(target=srv.serve_forever, daemon=True).start()

errors = []
with sync_playwright() as p:
    b = p.chromium.launch(args=["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"])
    page = b.new_page(viewport={"width": 844, "height": 390})
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("console", lambda m: print("CONSOLE", m.type, m.text[:600]) if m.type in ("error", "warning") or "panic" in m.text else None)
    def shot(name):
        data = page.screenshot(type="jpeg", quality=45, scale="css")
        print(f"SHOT {name} {base64.b64encode(data).decode()}")
    page.goto("http://127.0.0.1:8765/")
    page.wait_for_timeout(25000); shot("menu")
    for i in range(4):
        page.keyboard.press("Enter"); page.wait_for_timeout(500)
        page.mouse.click(422, 250); page.wait_for_timeout(4000)
        shot(f"step{i}")
    b.close()
for e in errors:
    print("PAGEERROR", e[:600])
sys.exit(1 if any("Using exceptions for control flow" not in e for e in errors) else 0)
