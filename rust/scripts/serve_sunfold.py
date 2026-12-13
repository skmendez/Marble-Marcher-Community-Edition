"""Tailnet preview and write-only performance collector for Sunfold on latch."""

import json
import re
import sys
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from sunfold_metrics import MAX_BODY, Reports, valid

GALLERY = "--planetoids" in sys.argv
BIND = ("100.73.6.61", 5186 if GALLERY else 5185)
HOSTS = {"latch", "latch.tail68850f.ts.net", BIND[0]}
ALLOWED = HOSTS | {f"{host}:{BIND[1]}" for host in HOSTS}
if GALLERY:
    ALLOWED = {host + suffix for host in ("latch", "latch.tail68850f.ts.net")
               for suffix in ("", ":5186", ":8446")}
else:
    ALLOWED.update({"latch:8445", "latch.tail68850f.ts.net:8445"})
FILES = {"index.html", "sun.svg", "style.css", "game.js", "sound.js", "performance.js",
         "manifest.webmanifest", "app.js", "sw.js", "sunfold-192.png",
         "sunfold-512.png", "sunfold-maskable.png",
         "perf.html", "perf.css", "perf.js", "renderer.js", "routes.js",
         "sunfold.js", "sunfold_bg.wasm", "choir.jpg", "bloom.jpg",
         "glacier.jpg", "amber.jpg", "studies.mp4"}
if GALLERY:
    FILES.update(("solar-routes.jpg", "solar-transit.mp4", "sirocco.jpg", "sirocco.mp4"))
FILES.update("perf-" + name + ".webp" for name in
             ("cover", "ridge", "orbit", "cruise", "choir", "amber", "sun"))

class Server(ThreadingHTTPServer):
    def __init__(self, handler):
        self.reports = Reports()
        super().__init__(BIND, handler)

    def service_actions(self):
        super().service_actions()
        self.reports.expire()


class Preview(SimpleHTTPRequestHandler):
    extensions_map = {**SimpleHTTPRequestHandler.extensions_map,
                      ".webmanifest": "application/manifest+json"}

    def log_message(self, *args):
        # Do not keep peer addresses, page URLs or browser headers.
        pass

    def do_POST(self):
        if GALLERY or self.path != "/performance":
            return self.send_error(404)
        if (self.headers.get("Host", "").lower() != "latch.tail68850f.ts.net:8445"
                or self.headers.get("Origin") != "https://latch.tail68850f.ts.net:8445"):
            return self.send_error(403)
        if self.headers.get_content_type() != "application/json":
            return self.send_error(415)
        length = self.headers.get("Content-Length", "")
        if ("Transfer-Encoding" in self.headers or not re.fullmatch("[0-9]{1,5}", length)
                or not 0 < int(length) <= MAX_BODY):
            return self.send_error(413)
        self.connection.settimeout(4)
        try:
            data = json.loads(self.rfile.read(int(length)))
        except (ValueError, RecursionError, TimeoutError):
            return self.send_error(400)
        if not valid(data):
            return self.send_error(400)
        try:
            if not self.server.reports.append(data):
                return self.send_error(429)
        except OSError:
            return self.send_error(503)
        self.send_response(204)
        self.end_headers()

    def send_head(self):
        if self.headers.get("Host", "").lower() not in ALLOWED:
            self.send_error(403)
            return
        if GALLERY and self.path in ("/", "/index.html"):
            self.send_response(302)
            self.send_header("Location", "/?planetoids")
            self.end_headers()
            return
        path = self.path.split("?", 1)[0]
        if path in ("/perf", "/perf/"):
            self.path = path = "/perf.html"
        if path != "/" and path not in {"/" + name for name in FILES}:
            self.send_error(404)
            return
        # Phone video players probe a small byte range before playback.
        if path in ("/studies.mp4", "/solar-transit.mp4", "/sirocco.mp4"):
            self.video(path[1:])
            return
        return super().send_head()

    def video(self, name):
        clip = Path(self.directory, name)
        size = clip.stat().st_size
        start, end = 0, size - 1
        span = re.fullmatch(r"bytes=([0-9]{1,16})-([0-9]{0,16})", self.headers.get("Range", ""))
        if span:
            start = int(span[1])
            if span[2]:
                end = min(end, int(span[2]))
            if start > end:
                self.send_response(416)
                self.send_header("Content-Range", f"bytes */{size}")
                self.end_headers()
                return
        self.send_response(206 if span else 200)
        if span:
            self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
        self.send_header("Content-Type", "video/mp4")
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Content-Length", str(end - start + 1))
        self.end_headers()
        if self.command == "GET":
            with clip.open("rb") as stream:
                stream.seek(start)
                self.wfile.write(stream.read(end - start + 1))

    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        self.send_header("X-Content-Type-Options", "nosniff")
        super().end_headers()


if __name__ == "__main__":
    root = Path(sys.argv[1]).resolve()
    # Keep the game available during deployment of a new benchmark bundle.
    for asset in ("index.html", "sunfold_bg.wasm", "sunfold.js", "game.js", "studies.mp4"):
        if not (root / asset).is_file():
            raise SystemExit(f"Missing asset {asset} in {root}")
    with Server(lambda *args: Preview(*args, directory=root)) as server:
        server.serve_forever()
