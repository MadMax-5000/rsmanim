<div align="center">

# Crabim 🦀

**Manim's ideas, native Rust speed.**

A fast, pure-Rust math animation engine inspired by
[Manim Community Edition](https://github.com/ManimCommunity/manim).
Cubic-Bézier mobjects, Manim's animation semantics and easing curves, a scene
timeline, and a pure-Rust rasterizer — in one binary, with no Python, NumPy,
Cairo, Pango or LaTeX runtime.

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust: 1.82+](https://img.shields.io/badge/rust-1.82%2B-orange.svg)](#quick-start)
[![Pure Rust](https://img.shields.io/badge/dependencies-tiny--skia%20only-brightgreen.svg)](#how-it-works)

<img src="docs/preview-graph.png" width="720" alt="Crabim rendering sine and parabola plots on Manim-style axes">

<sub><code>crabim render graph</code> — axes, ticks and two function plots, rendered to 1280×720 H.264</sub>

</div>

---

## Why Crabim?

Manim is brilliant at what it does, but every render drags along a Python
interpreter, NumPy, Cairo, Pango and friends. Crabim keeps the mental model
that makes Manim pleasant — mobjects made of cubic Bézier curves, animations
like `Create`, `FadeIn`, `Transform`, `Rotate`, and a `Scene` you `play` them
in — and rewrites that core in Rust:

- **Tiny and native.** One ~0.7 MB executable, one dependency ([`tiny-skia`](https://crates.io/crates/tiny-skia)).
  No interpreter startup, no per-frame Python object graph.
- **Manim semantics, matched from source.** Default `smooth` rate function, `Create`'s
  outline-then-fill behaviour, Fade's shift/scale options, fill/stroke colors and
  opacities, `stroke_width` in Manim units, the 8-unit-tall frame with +y up, and the
  same low/medium/high quality presets.
- **Resolution-independent timeline.** Animations are sampled at 60 Hz in world
  coordinates, so one scene can render to any size or frame rate.
- **Output that just works.** H.264 MP4 through `ffmpeg` if you have it, or pure-Rust
  PNG frames / last-frame snapshots if you don't.

> **Status: early (v0.1).** This is a working, tested foundation for the core of Manim —
> not a complete replacement yet. Text/LaTeX, SVG, 3D and updaters are on the
> [roadmap](#roadmap). See [What works today](#what-works-today) and
> [docs/migration-plan.md](docs/migration-plan.md) for the exact port status.

## Quick start

Requirements: **Rust 1.82+** (developed with 1.100). `ffmpeg` on `PATH` is needed only for MP4
output; `--frames` and `--last-frame` need nothing else.

```sh
git clone <your-fork-url> crabim && cd crabim

cargo run --release -- list                       # built-in scenes
cargo run --release -- render hello               # -> out/hello.mp4 (1280x720 @ 30 fps)
cargo run --release -- render graph -q high       # 1920x1080 @ 60 fps
cargo run --release -- render orbit --frames out/orbit-frames --last-frame out/orbit.png
cargo run --release --example square_to_circle    # Manim's README scene, in Rust
cargo test                                        # 45 tests: math, timeline, pixels
```

Demo: [`docs/demo.mp4`](docs/demo.mp4) — the `hello` scene, 6.2 s, 720p30, 139 KB.

## Built-in scenes

| Name | Duration | What it demonstrates |
| --- | ---: | --- |
| `hello` | 6.2 s | `Create`, `FadeIn` with shift, `Transform` circle → hexagon, `Rotate`, `FadeOut` |
| `graph` | 4.9 s | `Axes` with ticks and arrow heads, `plot(sin)` and a parabola drawn with `Create` |
| `orbit` | 4.8 s | three planets orbiting a sun with concurrent `Rotate` via `play_all` |
| `square_to_circle` | 3.5 s | the classic SquareToCircle scene from Manim's README |

<div align="center">
<img src="docs/preview-hello.png" width="270" alt="hello scene: green hexagon after circle-to-hexagon transform">
<img src="docs/preview-orbit.png" width="270" alt="orbit scene: three planets around a sun">
<img src="docs/preview-square-to-circle.png" width="270" alt="square_to_circle scene: pink circle with red outline">
</div>

## Write your own scene

Scenes are ordinary Rust programs using the `crabim` library. Here is Manim's README
example, ported:

```python
# Manim (Python)
class SquareToCircle(Scene):
    def construct(self):
        circle = Circle()
        square = Square()
        square.flip(RIGHT)
        square.rotate(-3 * TAU / 8)
        circle.set_fill(PINK, opacity=0.5)

        self.play(Create(square))
        self.play(Transform(square, circle))
        self.play(FadeOut(square))
```

```rust
// Crabim (Rust) — full file in examples/square_to_circle.rs
use std::f64::consts::TAU;
use crabim::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut scene = Scene::new();

    let circle = scene.add(Circle::new(1.5).fill(PINK, 0.5));
    let square = scene.add(
        Square::new(3.0).color(BLUE_C).rotated(-3.0 * TAU / 8.0, OUT, ORIGIN),
    );

    scene.play(Create::new(square), 1.0);

    let target = scene.mobject(circle).clone();
    scene.play(Transform::new(square, target), 1.5);
    scene.play(FadeOut::new(square), 1.0);

    scene.render_video(&RenderConfig::from_quality(Quality::Medium), "out/square_to_circle.mp4")?;
    Ok(())
}
```

(Compared with Manim's snippet the shapes are scaled 1.5× for a nicer frame; `flip` is
not implemented yet.)

### Coming from Manim: API map

| Manim (Python) | Crabim (Rust) |
| --- | --- |
| `Circle(radius=1.5, color=BLUE)` | `Circle::new(1.5).color(BLUE)` |
| `Square(side_length=2)` / `Rectangle(w, h)` | `Square::new(2.0)` / `Rectangle::new(w, h)` |
| `Polygon(*pts)`, `Triangle(a, b, c)`, `RegularPolygon(n, radius)` | `Polygon::new(&pts)`, `Triangle::new(a, b, c)`, `RegularPolygon::new(n, radius)` |
| `Line(a, b)`, `Arrow(a, b)`, `Dot(p)` | `Line::new(a, b)`, `Arrow::new(a, b)`, `Dot::new(p)` / `Dot::with_radius(p, r)` |
| `mob.set_fill(PINK, opacity=0.5)` | `.fill(PINK, 0.5)` (builder) or `mob.set_fill(PINK, 0.5)` (`&mut`) |
| `mob.set_stroke(BLUE, width=6)` | `.stroke(BLUE, 6.0)` / `set_stroke` |
| `mob.shift(UP); mob.rotate(PI/2); mob.scale(2)` | `mob.shift(UP); mob.rotate(PI/2, OUT, ORIGIN); mob.scale(2.0, ORIGIN)` or chain `.shifted(UP).rotated(...).scaled(...)` |
| `self.add(mob)` | `let id = scene.add(mob);` (a `MobId` handle) |
| `self.play(Create(m), run_time=1.5)` | `scene.play(Create::new(id), 1.5)` |
| `self.play(a, b, ..., run_time=2)` | `scene.play_all(vec![Box::new(a), Box::new(b)], 2.0)` |
| `self.wait(1)` | `scene.wait(1.0)` |
| `rate_func=linear` | `scene.play_with(anim, 1.5, rate::linear)` |
| `Axes(x_range, y_range).plot(f)` | `Axes::new(x_range, y_range, len_x, len_y).plot(f, x_range, samples)` |
| `config.quality = "high"` | `Quality::High` (`Low` 854×480@15, `Medium` 1280×720@30, `High` 1920×1080@60) |
| `manim -qm scene.py SceneName` | `crabim render <built-in scene>` (custom scenes are binaries using the library) |

Available animation types: `Create`, `FadeIn` (`.shift()`, `.scale()`), `FadeOut` (`.shift()`),
`Transform`, `Rotate` (`.about()`, `.axis()`), `Scale` (`.about()`), `Shift`.
Rate functions in `rate`: `linear`, `smooth` (default), `smoothstep`, `smootherstep`,
`smoothererstep`, `rush_into`, `rush_from`, `slow_into`, `double_smooth`, `there_and_back`,
`there_and_back_with_pause`.

## CLI reference

```text
crabim list
crabim render <scene> [OPTIONS]
crabim --help | --version

OPTIONS (render):
    -q, --quality <low|medium|high>   Resolution and frame rate preset [default: medium]
        --fps <N>                     Override the preset frame rate
    -o, --out <FILE>                  Output video path [default: out/<scene>.mp4]
        --frames <DIR>                Write PNG frames (frame_00000.png, ...) instead of a video
        --last-frame <FILE>           Also save the last frame as a PNG
```

| Preset | Resolution | Frame rate |
| --- | --- | --- |
| `low` | 854 × 480 | 15 fps |
| `medium` (default) | 1280 × 720 | 30 fps |
| `high` | 1920 × 1080 | 60 fps |

MP4 output requires `ffmpeg` with `libx264` on `PATH`. If it is missing, Crabim tells you and
suggests `--frames <dir>`, which uses only the built-in PNG encoder.

## What works today

- **Mobjects & style** — cubic Bézier `VMobject` (points in groups of four, Manim-style);
  exact 4-curve circles, squares/rectangles, polygons, regular polygons, triangles, lines,
  open-stroke arrows, filled dots; fill/stroke colors, opacities, stroke width; transforms baked
  into points; `partial()` paths and exact curve-count alignment by recursive splitting.
- **Animations** — the seven types above, run individually or concurrently (`play_all`), with
  arbitrary rate functions. `Transform` between shapes with different curve counts (e.g. a
  3-curve triangle and a 4-curve circle) stays exact at both ends because extra curves are added
  by de Casteljau splitting, preserving corners.
- **Timeline & rendering** — 60 Hz world-space frames, aspect-correct framing (height 8 units,
  origin centered, +y up), anti-aliased fill + stroke through `tiny-skia`, MP4 via `ffmpeg`
  stdin pipe, PNG frames, last-frame PNG.
- **Extras** — the core Manim palette, `Axes` with ticks and function plotting, four
  built-in scenes, 45 passing tests, clean `clippy`.

**Not in v0.1:** text / `Text` / `MathTex` / LaTeX, `VGroup`/submobjects, updaters and
`ValueTracker`, SVG import, 3D / OpenGL, `Arc`/`Angle`/`Brace` and other advanced geometry,
`lag_ratio` and animation groups, config files, plugins, and a PyO3 bridge for using Crabim from
Python. See [Roadmap](#roadmap).

## How it works

```text
 your scene (Rust)
   │  VMobject { points: Vec<[f64; 3]> (4 control points per cubic), fill/stroke style }
   │  Create · FadeIn · FadeOut · Transform · Rotate · Scale · Shift · Wait
   ▼
 Scene timeline ── 60 Hz samples ──▶ snapshots in world coordinates (resolution independent)
   ▼
 render.rs · tiny-skia ──▶ RGBA pixmaps (W×H)
   ├─▶ PNG frames / last frame (built-in PNG encoder, no ffmpeg)
   └─▶ raw RGBA over stdin ──▶ ffmpeg ──▶ H.264 MP4
```

- **`src/bezier.rs`** — `cubic_at`, `split_cubic`, `partial_cubic`, `partial_path_points`
  (from `manim/utils/bezier.py`).
- **`src/rate.rs`** — Manim's easing functions (`manim/utils/rate_functions.py`).
- **`src/space.rs`, `src/color.rs`** — `[f64; 3]` vector math with Rodrigues rotation; RGBA and
  the core Manim palette.
- **`src/vmobject.rs`** — `VMobject`: points, style, transforms, `partial`, `with_curves`,
  `interpolate`.
- **`src/geometry.rs`, `src/graphing.rs`** — shape constructors and `Axes`.
- **`src/animation.rs`** — the `Animation` trait and the seven animations.
- **`src/scene.rs`** — `Scene` with `add`, `play`, `play_with`, `play_all`, `wait`, timeline and
  render helpers.
- **`src/render.rs`** — rasterizer (`tiny-skia`), frame mapping, PNG/MP4 output.
- **`src/scenes.rs`** — the built-in scenes.
- **`src/main.rs`** — the `crabim` CLI.

## Performance

End-to-end wall time of `crabim render` (rasterizing every frame, sending it to `ffmpeg`, and
writing the MP4), median of 3 runs on an **Intel Core i5-1035G1 (4 cores), Windows 11, rustc
1.100.1**, release build (`lto = "thin"`, `codegen-units = 1`), single-threaded rasterization:

| Scene | Preset | Output frames | Wall time (median) | Throughput |
| --- | --- | ---: | ---: | ---: |
| `hello` | high — 1920×1080 @ 60 | 372 | 5.73 s | ~65 frames/s |
| `hello` | medium — 1280×720 @ 30 | 186 | 1.70 s | ~109 frames/s |
| `graph` | medium — 1280×720 @ 30 | 147 | 1.14 s | ~129 frames/s |
| `orbit` | medium — 1280×720 @ 30 | 144 | 1.29 s | ~112 frames/s |
| `square_to_circle` | medium — 1280×720 @ 30 | 105 | 1.17 s | ~90 frames/s |

Reproduce with `cargo build --release` and e.g. `target/release/crabim render hello -q high`
(or `target\release\crabim.exe` on Windows). Timings vary by roughly ±15% run to run, and these
numbers include launching and piping every frame to `ffmpeg`.

**These are not a head-to-head comparison with Python Manim** — Manim was not installed on the
benchmark machine. They show what the Rust core does end-to-end on this machine. The structural
wins over Manim are the single ~0.7 MB binary, no interpreter/NumPy/Cairo startup, and no
Python work per frame; the H.264 encode itself is still done by `ffmpeg`.

## Built with `rust-anything`

The port started from the analysis produced by
[`erkamyaman/rust-anything`](https://github.com/erkamyaman/rust-anything) v6.4.0 against the Manim
Community repository:

```sh
rust-anything analyze . --whole-app
```

Key findings that shaped the project (full plan and port-status table in
[docs/migration-plan.md](docs/migration-plan.md)):

- **62,566 lines** of Python in 201 files; the `manim/` package alone is **60,132 lines**
  and is one tangled dependency piece.
- The tool flags `manim/` as **blocked** for its bridge/record/diff pipeline: dynamic code
  (`eval`, computed imports) and NumPy-array boundaries mean there is no bridgeable unit to
  record before a renderer exists. It reports **0 recommended first ports** and classifies the
  app shape as a **CLI**.
- Its dependency→crate fit pointed at the Rust stack: no pure-Rust match for Cairo/Pango/moderngl,
  partial matches for NumPy (`ndarray`) and `av` (`ffmpeg-next`); for the renderer Crabim
  therefore uses `tiny-skia` directly and keeps `ffmpeg` as an external encode step.

Because rust-anything's `record`/`diff`/`gate` checks are built for JSON/PyO3-bridged functions,
Crabim is **not** gated by them yet; it is verified by its own math-timeline-pixel test suite.
Bridging the pure math kernels (`bezier`, `rate_functions`) through PyO3 and recording them
against the Python original is the natural next step for a rust-anything gate.

## Roadmap

- [ ] **Text & LaTeX** — `Text` (font shaping), `MathTex`/`Tex` (LaTeX or typst), alignment
- [ ] **Groups & updaters** — `VGroup`/submobjects, `ValueTracker`, `always_redraw`, `AddUpdater`
- [ ] **Richer animations** — `AnimationGroup` with `lag_ratio`, `DrawBorderThenFill`,
  `MoveAlongPath`, `UpdateFromAlphaFunc`, easing that overshoots (`ease_out_back`)
- [ ] **More geometry** — `Arc`, `ArcBetweenPoints`, `Angle`, `Brace`, `Ellipse`, `DashedVMobject`
- [ ] **SVG import** (`usvg`/`resvg`) and text-free icon shapes
- [ ] **3D & surfaces** — wgpu-based renderer, `ThreeDScene`, `Surface`
- [ ] **Drop-in bridge** — PyO3 module exposing `crabim` math/render to Python; record/replay
  `bezier` and `rate_functions` with rust-anything
- [ ] **Project ergonomics** — config file, scene discovery, more CLI commands

## License & credits

MIT — see [LICENSE](LICENSE).

Crabim is an independent project inspired by [Manim Community Edition](https://github.com/ManimCommunity/manim)
(also MIT licensed), originally created by Grant Sanderson and now maintained by The Manim
Community Developers. The palette values, animation semantics, defaults and module mapping were
taken from the Manim source; Crabim contains no Manim code and is not affiliated with or endorsed
by the Manim Community.
