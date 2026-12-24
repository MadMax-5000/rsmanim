#!/usr/bin/env python3
"""Benchmark rsmanim (Rust) against Manim Community (Python) on identical scenes.

Setup (from the repository root):

    uv venv benchmarks/.venv
    uv pip install --python benchmarks/.venv/Scripts/python.exe manim psutil   # Linux/macOS: bin/python
    cargo build --release

Run:

    python benchmarks/run_bench.py                 # full matrix, 3 runs each
    python benchmarks/run_bench.py --runs 1 --qualities medium
    python benchmarks/run_bench.py --json benchmarks/results.json --markdown benchmarks/results.md

The script measures, for both tools:
  * install footprint (binary size vs virtualenv size + distribution count)
  * cold start (`--version`, and `python -c "import manim"`)
  * end-to-end render wall time, peak process-tree RSS and output MP4 size for
    every scene x quality preset
  * frames/second throughput from each render

Manim is rendered with its default encoder settings; rsmanim encodes with
libx264 CRF 18 (see src/render.rs). Both write to fresh temporary directories
so nothing is cached between runs.
"""

from __future__ import annotations

import argparse
import json
import os
import platform
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import psutil

ROOT = Path(__file__).resolve().parent.parent
BENCH = ROOT / "benchmarks"
VENV = BENCH / ".venv"
IS_WIN = os.name == "nt"
VENV_PY = VENV / ("Scripts/python.exe" if IS_WIN else "bin/python")
MANIM_SCENES = BENCH / "manim_scenes.py"
RSMANIM = ROOT / "target" / "release" / ("rsmanim.exe" if IS_WIN else "rsmanim")

SCENES = [
    ("hello", "Hello"),
    ("graph", "Graph"),
    ("orbit", "Orbit"),
    ("square_to_circle", "SquareToCircle"),
]
QUALITIES = ["low", "medium", "high"]
QUALITY_FLAGS = {"low": "-ql", "medium": "-qm", "high": "-qh"}
QUALITY_INFO = {  # width, height, fps (Manim presets, mirrored by rsmanim)
    "low": (854, 480, 15),
    "medium": (1280, 720, 30),
    "high": (1920, 1080, 60),
}
SCENE_DURATION = {"hello": 6.2, "graph": 4.9, "orbit": 4.8, "square_to_circle": 3.5}


def vram_mb(nbytes: int) -> float:
    return nbytes / (1024 * 1024)


def run_measured(cmd: list[str], cwd: Path, sample_interval: float = 0.01):
    """Run ``cmd`` and poll its whole process tree for peak RSS (MiB)."""
    start = time.perf_counter()
    proc = subprocess.Popen(
        cmd, cwd=str(cwd), stdout=subprocess.DEVNULL, stderr=subprocess.PIPE
    )
    try:
        root = psutil.Process(proc.pid)
    except psutil.Error:
        root = None
    peak = 0
    self_peak = 0
    while proc.poll() is None:
        if root is not None:
            own = 0
            rss = 0
            try:
                own = root.memory_info().rss
                rss = own
                for child in root.children(recursive=True):
                    try:
                        rss += child.memory_info().rss
                    except psutil.Error:
                        pass
            except psutil.Error:
                pass
            peak = max(peak, rss)
            self_peak = max(self_peak, own)
        time.sleep(sample_interval)
    elapsed = time.perf_counter() - start
    stderr = proc.stderr.read().decode("utf-8", "replace") if proc.stderr else ""
    return {
        "seconds": elapsed,
        "peak_rss_mb": vram_mb(peak),
        "self_rss_mb": vram_mb(self_peak),
        "returncode": proc.returncode,
        "stderr": stderr.strip(),
    }


def run_quick(cmd: list[str], cwd: Path, runs: int = 7):
    """Median wall time of a short command (startup measurements)."""
    times = []
    out = ""
    for _ in range(runs):
        t0 = time.perf_counter()
        res = subprocess.run(
            cmd, cwd=str(cwd), stdout=subprocess.PIPE, stderr=subprocess.STDOUT
        )
        times.append(time.perf_counter() - t0)
        out = res.stdout.decode("utf-8", "replace").strip()
        if res.returncode != 0:
            raise RuntimeError(f"command failed: {' '.join(cmd)}\n{out}")
    return {"seconds_median": statistics.median(times), "runs": runs, "output": out}


def find_mp4(media_dir: Path) -> Path | None:
    """Locate the final scene MP4 inside a Manim media directory."""
    candidates = [
        p
        for p in media_dir.rglob("*.mp4")
        if "partial_movie_files" not in p.parts and "Tex" not in p.parts
    ]
    if not candidates:
        return None
    candidates.sort(key=lambda p: p.stat().st_size, reverse=True)
    return candidates[0]


def dir_size_mb(path: Path) -> float:
    total = 0
    for p in path.rglob("*"):
        if p.is_file():
            try:
                total += p.stat().st_size
            except OSError:
                pass
    return vram_mb(total)


def rsmanim_cmd(scene: str, quality: str, out: Path) -> list[str]:
    return [str(RSMANIM), "render", scene, "-q", quality, "-o", str(out)]


def manim_cmd(scene_class: str, quality: str, media_dir: Path) -> list[str]:
    return [
        str(VENV_PY),
        "-m",
        "manim",
        "render",
        QUALITY_FLAGS[quality],
        "--disable_caching",
        "--progress_bar",
        "none",
        "-v",
        "warning",
        "--media_dir",
        str(media_dir),
        "-o",
        "out",
        str(MANIM_SCENES),
        scene_class,
    ]


def check_tools() -> None:
    missing = []
    if not RSMANIM.exists():
        missing.append(f"{RSMANIM} (run `cargo build --release`)")
    if not VENV_PY.exists():
        missing.append(f"{VENV_PY} (create benchmarks/.venv with uv)")
    for m in missing:
        print(f"missing: {m}", file=sys.stderr)
    if missing:
        raise SystemExit(2)


def measure_environment() -> dict:
    import importlib.metadata as md

    info = {
        "platform": platform.platform(),
        "processor": platform.processor() or platform.machine(),
        "cpu_count": psutil.cpu_count(logical=False),
        "cpu_count_logical": psutil.cpu_count(logical=True),
        "ram_gb": round(psutil.virtual_memory().total / (1024**3), 1),
        "python": platform.python_version(),
        "rsmanim_binary_mb": round(vram_mb(RSMANIM.stat().st_size), 3),
        "manim_venv_mb": round(dir_size_mb(VENV), 1),
    }
    try:
        import manim  # noqa: F401  (only available if run with the venv interpreter)
    except ImportError:
        manim = None
    info["manim_version"] = getattr(manim, "__version__", None) if manim else None
    info["venv_distributions"] = None
    return info


def query_venv() -> dict:
    """Ask the benchmark venv for its Manim version and installed distributions."""
    code = (
        "import json, importlib.metadata as md, manim; "
        "print(json.dumps({'manim_version': manim.__version__, "
        "'distributions': len(list(md.distributions()))}))"
    )
    res = subprocess.run(
        [str(VENV_PY), "-c", code], capture_output=True, text=True, check=True
    )
    return json.loads(res.stdout.strip().splitlines()[-1])


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runs", type=int, default=3, help="timed runs per cell (median reported)")
    parser.add_argument("--scenes", nargs="+", default=[s[0] for s in SCENES])
    parser.add_argument("--qualities", nargs="+", default=QUALITIES, choices=QUALITIES)
    parser.add_argument("--json", type=Path, default=BENCH / "results.json")
    parser.add_argument("--markdown", type=Path, default=None)
    parser.add_argument("--skip-startup", action="store_true")
    parser.add_argument("--skip-renders", action="store_true")
    args = parser.parse_args()

    check_tools()
    env = measure_environment()
    venv_info = query_venv()
    env.update(venv_info)
    env["venv_distributions"] = venv_info["distributions"]
    print(f"platform: {env['platform']} | cpus: {env['cpu_count']}c/{env['cpu_count_logical']}t | "
          f"ram: {env['ram_gb']} GB | manim {env['manim_version']} | "
          f"rsmanim binary {env['rsmanim_binary_mb']} MB | venv {env['manim_venv_mb']} MB")

    results = {"environment": env, "startup": {}, "renders": {}, "runs": args.runs}
    scenes = [s for s in SCENES if s[0] in args.scenes]
    temp_root = Path(tempfile.mkdtemp(prefix="rsmanim-bench-"))

    try:
        # --- renders -------------------------------------------------------
        if not args.skip_renders:
            # one warm-up per tool
            warm = temp_root / "warmup"
            run_measured(rsmanim_cmd("square_to_circle", "low", warm / "warm.mp4"), ROOT)
            run_measured(manim_cmd("SquareToCircle", "low", warm / "manim"), ROOT)

            for scene, scene_class in scenes:
                duration = SCENE_DURATION[scene]
                for quality in args.qualities:
                    fps = QUALITY_INFO[quality][2]
                    frames = round(duration * fps)
                    cell = {}
                    for tool in ("rsmanim", "manim"):
                        times, peaks, self_peaks, sizes = [], [], [], []
                        cell_dir = temp_root / f"{scene}-{quality}-{tool}"
                        cell_dir.mkdir(parents=True, exist_ok=True)
                        for i in range(args.runs):
                            if tool == "rsmanim":
                                out = cell_dir / f"run{i}.mp4"
                                cmd = rsmanim_cmd(scene, quality, out)
                            else:
                                media = cell_dir / f"media{i}"
                                cmd = manim_cmd(scene_class, quality, media)
                            res = run_measured(cmd, ROOT)
                            if res["returncode"] != 0:
                                raise RuntimeError(
                                    f"{tool} failed for {scene}/{quality}:\n{res['stderr']}"
                                )
                            if tool == "manim":
                                out = find_mp4(cell_dir / f"media{i}")
                                if out is None:
                                    raise RuntimeError(
                                        f"no output video for manim {scene}/{quality}"
                                    )
                            times.append(res["seconds"])
                            peaks.append(res["peak_rss_mb"])
                            self_peaks.append(res["self_rss_mb"])
                            sizes.append(out.stat().st_size)
                        cell[tool] = {
                            "seconds": times,
                            "seconds_median": statistics.median(times),
                            "peak_rss_mb": peaks,
                            "peak_rss_mb_median": statistics.median(peaks),
                            "self_rss_mb_median": statistics.median(self_peaks),
                            "output_bytes": sizes,
                            "output_kb_median": round(statistics.median(sizes) / 1024, 1),
                            "frames": frames,
                        }
                    rs, py = cell["rsmanim"], cell["manim"]
                    cell["speedup"] = py["seconds_median"] / rs["seconds_median"]
                    cell["rsmanim"]["fps"] = rs["frames"] / rs["seconds_median"]
                    cell["manim"]["fps"] = py["frames"] / py["seconds_median"]
                    results["renders"].setdefault(scene, {})[quality] = cell
                    print(
                        f"{scene:16s} {quality:6s}  rsmanim {rs['seconds_median']:6.2f}s "
                        f"({rs['fps']:5.1f} fps, core {rs['self_rss_mb_median']:4.0f} MB, "
                        f"tree {rs['peak_rss_mb_median']:4.0f} MB)  "
                        f"manim {py['seconds_median']:6.2f}s ({py['fps']:5.1f} fps, "
                        f"{py['peak_rss_mb_median']:4.0f} MB)  speedup {cell['speedup']:5.2f}x"
                    )

        # --- startup (after renders so the machine is warm and quiet) ------
        if not args.skip_startup:
            startup = {
                "rsmanim_version": run_quick([str(RSMANIM), "--version"], ROOT),
                "manim_version": run_quick([str(VENV_PY), "-m", "manim", "--version"], ROOT),
                "python_import_manim": run_quick(
                    [str(VENV_PY), "-c", "import manim"], ROOT, runs=5
                ),
            }
            results["startup"] = startup
            for key, val in startup.items():
                print(f"startup {key}: {val['seconds_median'] * 1000:.0f} ms")
    finally:
        shutil.rmtree(temp_root, ignore_errors=True)

    # --- summary ------------------------------------------------------------
    if results["renders"]:
        cells = [
            cell
            for per_q in results["renders"].values()
            for cell in per_q.values()
        ]
        speedups = [c["speedup"] for c in cells]
        mem_ratios = [
            c["manim"]["peak_rss_mb_median"] / max(c["rsmanim"]["peak_rss_mb_median"], 1e-6)
            for c in cells
        ]
        mem_self_ratios = [
            c["manim"]["peak_rss_mb_median"] / max(c["rsmanim"]["self_rss_mb_median"], 1e-6)
            for c in cells
        ]
        results["summary"] = {
            "cells": len(cells),
            "speedup_min": min(speedups),
            "speedup_median": statistics.median(speedups),
            "speedup_max": max(speedups),
            "geomean_speedup": statistics.geometric_mean(speedups),
            "memory_ratio_median": statistics.median(mem_ratios),
            "memory_ratio_core_median": statistics.median(mem_self_ratios),
        }
        print(
            f"\nspeedup over {len(cells)} cells: min {min(speedups):.2f}x, "
            f"median {statistics.median(speedups):.2f}x, max {max(speedups):.2f}x, "
            f"geomean {results['summary']['geomean_speedup']:.2f}x; "
            f"median memory ratio (process tree) {statistics.median(mem_ratios):.2f}x, "
            f"median memory ratio (rsmanim core only) {statistics.median(mem_self_ratios):.2f}x"
        )

    if args.json:
        args.json.write_text(json.dumps(results, indent=2), encoding="utf-8")
        print(f"wrote {args.json}")

    if args.markdown:
        args.markdown.write_text(render_markdown(results), encoding="utf-8")
        print(f"wrote {args.markdown}")
    return 0


def render_markdown(results: dict) -> str:
    env = results["environment"]
    lines: list[str] = []
    lines.append("## Environment\n")
    lines.append(f"- Platform: {env['platform']}")
    lines.append(f"- CPU: {env['cpu_count']} cores / {env['cpu_count_logical']} threads")
    lines.append(f"- RAM: {env['ram_gb']} GB")
    lines.append(f"- Manim (Python): {env['manim_version']}")
    lines.append(
        f"- rsmanim binary: {env['rsmanim_binary_mb']} MB, {env['venv_distributions']} Python "
        f"distributions / {env['manim_venv_mb']} MB in the Manim virtualenv"
    )
    lines.append(f"- Timed runs per cell: {results['runs']} (median reported)\n")

    if results["startup"]:
        lines.append("## Startup\n")
        lines.append("| Command | Time |")
        lines.append("| --- | ---: |")
        names = {
            "rsmanim_version": "`rsmanim --version`",
            "manim_version": "`python -m manim --version`",
            "python_import_manim": "`python -c \"import manim\"`",
        }
        for key, val in results["startup"].items():
            lines.append(f"| {names.get(key, key)} | {val['seconds_median'] * 1000:.0f} ms |")
        lines.append("")

    if results["renders"]:
        lines.append("## Render wall time (seconds, median)\n")
        lines.append("| Scene | Quality | Frames | rsmanim | Manim | Speedup |")
        lines.append("| --- | --- | ---: | ---: | ---: | ---: |")
        for scene, per_q in results["renders"].items():
            for quality, cell in per_q.items():
                lines.append(
                    f"| {scene} | {quality} | {cell['rsmanim']['frames']} | "
                    f"{cell['rsmanim']['seconds_median']:.2f} s | "
                    f"{cell['manim']['seconds_median']:.2f} s | {cell['speedup']:.2f}x |"
                )
        lines.append("")
        lines.append("## Throughput (frames per second, median)\n")
        lines.append("| Scene | Quality | rsmanim | Manim | Speedup |")
        lines.append("| --- | --- | ---: | ---: | ---: |")
        for scene, per_q in results["renders"].items():
            for quality, cell in per_q.items():
                lines.append(
                    f"| {scene} | {quality} | {cell['rsmanim']['fps']:.1f} | "
                    f"{cell['manim']['fps']:.1f} | "
                    f"{cell['rsmanim']['fps'] / cell['manim']['fps']:.2f}x |"
                )
        lines.append("")
        lines.append("## Peak memory (MiB, median of sampled peak RSS)\n")
        lines.append("| Scene | Quality | rsmanim (own process) | rsmanim + ffmpeg child | Manim | Manim / rsmanim own |")
        lines.append("| --- | --- | ---: | ---: | ---: | ---: |")
        for scene, per_q in results["renders"].items():
            for quality, cell in per_q.items():
                rs_own = cell["rsmanim"]["self_rss_mb_median"]
                rs_tree = cell["rsmanim"]["peak_rss_mb_median"]
                py = cell["manim"]["peak_rss_mb_median"]
                lines.append(
                    f"| {scene} | {quality} | {rs_own:.0f} | {rs_tree:.0f} | {py:.0f} | "
                    f"{py / max(rs_own, 1e-6):.1f}x |"
                )
        lines.append("")
        lines.append("## Output MP4 size (KiB, median)\n")
        lines.append("| Scene | Quality | rsmanim | Manim |")
        lines.append("| --- | --- | ---: | ---: |")
        for scene, per_q in results["renders"].items():
            for quality, cell in per_q.items():
                lines.append(
                    f"| {scene} | {quality} | {cell['rsmanim']['output_kb_median']:.1f} | "
                    f"{cell['manim']['output_kb_median']:.1f} |"
                )
        lines.append("")
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    raise SystemExit(main())
