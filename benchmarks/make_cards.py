#!/usr/bin/env python3
"""Render flat SVG benchmark cards for the README from benchmarks/results.json."""

from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
QUALITIES = ["low", "medium", "high"]
QUALITY_LABEL = {"low": "low · 854×480 @ 15 fps", "medium": "medium · 1280×720 @ 30 fps", "high": "high · 1920×1080 @ 60 fps"}

SANS = "Segoe UI, -apple-system, BlinkMacSystemFont, Helvetica, Arial, sans-serif"
MONO = "Cascadia Mono, Consolas, Menlo, monospace"
ORANGE = "#ff5a1f"
BLUE = "#58c4dd"
BG = "#0d1117"
PANEL = "#111823"
BORDER = "#21262d"
TEXT = "#e6edf3"
MUTED = "#8b949e"


def esc(text: object) -> str:
    return str(text).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def fmt_x(value: float) -> str:
    if value >= 100:
        return f"{value:.0f}×"
    if value >= 10:
        return f"{value:.1f}×"
    return f"{value:.2f}×"


def summary_card(res: dict) -> str:
    env, summary, startup = res["environment"], res["summary"], res["startup"]
    start_rs = startup["rsmanim_version"]["seconds_median"]
    start_py = startup["manim_version"]["seconds_median"]
    cells = [c for per_q in res["renders"].values() for c in per_q.values()]
    core_rss = [c["rsmanim"]["self_rss_mb_median"] for c in cells]
    manim_rss = [c["manim"]["peak_rss_mb_median"] for c in cells]
    stats = [
        (fmt_x(summary["geomean_speedup"]), "faster rendering", f"geomean over {summary['cells']} scene × quality renders"),
        (fmt_x(summary["memory_ratio_core_median"]), "less renderer memory", f"rsmanim core {min(core_rss):.0f}–{max(core_rss):.0f} MB vs {min(manim_rss):.0f}–{max(manim_rss):.0f} MB Manim"),
        (fmt_x(start_py / start_rs), "faster cold start", f"{start_rs * 1000:.0f} ms vs {start_py * 1000:.0f} ms (`--version`)"),
        (fmt_x(env["manim_venv_mb"] / env["rsmanim_binary_mb"]), "smaller install", f"{env['rsmanim_binary_mb']:.2f} MB binary vs {env['manim_venv_mb']:.0f} MB venv"),
    ]
    w, h = 1200, 168
    col = w / len(stats)
    parts = [
        f'<svg width="{w}" height="{h}" viewBox="0 0 {w} {h}" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="rsmanim vs Manim benchmark summary">',
        f'<rect x="1" y="1" width="{w - 2}" height="{h - 2}" rx="16" fill="{BG}" stroke="{BORDER}" stroke-width="2"/>',
    ]
    for i, (number, label, sub) in enumerate(stats):
        cx = col * i + col / 2
        parts.append(f'<text x="{cx:.0f}" y="74" text-anchor="middle" font-family="{SANS}" font-weight="800" font-size="52" fill="{ORANGE}">{esc(number)}</text>')
        parts.append(f'<text x="{cx:.0f}" y="106" text-anchor="middle" font-family="{SANS}" font-weight="600" font-size="20" fill="{TEXT}">{esc(label)}</text>')
        parts.append(f'<text x="{cx:.0f}" y="132" text-anchor="middle" font-family="{SANS}" font-size="13.5" fill="{MUTED}">{esc(sub)}</text>')
        if i:
            x = col * i
            parts.append(f'<line x1="{x:.0f}" y1="26" x2="{x:.0f}" y2="{h - 26}" stroke="{BORDER}" stroke-width="1.5"/>')
    parts.append("</svg>")
    return "\n".join(parts)


def speed_chart(res: dict) -> str:
    renders = res["renders"]
    scenes = list(renders.keys())
    w, left, right = 1200, 172, 168
    bar_area = w - left - right
    header_h, row_h, group_h = 54, 40, 30
    body_h = sum(group_h + row_h * len(scenes) for q in QUALITIES if any(q in renders[s] for s in scenes))
    h = header_h + body_h + 16
    max_seconds = max(
        max(cell["rsmanim"]["seconds_median"], cell["manim"]["seconds_median"])
        for s in scenes
        for cell in renders[s].values()
    )

    def bar(x0: float, y: float, seconds: float, color: str) -> str:
        width = max(2.0, bar_area * seconds / max_seconds)
        return f'<rect x="{x0:.1f}" y="{y:.1f}" width="{width:.1f}" height="11" rx="3" fill="{color}"/>'

    parts = [
        f'<svg width="{w}" height="{h}" viewBox="0 0 {w} {h}" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="Render wall time: rsmanim vs Manim">',
        f'<rect x="1" y="1" width="{w - 2}" height="{h - 2}" rx="16" fill="{BG}" stroke="{BORDER}" stroke-width="2"/>',
        f'<text x="26" y="34" font-family="{SANS}" font-weight="700" font-size="20" fill="{TEXT}">Render wall time — lower is better</text>',
        f'<rect x="{w - 352}" y="17" width="14" height="14" rx="3" fill="{ORANGE}"/>',
        f'<text x="{w - 332}" y="29" font-family="{SANS}" font-size="14" fill="{MUTED}">rsmanim (Rust)</text>',
        f'<rect x="{w - 208}" y="17" width="14" height="14" rx="3" fill="{BLUE}"/>',
        f'<text x="{w - 188}" y="29" font-family="{SANS}" font-size="14" fill="{MUTED}">Manim (Python)</text>',
    ]
    y = header_h
    for q in QUALITIES:
        present = [s for s in scenes if q in renders.get(s, {})]
        if not present:
            continue
        parts.append(f'<text x="26" y="{y + 14}" font-family="{MONO}" font-size="13.5" fill="{MUTED}" letter-spacing="0.5">{esc(QUALITY_LABEL[q].upper())}</text>')
        y += group_h
        for s in present:
            cell = renders[s][q]
            rs, py = cell["rsmanim"], cell["manim"]
            parts.append(f'<text x="26" y="{y + 17}" font-family="{SANS}" font-size="15" font-weight="600" fill="{TEXT}">{esc(s)}</text>')
            parts.append(bar(left, y + 6, rs["seconds_median"], ORANGE))
            parts.append(bar(left, y + 21, py["seconds_median"], BLUE))
            parts.append(
                f'<text x="{left + bar_area + 12}" y="{y + 17}" font-family="{MONO}" font-size="12.5" fill="{MUTED}">'
                f'{rs["seconds_median"]:.2f}s / {py["seconds_median"]:.2f}s</text>'
            )
            parts.append(
                f'<text x="{left + bar_area + 12}" y="{y + 32}" font-family="{MONO}" font-size="12.5" font-weight="700" fill="{ORANGE}">'
                f'{cell["speedup"]:.2f}× faster</text>'
            )
            y += row_h
    parts.append("</svg>")
    return "\n".join(parts)


def main() -> int:
    src = ROOT / "benchmarks" / "results.json"
    res = json.loads(src.read_text(encoding="utf-8"))
    ASSETS.mkdir(exist_ok=True)
    (ASSETS / "bench-summary.svg").write_text(summary_card(res), encoding="utf-8")
    (ASSETS / "bench-chart.svg").write_text(speed_chart(res), encoding="utf-8")
    print("wrote assets/bench-summary.svg and assets/bench-chart.svg")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
