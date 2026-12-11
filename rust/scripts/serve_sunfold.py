"""Tailnet preview for the static Sunfold bundle on latch."""

import sys
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

BIND = ("100.73.6.61", 5185)
HOSTS = {"latch", "latch.tail68850f.ts.net", BIND[0]}
FILES = {"index.html", "sun.svg", "style.css", "Orbitron-Bold.ttf", "OFL.txt",
         "game.js", "sound.js", "sunfold.js", "sunfold_bg.wasm"}


class Preview(SimpleHTTPRequestHandler):
    def send_head(self):
        host = self.headers.get("Host", "").lower().rstrip(".")
        if host not in HOSTS and host not in {f"{h}:{BIND[1]}" for h in HOSTS}:
            self.send_error(403)
            return
        if self.path.split("?", 1)[0] not in {"/", *("/" + f for f in FILES)}:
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
