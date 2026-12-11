"""Tailnet preview for the static Sunfold bundle on latch."""

import re
import sys
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

BIND = ("100.73.6.61", 5185)
HOSTS = {"latch", "latch.tail68850f.ts.net", BIND[0]}
ALLOWED = HOSTS | {f"{host}:{BIND[1]}" for host in HOSTS}
ALLOWED.update({"latch:8445", "latch.tail68850f.ts.net:8445"})
FILES = {"index.html", "sun.svg", "style.css", "game.js", "sound.js",
         "sunfold.js", "sunfold_bg.wasm", "choir.jpg", "bloom.jpg",
         "glacier.jpg", "amber.jpg", "studies.mp4"}


class Preview(SimpleHTTPRequestHandler):
    def send_head(self):
        if self.headers.get("Host", "").lower() not in ALLOWED:
            self.send_error(403)
            return
        path = self.path.split("?", 1)[0]
        if path != "/" and path not in {"/" + name for name in FILES}:
            self.send_error(404)
            return
        # Phone video players probe a small byte range before playback.
        if path == "/studies.mp4":
            self.video()
            return
        return super().send_head()

    def video(self):
        clip = Path(self.directory, "studies.mp4")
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
    for asset in FILES:
        if not (root / asset).is_file():
            raise SystemExit(f"Missing asset {asset} in {root}")
    with ThreadingHTTPServer(BIND, lambda *args: Preview(*args, directory=root)) as server:
        server.serve_forever()
