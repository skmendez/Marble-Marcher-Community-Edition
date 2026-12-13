"""Exercise the preview handler without opening an extra TCP port."""

from datetime import datetime, timedelta, timezone
from io import StringIO
import json
from pathlib import Path
import socket
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from serve_sunfold import Preview
from sunfold_metrics import BOUNDS, Reports, show, summary, valid


def sample():
    return dict(v=1, build="a"*12, id="b"*16, seq=1, source="test", page="flight",
                backend="webgpu", event="sample", age=6000, skipped=2, display=2130,
                rows=[dict(scene=1, task="flight", n=4, ms=100, worst=66.6,
                           bins=[0,0,0,2,0,0,0,0,0,0,1,0,0,0,0,0,0,0],
                           update=2, draw=4, kpx=800, lo=200, hi=200, resizes=0,
                           queue=32, qmax=32, probes=1)])


class Collection(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.reports = Reports(self.root)

    def send(self, body, origin="https://latch.tail68850f.ts.net:8445", method="POST"):
        host = "latch.tail68850f.ts.net:8445"
        request = (f"{method} /performance HTTP/1.1\r\nHost: {host}\r\nOrigin: {origin}\r\n"
                   f"Content-Type: application/json\r\nContent-Length: {len(body)}\r\n\r\n")
        client, server = socket.socketpair()
        with client, server:
            client.sendall(request.encode()+body)
            Preview(server, ("100.0.0.1", 1), SimpleNamespace(reports=self.reports), directory=self.root)
            return int(client.recv(1024).split()[1])

    def test_report_and_expiry(self):
        data = sample()
        self.assertEqual(self.send(json.dumps(data).encode()), 204)
        path, = (self.root/"test").glob("*.jsonl")
        self.assertEqual(path.stat().st_mode & 0o777, 0o600)
        saved = json.loads(path.read_text())
        self.assertEqual(set(saved), set(data) | {"utc"})
        self.assertFalse((self.root/"phone").exists())
        self.assertEqual(self.send(b"", method="GET"), 404)
        with patch("sunfold_metrics.MAX_DAILY", 10):
            self.assertEqual(self.send(json.dumps(data).encode()), 429)
        day = datetime.now(timezone.utc).date()
        self.reports._expire(day+timedelta(days=7))
        self.assertFalse(path.exists())

    def test_reject(self):
        payload = json.dumps(sample()).encode()
        self.assertEqual(self.send(payload, origin="https://example.com"), 403)
        self.assertEqual(self.send(b"x"*8193), 413)
        self.assertEqual(self.send(b"no"), 400)
        data = sample()
        data["url"] = "excluded"
        self.assertEqual(self.send(json.dumps(data).encode()), 400)
        data = sample()
        data["rows"][0]["scene"] = "unexpected"
        self.assertFalse(valid(data))
        data = sample()
        data["rows"][0]["draw"] = float("nan")
        self.assertFalse(valid(data))
        self.assertEqual(list(self.root.iterdir()), [])

    def test_launch_mode(self):
        data = sample()
        for flag, label in ((False, "tab"), (True, "standalone")):
            data["standalone"] = flag
            self.assertEqual(self.send(json.dumps(data).encode()), 204)
            with patch("sys.stdout", new_callable=StringIO) as out:
                show([dict(data, utc="2026-12-13")])
            self.assertIn(f"webgpu {label} display", out.getvalue())
        for invalid in ("yes", 1, None):
            self.assertFalse(valid(dict(data, standalone=invalid)))

    def test_install_assets(self):
        def request(name, host="latch.tail68850f.ts.net:8445"):
            client, server = socket.socketpair()
            with client, server:
                client.sendall(f"HEAD /{name} HTTP/1.1\r\nHost: {host}\r\n\r\n".encode())
                site = Path(__file__).resolve().parents[1]/"sunfold"/"site"
                Preview(server, ("100.0.0.1", 1), SimpleNamespace(), directory=site)
                return client.recv(4096).decode()

        self.assertIn("content-type: application/manifest+json", request("manifest.webmanifest").lower())
        for name in ("sunfold-192.png", "sunfold-512.png", "sunfold-maskable.png", "app.js", "sw.js"):
            self.assertIn("200 OK", request(name))
        self.assertIn("403", request("sw.js", "invalid.example"))
        self.assertIn("404", request("other.png"))

    def test_intervals(self):
        rows = sample()["rows"]
        self.assertEqual(len(rows[0]["bins"]), len(BOUNDS)+1)
        fields = summary(rows).split()
        self.assertEqual(fields[:6], ["4", "30.0", "17.5", "67", "66.6", "33.3%"])
        self.assertEqual(fields[6:9], ["0.50", "1.00", "32.0"])

    def test_benchmark_routes_and_budgets(self):
        data = sample()
        row = data["rows"][0]
        for task in ("adaptive", "330k", "810k"):
            row["task"] = task
            for page in ("flight", "atlas"):
                data["page"] = page
                self.assertFalse(valid(data))
            data["page"] = "benchmark"
            for row["scene"] in range(6):
                self.assertTrue(valid(data))
        self.assertEqual(self.send(json.dumps(data).encode()), 204)
        row["task"] = "flight"
        self.assertFalse(valid(data))
        row.update(task="adaptive", scene=6)
        self.assertFalse(valid(data))

    def test_idle_and_offscreen_are_separate_from_flight(self):
        data = sample()
        data.update(page="benchmark", event="ready")
        idle = data["rows"][0]
        idle.update(task="adaptive", kpx=0, lo=0, hi=0, n=6, queue=0, probes=0, qmax=0)
        work = dict(idle, task="810k", n=4, kpx=3240, lo=810, hi=810,
                    ms=50, worst=13, queue=40, probes=4, qmax=11)
        data["rows"].extend([work, dict(work, probes=0, queue=0, qmax=0)])
        self.assertEqual(self.send(json.dumps(data).encode()), 204)
        with patch("sys.stdout", new_callable=StringIO) as out:
            show([dict(data, utc="2026-12-13")])
        report = out.getvalue()
        self.assertIn("60.0 Hz", report)
        self.assertIn("80.0", report)
        self.assertIn("10.00", report)
        self.assertNotIn("fps", report)

    def test_1080_motion(self):
        data = sample()
        data.update(page="benchmark", event="ready")
        base = dict(data["rows"][0], task="adaptive", probes=2, qmax=16)
        data["rows"] = [dict(base, scene=i, lo=k, hi=k, kpx=k*4)
                        for i, k in zip([0, 0, 1, 1, 4, 4], [518, 2074, 2074, 518, 518, 2074])]
        self.assertEqual(self.send(json.dumps(data).encode()), 204)
        with patch("sys.stdout", new_callable=StringIO) as out:
            show([dict(data, utc="2026-12-13")])
        report = out.getvalue()
        self.assertIn("1080p motion", report)
        self.assertEqual(report.count("Rebuilt"), 3)
        self.assertEqual(report.count("Native"), 3)
        self.assertRegex(report, r"Amber descent\s+Native\s+2074k\s+30\.0\s+16\.00")

    def test_amber_repeats(self):
        data = sample()
        data.update(page="benchmark", event="ready")
        base = dict(data["rows"][0], task="adaptive", scene=4, lo=518, hi=518, kpx=518*4)
        data["rows"] = [dict(base, probes=2, queue=20+i*2, qmax=10+i) for i in range(6)]
        self.assertEqual(self.send(json.dumps(data).encode()), 204)
        with patch("sys.stdout", new_callable=StringIO) as out:
            show([dict(data, utc="2026-12-13")])
        report = out.getvalue()
        self.assertIn("1080p Amber repeats", report)
        self.assertRegex(report, r"Amber 1\s+Rebuilt\s+518k\s+30\.0\s+10\.00")
        self.assertRegex(report, r"Amber 6\s+Rebuilt\s+518k\s+30\.0\s+15\.00")

    def test_shader_pairs(self):
        data = sample()
        data.update(page="benchmark", event="ready")
        base = dict(data["rows"][0], task="330k", n=4, lo=330, hi=330, kpx=1320,
                    bins=[0]*(len(BOUNDS)+1), queue=32, probes=4, qmax=8)
        data["rows"] = [dict(base, queue=32 if i%2 == 0 else 28) for i in range(18)]
        self.assertEqual(self.send(json.dumps(data).encode()), 204)
        with patch("sys.stdout", new_callable=StringIO) as out:
            show([dict(data, utc="2026-12-13")])
        self.assertIn("Shader profile", out.getvalue())
        self.assertRegex(out.getvalue(), r"Soft shadows\s+8\.00\s+7\.00\s+\+1\.00")
        data["rows"][3].update(probes=0, queue=0, qmax=0)
        with patch("sys.stdout", new_callable=StringIO) as out:
            show([dict(data, utc="2026-12-13")])
        self.assertIn("elapsed with readback", out.getvalue())

    def test_fullscreen_pair(self):
        data = sample()
        data.update(page="benchmark", event="ready")
        base = dict(data["rows"][0], task="330k", n=3, lo=330, hi=330, kpx=990)
        idle = dict(base, task="adaptive", scene=0, lo=0, hi=0, kpx=0,
                    ms=50, worst=17, queue=0, qmax=0, probes=0)
        views = [dict(base, scene=i) for i in [2]*4 + [0]*4]
        data["rows"] = [dict(idle, ms=25), *views, idle, *views]
        self.assertEqual(self.send(json.dumps(data).encode()), 204)
        with patch("sys.stdout", new_callable=StringIO) as out:
            show([dict(data, utc="2026-12-13")], timeline=True)
        report = out.getvalue()
        self.assertIn("Fullscreen · idle browser 120.0 Hz", report)
        self.assertIn("Tab · idle browser 60.0 Hz", report)
        self.assertEqual(report.count("Open space"), 2)
        self.assertEqual(report.count("Bloom Sea"), 2)
        self.assertNotIn("Offscreen", report)

    def test_steady_view(self):
        data = sample()
        data.update(page="benchmark", event="ready")
        r = dict(data["rows"][0], task="330k", scene=0, lo=330, hi=330,
                 n=3, kpx=990, queue=37, probes=2, qmax=20)
        data["rows"] = [dict(r) for _ in range(18)]
        for idle in data["rows"][6:12]:
            idle.update(queue=0, qmax=0, probes=0, ms=1410, worst=470,
                        bins=[0]*(len(BOUNDS)-1)+[3,0])
        self.assertEqual(self.send(json.dumps(data).encode()), 204)
        with patch("sys.stdout", new_callable=StringIO) as out:
            show([dict(data, utc="2026-12-13")], timeline=True)
        report = out.getvalue()
        self.assertIn("Steady view", report)
        self.assertIn("Resume", report)
        self.assertIn("18.50", report)
        self.assertRegex(report, r"Idle\s+330\s+18\s+2\.1\s+500\s+1\.33\s+-\s+-\s+0\s+100\.0%")
        self.assertRegex(report, r"Resume.*33\.3%")
        self.assertNotIn("Offscreen", report)


if __name__ == "__main__":
    unittest.main()
