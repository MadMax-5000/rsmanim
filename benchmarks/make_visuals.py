#!/usr/bin/env python3
"""Build the README benchmark dashboard pages from benchmarks/results.json.

Writes three HTML pages into ``benchmarks/cards/`` (Inter for labels,
Space Grotesk for numbers; fonts live in ``benchmarks/fonts/``):

  bench-summary.html   headline stat card (2400 px wide)
  bench-systems.html   footprint / cold start / renderer memory panels
  bench-chart.html     render wall time per scene and quality preset

Render them to PNG at 2400 px wide with any headless browser (full page,
transparent background) and save into ``assets/``:

    python -m http.server 8734 --bind 127.0.0.1 --directory benchmarks
    # http://127.0.0.1:8734/cards/bench-summary.html  -> assets/bench-summary.png
    # http://127.0.0.1:8734/cards/bench-systems.html  -> assets/bench-systems.png
    # http://127.0.0.1:8734/cards/bench-chart.html    -> assets/bench-chart.png
"""

from __future__ import annotations

import json
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parent.parent
BENCH = ROOT / "benchmarks"
CARDS = BENCH / "cards"
QUALITIES = ["low", "medium", "high"]
QUALITY_LABEL = {
    "low": ("LOW", "854 × 480 @ 15 fps"),
    "medium": ("MEDIUM", "1280 × 720 @ 30 fps"),
    "high": ("HIGH", "1920 × 1080 @ 60 fps"),
}

ORANGE = "#FF5A1F"
BLUE = "#58C4DD"

FONT_FACES = """
@font-face{font-family:"Inter";src:url("../fonts/Inter.woff2") format("woff2");font-weight:400 800;font-style:normal;font-display:block}
@font-face{font-family:"Space Grotesk";src:url("../fonts/SpaceGrotesk.woff2") format("woff2");font-weight:500 700;font-style:normal;font-display:block}
*{margin:0;padding:0;box-sizing:border-box}
html,body{background:transparent}
body{width:2400px;font-family:"Inter",sans-serif;color:#EDF2F7;-webkit-font-smoothing:antialiased;text-rendering:geometricPrecision}
.num{font-family:"Space Grotesk","Inter",sans-serif;font-variant-numeric:tabular-nums}
"""


def esc(text: object) -> str:
    return str(text).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def ratio(value: float) -> str:
    if value >= 100:
        return f"{value:.0f}×"
    if value >= 10:
        return f"{value:.1f}×"
    return f"{value:.2f}×"


def secs(value: float) -> str:
    return f"{value:.2f} s"


def commas(value: float) -> str:
    return f"{value:,.0f}"


def spread(values: list[float]) -> str:
    lo, hi = min(values), max(values)
    if round(lo) == round(hi):
        return f"{lo:.0f}"
    return f"{lo:.0f}–{hi:.0f}"


# --------------------------------------------------------------------------
# Summary card
# --------------------------------------------------------------------------

SUMMARY_CSS = """
.card{width:2400px;padding:42px 56px 32px;border-radius:36px;border:2px solid #1B2634;
  background:radial-gradient(1100px 560px at 8% -20%,rgba(255,90,31,.17),transparent 62%),
             radial-gradient(1100px 620px at 96% 130%,rgba(88,196,221,.10),transparent 60%),#0B1017}
.top{display:flex;justify-content:space-between;align-items:center}
.eyebrow{display:flex;align-items:center;gap:14px;font-weight:700;font-size:25px;letter-spacing:.12em;color:#9CAAB9}
.dot{width:14px;height:14px;border-radius:50%;background:#FF5A1F;display:inline-block}
.meta{font-weight:500;font-size:23px;color:#5E6C7B}
.kpis{display:grid;grid-template-columns:repeat(4,1fr);margin-top:28px}
.kpi{padding:0 40px;border-left:2px solid #1A2532}
.kpi:first-child{border-left:none;padding-left:0}
.kpi .num{font-weight:700;font-size:128px;line-height:.95;letter-spacing:-2px;color:#FF6A2B}
.kpi .label{font-weight:700;font-size:35px;margin-top:16px;color:#F3F7FB;letter-spacing:-.3px}
.kpi .cap{font-weight:500;font-size:23px;margin-top:8px;color:#8A99A9;line-height:1.35}
.foot{display:flex;justify-content:space-between;margin-top:30px;padding-top:20px;
  border-top:2px solid #17212E;font-weight:500;font-size:22px;color:#5E6C7B}
"""


def summary_html(res: dict) -> str:
    env, summary, startup = res["environment"], res["summary"], res["startup"]
    start_rs = startup["rsmanim_version"]["seconds_median"]
    start_py = startup["manim_version"]["seconds_median"]
    cells = [c for per_q in res["renders"].values() for c in per_q.values()]
    core = [c["rsmanim"]["self_rss_mb_median"] for c in cells]
    manim = [c["manim"]["peak_rss_mb_median"] for c in cells]

    stats = [
        (
            ratio(summary["geomean_speedup"]),
            "faster rendering",
            f"geometric mean over {summary['cells']} scene × quality renders",
        ),
        (
            ratio(summary["memory_ratio_core_median"]),
            "less renderer memory",
            f"rsmanim core {spread(core)} MB vs {spread(manim)} MB",
        ),
        (
            ratio(start_py / start_rs),
            "faster cold start",
            f"{start_rs * 1000:.0f} ms vs {commas(start_py * 1000)} ms (rsmanim --version)",
        ),
        (
            ratio(env["manim_venv_mb"] / env["rsmanim_binary_mb"]),
            "smaller install",
            f"{env['rsmanim_binary_mb']:.2f} MB binary vs {env['manim_venv_mb']:.1f} MB Python venv",
        ),
    ]
    kpis = "\n".join(
        f'<div class="kpi"><div class="num">{esc(v)}</div>'
        f'<div class="label">{esc(label)}</div>'
        f'<div class="cap">{esc(cap)}</div></div>'
        for v, label, cap in stats
    )
    return f"""<!doctype html>
<html><head><meta charset="utf-8"><title>rsmanim benchmark summary</title>
<style>{FONT_FACES}{SUMMARY_CSS}</style></head>
<body>
<div class="card">
  <div class="top">
    <div class="eyebrow"><span class="dot"></span>BENCHMARK · rsmanim 0.1.0 vs Manim Community {esc(env['manim_version'])}</div>
    <div class="meta">Windows 11 · Intel Core i5-1035G1 (4c / 8t) · {env['ram_gb']} GB RAM · medians of {res['runs']} runs</div>
  </div>
  <div class="kpis">
{kpis}
  </div>
  <div class="foot">
    <span>4 scenes × 3 quality presets = 12 renders · MP4 encoding included on both sides</span>
    <span>Renderer memory = rsmanim's own process; MP4 adds its ffmpeg child (see README)</span>
  </div>
</div>
</body></html>
"""


# --------------------------------------------------------------------------
# Systems card: install footprint, cold start, peak renderer memory
# --------------------------------------------------------------------------

SYSTEMS_CSS = """
.grid{width:2400px;display:grid;grid-template-columns:repeat(3,1fr);gap:36px}
.panel{padding:36px 40px 32px;border-radius:32px;border:2px solid #1B2634;display:flex;flex-direction:column;min-height:640px;
  background:radial-gradient(560px 300px at 10% -10%,rgba(255,90,31,.12),transparent 60%),#0C1219}
.panel.blue{background:radial-gradient(560px 300px at 10% -10%,rgba(88,196,221,.10),transparent 60%),#0C1219}
.panel.gold{background:radial-gradient(560px 300px at 10% -10%,rgba(247,217,111,.09),transparent 60%),#0C1219}
.eyebrow{font-weight:700;font-size:24px;letter-spacing:.13em;color:#8D9CAD;text-transform:uppercase}
.bigrow{display:flex;align-items:flex-end;gap:22px;margin-top:22px}
.bignum{font-family:"Space Grotesk","Inter",sans-serif;font-variant-numeric:tabular-nums;font-weight:700;
  font-size:112px;line-height:.9;letter-spacing:-2px;color:#FF6A2B;white-space:nowrap}
.bignum .unit{font-size:46px;font-weight:600;color:#FF9770;margin-left:8px;letter-spacing:0}
.pill{font-family:"Space Grotesk","Inter",sans-serif;font-weight:700;font-size:33px;color:#FFD7C4;
  background:#23140D;border:2px solid #6B341B;border-radius:999px;padding:7px 20px 9px;margin-bottom:8px;white-space:nowrap}
.pill.blue{color:#C9F0FA;background:#0F2027;border-color:#235A6B}
.pill.gold{color:#FBEDB8;background:#201C0E;border-color:#6A5A22}
.sub{font-weight:500;font-size:25px;color:#93A2B2;margin-top:16px;line-height:1.38}
.bars{margin-top:32px;display:flex;flex-direction:column;gap:26px}
.barrow{display:grid;grid-template-columns:206px 1fr 134px;align-items:center;column-gap:16px}
.barlabel{display:flex;align-items:center;gap:10px;font-weight:600;font-size:27px;color:#DCE6F0;white-space:nowrap}
.sw{width:15px;height:15px;border-radius:5px;display:inline-block;flex:none}
.sw.orange{background:#FF5A1F}
.sw.blue{background:#58C4DD}
.sw.blue-dim{background:#2E7484}
.track{height:24px;border-radius:12px;background:#131B25;overflow:hidden}
.fill{height:100%;border-radius:12px}
.fill.orange{background:linear-gradient(90deg,#FF8A4C,#FF5A1F)}
.fill.blue{background:linear-gradient(90deg,#7ED6EB,#3FA9C4)}
.fill.blue-dim{background:linear-gradient(90deg,#3E8FA5,#2A6E83)}
.barval{font-family:"Space Grotesk","Inter",sans-serif;font-variant-numeric:tabular-nums;font-weight:600;
  font-size:32px;color:#EAF0F6;text-align:right;white-space:nowrap}
.foot{margin-top:auto;padding-top:24px;border-top:2px solid #17212E;font-weight:500;font-size:22px;line-height:1.45;color:#71808F}
.foot b{color:#A9B6C4;font-weight:600}
"""


def systems_html(res: dict) -> str:
    env, startup, renders = res["environment"], res["startup"], res["renders"]

    # panel 1: install footprint
    bin_mb = env["rsmanim_binary_mb"]
    venv_mb = env["manim_venv_mb"]
    install_ratio = venv_mb / bin_mb

    # panel 2: cold start
    rs_ms = startup["rsmanim_version"]["seconds_median"] * 1000
    py_ms = startup["manim_version"]["seconds_median"] * 1000
    imp_ms = startup["python_import_manim"]["seconds_median"] * 1000
    start_ratio = py_ms / rs_ms
    start_max = max(py_ms, imp_ms)

    # panel 3: peak renderer memory at 1080p60
    high_cells = [renders[s]["high"] for s in renders]
    rs_core_hi = median(c["rsmanim"]["self_rss_mb_median"] for c in high_cells)
    py_hi = median(c["manim"]["peak_rss_mb_median"] for c in high_cells)
    all_cells = [c for per_q in renders.values() for c in per_q.values()]
    core_all = [c["rsmanim"]["self_rss_mb_median"] for c in all_cells]
    py_all = [c["manim"]["peak_rss_mb_median"] for c in all_cells]
    tree_hi = [c["rsmanim"]["peak_rss_mb_median"] for c in high_cells]
    mem_ratio = py_hi / max(rs_core_hi, 1e-6)

    def pct(value: float, maximum: float) -> float:
        return max(0.0, min(100.0, value / maximum * 100.0))

    def barrow(label: str, swatch: str, fill: str, width: float, value: str) -> str:
        return (
            f'<div class="barrow"><div class="barlabel"><span class="sw {swatch}"></span>{esc(label)}</div>'
            f'<div class="track"><div class="fill {fill}" style="width:{width:.2f}%;min-width:14px"></div></div>'
            f'<div class="barval">{esc(value)}</div></div>'
        )

    panel_install = f"""
<div class="panel">
  <div class="eyebrow">Install footprint</div>
  <div class="bigrow"><div class="bignum">{bin_mb:.2f}<span class="unit">MB</span></div><div class="pill">{esc(ratio(install_ratio))} smaller</div></div>
  <div class="sub">rsmanim ships as one binary with one Rust crate (<span style="font-family:'Space Grotesk';white-space:nowrap">tiny-skia</span>).</div>
  <div class="bars">
    {barrow("rsmanim", "orange", "orange", pct(bin_mb, venv_mb), f"{bin_mb:.2f} MB")}
    {barrow("Manim", "blue", "blue", 100.0, f"{venv_mb:.1f} MB")}
  </div>
  <div class="foot"><b>Manim:</b> {env['venv_distributions']} Python distributions in a {venv_mb:.1f} MB virtualenv, plus Python 3.12 and a native Cairo / Pango stack.</div>
</div>"""

    panel_start = f"""
<div class="panel blue">
  <div class="eyebrow">Cold start · --version</div>
  <div class="bigrow"><div class="bignum">{rs_ms:.0f}<span class="unit">ms</span></div><div class="pill blue">{esc(ratio(start_ratio))} faster</div></div>
  <div class="sub">rsmanim boots instantly — there is no interpreter, NumPy or Cairo to import.</div>
  <div class="bars">
    {barrow("rsmanim", "orange", "orange", pct(rs_ms, start_max), f"{rs_ms:.0f} ms")}
    {barrow("Manim", "blue", "blue", pct(py_ms, start_max), f"{commas(py_ms)} ms")}
    {barrow("import manim", "blue-dim", "blue-dim", pct(imp_ms, start_max), f"{commas(imp_ms)} ms")}
  </div>
  <div class="foot"><b>Median of 7 launches</b> (<span style="font-family:'Space Grotesk'">rsmanim --version</span> vs <span style="font-family:'Space Grotesk'">python -m manim --version</span>). Importing Manim alone takes {commas(imp_ms)} ms.</div>
</div>"""

    panel_mem = f"""
<div class="panel gold">
  <div class="eyebrow">Peak renderer memory</div>
  <div class="bigrow"><div class="bignum">{rs_core_hi:.0f}<span class="unit">MB</span></div><div class="pill gold">{esc(ratio(mem_ratio))} less</div></div>
  <div class="sub">rsmanim's own peak RSS at 1080p60 — and {spread(core_all)} MB across all 12 benchmark cells.</div>
  <div class="bars">
    {barrow("rsmanim", "orange", "orange", pct(rs_core_hi, py_hi), f"{rs_core_hi:.0f} MB")}
    {barrow("Manim", "blue", "blue", 100.0, f"{py_hi:.0f} MB")}
  </div>
  <div class="foot"><b>Manim</b> runs its libav encoder in-process ({spread(py_all)} MB across all cells). <b>rsmanim</b> pipes frames to an ffmpeg child, so its full process tree reaches {spread(tree_hi)} MB at 1080p60 while the core stays at {rs_core_hi:.0f} MB. PNG-frame output skips ffmpeg.</div>
</div>"""

    return f"""<!doctype html>
<html><head><meta charset="utf-8"><title>rsmanim benchmark: footprint, startup, memory</title>
<style>{FONT_FACES}{SYSTEMS_CSS}</style></head>
<body>
<div class="grid">{panel_install}{panel_start}{panel_mem}
</div>
</body></html>
"""


# --------------------------------------------------------------------------
# Render wall-time chart
# --------------------------------------------------------------------------

CHART_CSS = """
.wrap{width:2400px;padding:50px 56px 44px;border-radius:36px;border:2px solid #1B2634;
  background:radial-gradient(1200px 700px at 6% -12%,rgba(255,90,31,.13),transparent 60%),
             radial-gradient(1100px 700px at 98% 108%,rgba(88,196,221,.09),transparent 58%),#0B1017}
.head{display:flex;justify-content:space-between;align-items:flex-end;padding-bottom:32px;border-bottom:2px solid #17212E}
.title{font-family:"Space Grotesk","Inter",sans-serif;font-weight:700;font-size:76px;letter-spacing:-1.5px;line-height:1;color:#F3F7FB}
.subtitle{font-weight:500;font-size:26px;color:#8B9AAB;margin-top:16px}
.legend{display:flex;gap:38px;align-items:center;padding-bottom:6px}
.lg{display:flex;align-items:center;gap:14px;font-weight:600;font-size:28px;color:#C9D5E1}
.lg i{width:20px;height:20px;border-radius:6px;display:inline-block}
.lg i.rs{background:linear-gradient(90deg,#FF8A4C,#FF5A1F)}
.lg i.py{background:linear-gradient(90deg,#7ED6EB,#3FA9C4)}
section{padding-top:34px}
section + section{margin-top:22px;border-top:2px solid #151F2B}
.sechead{display:flex;align-items:center;gap:22px;margin-bottom:8px}
.badge{font-weight:700;font-size:23px;letter-spacing:.14em;color:#FFB48F;background:#24160F;border:2px solid #603220;border-radius:999px;padding:7px 20px 8px}
.secmeta{font-weight:500;font-size:27px;color:#94A3B4}
.secscale{margin-left:auto;font-weight:500;font-size:23px;color:#5D6C7B}
.row{display:grid;grid-template-columns:390px 1fr 440px;column-gap:40px;align-items:center;padding:17px 0;border-bottom:2px solid rgba(255,255,255,.035)}
.scene{font-weight:600;font-size:37px;color:#EDF2F7;letter-spacing:-.2px}
.frames{font-weight:500;font-size:23px;color:#63717F;margin-top:5px}
.barcell{position:relative;display:flex;flex-direction:column;gap:9px;justify-content:center}
.guide{position:absolute;top:-8px;bottom:-8px;width:2px;background:rgba(255,255,255,.055)}
.bar{height:26px;border-radius:13px;min-width:8px}
.bar.rs{background:linear-gradient(90deg,#FF8A4C,#FF5A1F)}
.bar.py{background:linear-gradient(90deg,#7ED6EB,#3FA9C4)}
.right{display:flex;flex-direction:column;gap:3px}
.spd{font-family:"Space Grotesk","Inter",sans-serif;font-variant-numeric:tabular-nums;font-weight:700;font-size:44px;color:#FF6A2B;letter-spacing:-.5px}
.spdw{font-weight:600;font-size:24px;color:#9CAAB9;margin-left:8px}
.times{font-weight:500;font-size:24px;color:#7C8B9B}
.times .num{font-weight:600;font-size:28px;color:#D7E2ED}
.tickrow{display:grid;grid-template-columns:390px 1fr 440px;column-gap:40px;padding-top:12px}
.ticks{position:relative;height:32px}
.ticks span{position:absolute;top:0;transform:translateX(-50%);font-family:"Space Grotesk","Inter",sans-serif;
  font-variant-numeric:tabular-nums;font-weight:500;font-size:23px;color:#5D6C7B;white-space:nowrap}
.ticks span:first-child{transform:translateX(0)}
.ticks span:last-child{transform:translateX(-100%)}
"""


def tick(value: float) -> str:
    if value <= 0:
        return "0 s"
    return f"{value:.2f} s"


def chart_html(res: dict) -> str:
    renders = res["renders"]
    sections = []
    for quality in QUALITIES:
        cells = {scene: renders[scene][quality] for scene in renders if quality in renders[scene]}
        if not cells:
            continue
        section_max = max(
            max(c["rsmanim"]["seconds_median"], c["manim"]["seconds_median"]) for c in cells.values()
        )
        frames = [c["rsmanim"]["frames"] for c in cells.values()]
        badge, res_fps = QUALITY_LABEL[quality]
        rows = []
        for scene, c in cells.items():
            rs, py = c["rsmanim"], c["manim"]
            w_rs = max(0.0, min(100.0, rs["seconds_median"] / section_max * 100.0))
            w_py = max(0.0, min(100.0, py["seconds_median"] / section_max * 100.0))
            rows.append(
                f"""<div class="row">
  <div><div class="scene">{esc(scene)}</div><div class="frames">{c['rsmanim']['frames']} frames</div></div>
  <div class="barcell">
    <div class="guide" style="left:25%"></div><div class="guide" style="left:50%"></div>
    <div class="guide" style="left:75%"></div><div class="guide" style="left:100%"></div>
    <div class="bar rs" style="width:{w_rs:.2f}%"></div>
    <div class="bar py" style="width:{w_py:.2f}%"></div>
  </div>
  <div class="right">
    <div><span class="spd">{ratio(c['speedup'])}</span><span class="spdw">faster</span></div>
    <div class="times">rsmanim <span class="num">{secs(rs['seconds_median'])}</span> · Manim <span class="num">{secs(py['seconds_median'])}</span></div>
  </div>
</div>"""
            )
        ticks = "".join(
            f'<span style="left:{frac * 100:.0f}%">{tick(section_max * frac)}</span>'
            for frac in (0.0, 0.25, 0.5, 0.75, 1.0)
        )
        sections.append(
            f"""<section>
  <div class="sechead">
    <div class="badge">{esc(badge)}</div>
    <div class="secmeta">{esc(res_fps)} · {min(frames)}–{max(frames)} frames per scene</div>
    <div class="secscale">bars scaled to this section's slowest render ({secs(section_max)})</div>
  </div>
{''.join(rows)}
  <div class="tickrow"><div></div><div class="ticks">{ticks}</div><div></div></div>
</section>"""
        )

    return f"""<!doctype html>
<html><head><meta charset="utf-8"><title>rsmanim vs Manim: render wall time</title>
<style>{FONT_FACES}{CHART_CSS}</style></head>
<body>
<div class="wrap">
  <div class="head">
    <div>
      <div class="title">Render wall time</div>
      <div class="subtitle">Lower is better · seconds from process start to final MP4 on disk · median of {res['runs']} runs · MP4 encoding included</div>
    </div>
    <div class="legend">
      <div class="lg"><i class="rs"></i>rsmanim (Rust)</div>
      <div class="lg"><i class="py"></i>Manim {esc(res['environment']['manim_version'])} (Python)</div>
    </div>
  </div>
{''.join(sections)}
</div>
</body></html>
"""


def main() -> int:
    res = json.loads((BENCH / "results.json").read_text(encoding="utf-8"))
    CARDS.mkdir(exist_ok=True)
    (CARDS / "bench-summary.html").write_text(summary_html(res), encoding="utf-8")
    (CARDS / "bench-systems.html").write_text(systems_html(res), encoding="utf-8")
    (CARDS / "bench-chart.html").write_text(chart_html(res), encoding="utf-8")
    print("wrote benchmarks/cards/bench-{summary,systems,chart}.html")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
