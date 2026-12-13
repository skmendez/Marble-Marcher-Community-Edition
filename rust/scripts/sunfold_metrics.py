"""Private, bounded Sunfold timing summaries and a local report reader."""

import argparse
from collections import defaultdict
from datetime import datetime, timedelta, timezone
import json
import math
import os
from pathlib import Path
import re
from threading import Lock

ROOT = Path.home() / "scratch/marble-marcher/telemetry"
MAX_BODY = 8192
MAX_DAILY = 4 * 1024 * 1024
DAYS = 7
BOUNDS = (8.6, 11.5, 14, 17.5, 20, 25, 30, 34.5, 42, 50, 67, 84, 100, 150, 200, 250, 500)
SCENES = ("Choir", "Bloom", "Lace", "Amber", "Sun", "Space")
ROUTES = ("Ridge", "Orbit", "Cruise", "Choir", "Amber", "Core")
EVENTS = ("start", "ready", "sample", "unavailable", "init_failed", "render_failed", "lost")
HEADER = set("v build id seq source event backend page age skipped display rows".split())
ROW = set("scene task n ms worst bins update draw kpx lo hi resizes queue qmax probes".split())


def integer(x, limit):
    return type(x) is int and 0 <= x <= limit


def valid_row(r, page):
    if not isinstance(r, dict) or set(r) != ROW or not integer(r["scene"], 5):
        return False
    tasks = ("detail", "atlas") if page == "atlas" else ("detail", "flight", "look")
    if page == "benchmark":
        tasks = ("adaptive", "330k", "810k")
    n, bins = r["n"], r["bins"]
    if r["task"] not in tasks or not integer(n, 100000) or n == 0:
        return False
    if not isinstance(bins, list) or len(bins) != len(BOUNDS) + 1:
        return False
    if not all(integer(x, n) for x in bins) or sum(bins) > n:
        return False
    if r["task"] == "detail" and sum(bins):
        return False
    if not all(integer(r[k], n) for k in ("resizes", "probes")):
        return False
    if not all(integer(r[k], 17000) for k in ("lo", "hi")) or not integer(r["kpx"], 17000*n):
        return False
    if not r["lo"]*n <= r["kpx"] <= r["hi"]*n:
        return False
    for key in ("ms", "worst", "update", "draw", "queue", "qmax"):
        value = r[key]
        if type(value) not in (int, float) or not 0 <= value <= n*60000:
            return False
    return r["qmax"] <= r["queue"] and r["worst"] <= r["ms"]


def valid(data):
    # Older pages have no launch-mode observation.
    if not isinstance(data, dict) or set(data) not in (HEADER, HEADER | {"standalone"}):
        return False
    if "standalone" in data and type(data["standalone"]) is not bool:
        return False
    for key, width in (("id", 16), ("build", 12)):
        value = data[key]
        if type(value) is not str or len(value) != width or not re.fullmatch("[0-9a-f]+", value):
            return False
    if not integer(data["v"], 1) or data["v"] != 1:
        return False
    if data["source"] not in ("phone", "test") or data["page"] not in ("flight", "atlas", "benchmark"):
        return False
    if data["backend"] not in ("webgpu", "software", "unknown") or data["event"] not in EVENTS:
        return False
    if not all(integer(data[k], 2**40) for k in ("seq", "age", "display", "skipped")):
        return False
    rows = data["rows"]
    return isinstance(rows, list) and len(rows) <= 18 and all(valid_row(r, data["page"]) for r in rows)


class Reports:
    """One file per UTC day and source. No network read endpoint."""

    def __init__(self, root=ROOT):
        self.root = Path(root)
        self.lock = Lock()
        self.today = None
        self.expire()

    def expire(self):
        day = datetime.now(timezone.utc).date()
        if self.today == day:
            return
        with self.lock:
            self._expire(day)

    def _expire(self, day):
        cutoff = (day - timedelta(days=DAYS-1)).isoformat()
        for source in ("phone", "test"):
            for path in (self.root / source).glob("????-??-??.jsonl"):
                if path.stem < cutoff:
                    path.unlink(missing_ok=True)
        self.today = day

    def append(self, report):
        now = datetime.now(timezone.utc)
        record = {"utc": now.isoformat(timespec="seconds"), **report}
        line = (json.dumps(record, separators=(",", ":"), allow_nan=False) + "\n").encode()
        with self.lock:
            if self.today != now.date():
                self._expire(now.date())
            self.root.mkdir(mode=0o700, parents=True, exist_ok=True)
            folder = self.root / report["source"]
            folder.mkdir(mode=0o700, exist_ok=True)
            path = folder / (now.date().isoformat() + ".jsonl")
            fd = os.open(path, os.O_APPEND | os.O_CREAT | os.O_WRONLY | os.O_NOFOLLOW, 0o600)
            with os.fdopen(fd, "ab") as out:
                if os.fstat(fd).st_size + len(line) > MAX_DAILY:
                    return False
                out.write(line)
        return True


def percentile(histogram, fraction):
    left = math.ceil(fraction*sum(histogram))
    if left == 0:
        return "-"
    for bound, count in zip(BOUNDS, histogram):
        left -= count
        if left <= 0:
            return str(bound)
    return ">500"


def summary(rows):
    def total(key):
        return sum(row[key] for row in rows)
    bins = list(map(sum, zip(*(r["bins"] for r in rows))))
    intervals, duration, n = sum(bins), total("ms"), total("n")
    slow = sum(bins[BOUNDS.index(50)+1:])
    fps = f"{1000*intervals/duration:.1f}" if duration else "-"
    stalls = f"{100*slow/intervals:.1f}%" if intervals else "-"
    queue = f"{total('queue')/total('probes'):.1f}" if total('probes') else "-"
    return (f"{n:6} {fps:>5} {percentile(bins,.5):>5} {percentile(bins,.95):>5} "
            f"{max(r['worst'] for r in rows):6.1f} {stalls:>6} "
            f"{total('update')/n:6.2f} {total('draw')/n:6.2f} {queue:>6} "
            f"{total('kpx')/n:5.0f} {min(r['lo'] for r in rows):4}-{max(r['hi'] for r in rows):<4} "
            f"{total('resizes'):4}")


def show_windows(rows, timeline, labels, seconds):
    """Fixed scenes use one submission gap per frame and delayed pass timestamps."""
    print("Phase       kpx frames   fps  gap95  CPU ms  pass ms  max ms samples   >30ms")

    def line(label, group):
        def total(key):
            return sum(r[key] for r in group)
        n, samples = total("n"), total("probes")
        bins = list(map(sum, zip(*(r["bins"] for r in group))))
        rate = f"{1000*n/total('ms'):.1f}" if total('ms') else "-"
        mean = f"{total('queue')/samples:.2f}" if samples else "-"
        peak = f"{max(r['qmax'] for r in group):.1f}" if samples else "-"
        long_gaps = sum(bins[BOUNDS.index(30)+1:])
        print(f"{label:<10} {total('kpx')/n:4.0f} {n:6} {rate:>5} "
              f"{percentile(bins,.95):>6} {total('draw')/n:7.2f} {mean:>8} {peak:>7} {samples:7}"
              f" {100*long_gaps/n:6.1f}%")

    for i, phase in enumerate(labels):
        group = rows[i*seconds:(i+1)*seconds]
        line(phase, group)
        if timeline:
            for j, row in enumerate(group):
                line(f"  {j+1}", [row])


def show_shader(rows):
    """Nine full/variant pairs for one fixed offscreen image."""
    names = ("Repeat full", "Bounds", "+ Fractal rays", "+ Normals", "Soft shadows",
             "Ambient occlusion", "Grain & noise", "Air scattering", "Hull shading")
    first = rows[0]
    print(f"Shader profile · {ROUTES[first['scene']]} · {first['lo']}kpx · ms")
    print("Experiment           Full    Test   Saved  Samples  Timing")

    def cost(row, timed):
        return row["queue"]/row["probes"] if timed else row["ms"]/row["n"]

    for label, a, b in zip(names, rows[::2], rows[1::2]):
        timed = all(2*r["probes"] >= r["n"] for r in (a, b))
        mode = "GPU pass" if timed else "elapsed with readback"
        samples = "probes" if timed else "n"
        full, test = cost(a, timed), cost(b, timed)
        print(f"{label:<18} {full:6.2f} {test:7.2f} {full-test:+7.2f}  "
              f"{a[samples]:3}/{b[samples]:<3}  {mode}")


def show_gpu(rows, timeline=False):
    """Benchmark ready events use queue probes for optional WebGPU timestamps."""
    amber = len(rows) == 6 and all(r["scene"] == 4 for r in rows)
    scenes = [4]*6 if amber else [0, 0, 1, 1, 4, 4]
    samples = [518]*6 if amber else [518, 2074, 2074, 518, 518, 2074]
    if len(rows) == 6 and all(
        r["task"] == "adaptive" and r["scene"] == scene and r["lo"] == r["hi"] == rays
        and sum(r["bins"]) == r["n"]-1
        for r, scene, rays in zip(rows, scenes, samples)
    ):
        print("1080p Amber repeats · 2,073,600 output pixels" if amber
              else "1080p motion · 2,073,600 output pixels")
        print("Flight          Mode        Rays     FPS    GPU ms   Gap95  Worst   Samples")
        for i, r in enumerate(rows, 1):
            name = f"Amber {i}" if amber else {0: "Ridge run", 1: "Orbital bank", 4: "Amber descent"}[r["scene"]]
            mode = "Native" if r["lo"] == 2074 else "Rebuilt"
            gpu = f"{r['queue']/r['probes']:.2f}" if r["probes"] else "-"
            rate = f"{1000*(r['n']-1)/r['ms']:.1f}" if r["ms"] else "-"
            print(f"{name:<15} {mode:<9} {r['lo']:4}k {rate:>7} {gpu:>9} "
                  f"{percentile(r['bins'],.95):>7} {r['worst']:6.1f} {r['probes']:8}")
        return
    if len(rows) == 18 and all(r["scene"] == rows[0]["scene"] and r["task"] == "330k"
                               and r["kpx"] and not sum(r["bins"]) for r in rows):
        return show_shader(rows)
    # Fullscreen and tab each have a calibration and two four-second views.
    if len(rows) == 18 and all(
        (r["kpx"] == 0 and r["ms"] > 0) if i % 9 == 0 else
        (r["scene"] == (2 if i % 9 <= 4 else 0) and r["task"] == "330k"
         and r["kpx"] and sum(r["bins"]) == r["n"])
        for i, r in enumerate(rows)
    ):
        for start, label in ((0, "Fullscreen"), (9, "Tab")):
            idle = rows[start]
            print(f"{label} · idle browser {1000*idle['n']/idle['ms']:.1f} Hz")
            show_windows(rows[start+1:start+9], timeline, ("Open space", "Bloom Sea"), 4)
        return
    if len(rows) == 18 and all(r["scene"] == 0 and r["task"] == "330k" and
                               r["kpx"] and sum(r["bins"]) == r["n"] for r in rows):
        print("Steady view on Bloom Sea, 460 ms sleep during idle")
        return show_windows(rows, timeline, ("Active", "Idle", "Resume"), 6)
    for r in rows:
        if r["kpx"] == 0 and r["ms"]:
            print(f"Idle browser {1000*r['n']/r['ms']:.1f} Hz, {r['ms']/r['n']:.2f} ms per refresh")
    print("Offscreen    kpx passes  per/s  wall ms  pass ms  submit ms")
    for r in rows:
        if not r["kpx"] or not r["ms"]:
            continue
        n = r["n"]
        gpu = f"{r['queue']/r['probes']:.2f}" if r["probes"] else "-"
        print(f"{ROUTES[r['scene']]:<11} {r['kpx']/n:4.0f} {n:6} {1000*n/r['ms']:6.1f}"
              f" {r['ms']/n:8.2f} {gpu:>8} {r['draw']/n:10.2f}")


def show(session, timeline=False):
    first = session[0]
    ready = next((r["age"] for r in session if r["event"] == "ready"), None)
    backend = session[-1]["backend"]
    events = [r["event"] for r in session if r["event"] not in ("start", "ready", "sample")]
    timing = "" if first["page"] == "benchmark" else f"first submit {ready if ready is not None else '-'} ms,"
    launch = [] if "standalone" not in first else ["standalone" if first["standalone"] else "tab"]
    print(first["utc"][:19], first["id"], first["build"], first["page"], backend, *launch,
          f"display {first['display']}kpx,", timing,
          sum(r["skipped"] for r in session), "skipped", *events)
    groups = defaultdict(list)
    for r in session:
        if r["page"] == "benchmark" and r["event"] == "ready":
            show_gpu(r["rows"], timeline)
            continue
        for row in r["rows"]:
            names = ROUTES if r["page"] == "benchmark" else SCENES
            key = f"{names[row['scene']]} {row['task']}"
            if timeline:
                key = f"{r['age']/1000:6.1f}s " + key
            groups[key].append(row)
    if not groups:
        return
    width = 21 if timeline else 13
    print(f"{'Scene':<{width}} frames   fps   p50   p95  worst    >50 update   draw  queue   kpx min-max   sizeΔ")
    for key, rows in groups.items():
        print(f"{key:<{width}}", summary(rows))


def main():
    parser = argparse.ArgumentParser(description="Review local Sunfold frame submissions. Times in ms, percentiles are bin ceilings.")
    parser.add_argument("--test", action="store_true", help="read isolated test sessions")
    parser.add_argument("--timeline", action="store_true", help="show individual windows")
    parser.add_argument("--benchmark", action="store_true", help="show only scripted benchmarks")
    parser.add_argument("--limit", type=int, default=3)
    parser.add_argument("--session", default="", help="session prefix")
    args = parser.parse_args()
    sessions = defaultdict(list)
    directory = ROOT / ("test" if args.test else "phone")
    for path in sorted(directory.glob("????-??-??.jsonl"), reverse=True):
        with path.open() as stream:
            for line in stream:
                try:
                    record = json.loads(line)
                except json.JSONDecodeError:
                    continue
                if args.benchmark and record["page"] != "benchmark":
                    continue
                if record["id"].startswith(args.session):
                    sessions[record["id"]].append(record)
    if not sessions:
        print("No matching sessions.")
    for session in sorted(sessions.values(), key=lambda s:s[-1]["utc"], reverse=True)[:args.limit]:
        show(sorted(session, key=lambda r:r["seq"]), args.timeline)


if __name__ == "__main__":
    main()
