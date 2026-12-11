"""Tailnet preview for the static Sunfold bundle on latch."""

import sys
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

BIND = ("100.73.6.61", 5185)
HOSTS = {"latch", "latch.tail68850f.ts.net", BIND[0]}
ALLOWED = HOSTS | {f"{host}:{BIND[1]}" for host in HOSTS}
ALLOWED.update({"latch:8445", "latch.tail68850f.ts.net:8445"})
FILES = {"index.html", "sun.svg", "style.css", "game.js", "sound.js",
         "sunfold.js", "sunfold_bg.wasm", "choir.jpg", "bloom.jpg",
         "glacier.jpg", "amber.jpg"}


class Preview(SimpleHTTPRequestHandler):
    def send_head(self):
        if self.headers.get("Host", "").lower() not in ALLOWED:
            self.send_error(403)
            return
        path = self.path.split("?", 1)[0]
        if path != "/" and path not in {"/" + name for name in FILES}:
            self.send_error(404)
            return
        return super().send_head()

    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        self.send_header("X-Content-Type-Options", "nosniff")
        super().end_headers()


if __name__ == "__main__":
    root = Path(sys.argv[1]).resolve()
    for asset in FILES:
        if not (root / asset).is_file():
            raise SystemExit(f"Missing asset {asset} in {root}")
    with ThreadingHTTPServer(BIND, lambda *args: Preview(*args, directory=root)) as server:
        server.serve_forever()
