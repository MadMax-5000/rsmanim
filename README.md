# [![rsmanim — Manim, rebuilt in Rust](assets/readme-banner.png)](assets/readme-banner.png)

[**Benchmark**](#benchmark) · [**vs Manim**](#manim-vs-rsmanim) · [**Quick start**](#quick-start) · [**Built-in scenes**](#built-in-scenes) · [**API**](#write-your-own-scene) · [**Build**](#build) · [**Roadmap**](#roadmap) · [**License**](#license)

Manim-style math animations from a single native binary — no Python, NumPy, Cairo, Pango or LaTeX runtime.

**rsmanim** is a pure-Rust reimplementation of the core of
[Manim Community Edition](https://github.com/ManimCommunity/manim): cubic-Bézier mobjects, Manim's
animation semantics and easing curves, a scene timeline, and a pure-Rust rasterizer with MP4/PNG
output. One ~0.7 MB executable, one dependency.

> **Status: early (v0.1).** A working, tested foundation for the core of Manim — not a complete
> replacement yet. Text/LaTeX, SVG, 3D and updaters are on the [roadmap](#roadmap).

## Benchmark

[![rsmanim benchmark summary card: 5.50× faster rendering, 33.6× less renderer memory, 132× faster cold start, 430× smaller install](assets/bench-summary.png)](#benchmark)

[![Install footprint, cold start and peak renderer memory compared](assets/bench-systems.png)](#benchmark)

[![Render wall time: rsmanim vs Manim Community](assets/bench-chart.png)](#benchmark)

Measured on **Windows 11**, **Intel Core i5-1035G1** (4 cores / 8 threads), 15.8 GB RAM, against
**Manim Community v0.22.1** (Python 3.12.10) — median of **3 timed runs** per cell. Both tools
rendered the same four scenes ([`benchmarks/manim_scenes.py`](benchmarks/manim_scenes.py) mirrors
[`src/scenes.rs`](src/scenes.rs)), each in a fresh process and a fresh output directory.

### Footprint and cold start

| Metric | Manim (Python) | rsmanim (Rust) | rsmanim advantage |
| --- | ---: | ---: | ---: |
| Install footprint | 305.5 MB virtualenv, 34 Python packages | 0.71 MB single binary, 1 crate | **430× smaller** |
| Runtime prerequisites | Python 3.11+ and native graphics stack | none (optional `ffmpeg` for MP4) | — |
| Cold start (`--version`) | 2,251 ms | 17 ms | **132× faster** |
| `import manim` | 2,323 ms | n/a | — |

### Render wall time (seconds, median of 3)

| Scene | Quality | Frames | rsmanim | Manim | Speedup |
| --- | --- | ---: | ---: | ---: | ---: |
| `hello` | low | 93 | 0.57 s | 4.23 s | **7.45×** |
| `hello` | medium | 186 | 1.35 s | 7.50 s | **5.57×** |
| `hello` | high | 372 | 4.48 s | 15.52 s | **3.47×** |
| `graph` | low | 74 | 0.48 s | 4.75 s | **9.81×** |
| `graph` | medium | 147 | 1.04 s | 5.80 s | **5.56×** |
| `graph` | high | 294 | 3.31 s | 12.04 s | **3.64×** |
| `orbit` | low | 72 | 0.51 s | 3.98 s | **7.83×** |
| `orbit` | medium | 144 | 1.09 s | 5.84 s | **5.37×** |
| `orbit` | high | 288 | 3.36 s | 12.49 s | **3.72×** |
| `square_to_circle` | low | 52 | 0.51 s | 4.30 s | **8.35×** |
| `square_to_circle` | medium | 105 | 1.09 s | 5.19 s | **4.77×** |
| `square_to_circle` | high | 210 | 2.74 s | 11.82 s | **4.31×** |

**All 12 renders are faster in rsmanim: 3.47× to 9.81×, median 5.47×, geometric mean 5.50×.**

### Throughput (frames per second, median)

| Scene | Quality | rsmanim | Manim | Speedup |
| --- | --- | ---: | ---: | ---: |
| `hello` | low | 163.7 | 22.0 | **7.45×** |
| `hello` | medium | 138.0 | 24.8 | **5.57×** |
| `hello` | high | 83.1 | 24.0 | **3.47×** |
| `graph` | low | 152.7 | 15.6 | **9.81×** |
| `graph` | medium | 141.1 | 25.4 | **5.56×** |
| `graph` | high | 88.8 | 24.4 | **3.64×** |
| `orbit` | low | 141.6 | 18.1 | **7.83×** |
| `orbit` | medium | 132.4 | 24.7 | **5.37×** |
| `orbit` | high | 85.8 | 23.1 | **3.72×** |
| `square_to_circle` | low | 101.0 | 12.1 | **8.35×** |
| `square_to_circle` | medium | 96.6 | 20.2 | **4.77×** |
| `square_to_circle` | high | 76.7 | 17.8 | **4.31×** |

### Peak memory (MiB, median of sampled peak RSS)

| Scene | Quality | rsmanim (own process) | rsmanim + `ffmpeg` child | Manim | Manim ÷ rsmanim own |
| --- | --- | ---: | ---: | ---: | ---: |
| `hello` | low | 7 | 183 | 169 | **25.3×** |
| `hello` | medium | 9 | 365 | 291 | **33.6×** |
| `hello` | high | 13 | 765 | 564 | **43.2×** |
| `graph` | low | 11 | 162 | 170 | **16.0×** |
| `graph` | medium | 13 | 313 | 289 | **22.9×** |
| `graph` | high | 17 | 647 | 573 | **33.6×** |
| `orbit` | low | 7 | 167 | 199 | **28.7×** |
| `orbit` | medium | 9 | 329 | 327 | **36.9×** |
| `orbit` | high | 13 | 700 | 574 | **43.2×** |
| `square_to_circle` | low | 6 | 158 | 167 | **26.0×** |
| `square_to_circle` | medium | 8 | 322 | 284 | **33.8×** |
| `square_to_circle` | high | 13 | 674 | 565 | **44.1×** |

rsmanim's own renderer peaks at **6–17 MB** across every scene and quality (median **33.6×** less
than Manim's 167–574 MB). The `ffmpeg` child it pipes frames to is what pushes the
total process-tree memory up: with the encoder included, memory is roughly a wash — median
Manim ÷ rsmanim-tree is **0.90×** (rsmanim's tree is slightly larger at 1080p60). PNG-frame output
(`--frames`) skips `ffmpeg` entirely.

### Output size (KiB, median)

| Scene | Quality | rsmanim | Manim |
| --- | --- | ---: | ---: |
| `hello` | low | 73.5 | 65.4 |
| `hello` | medium | 136.0 | 124.0 |
| `hello` | high | 264.4 | 239.9 |
| `graph` | low | 17.1 | 39.1 |
| `graph` | medium | 30.7 | 65.3 |
| `graph` | high | 79.9 | 112.6 |
| `orbit` | low | 39.2 | 43.8 |
| `orbit` | medium | 71.5 | 80.5 |
| `orbit` | high | 155.7 | 161.0 |
| `square_to_circle` | low | 48.7 | 37.5 |
| `square_to_circle` | medium | 91.0 | 66.8 |
| `square_to_circle` | high | 166.9 | 135.9 |

### How to read the numbers

- **Wall time** is end-to-end: from process spawn to the final MP4 on disk. It includes Python /
  rsmanim startup, scene construction, rasterization of every frame and video encoding.
- **Manim** ran with its default `-ql` / `-qm` / `-qh` presets and its built-in PyAV encoder.
  **rsmanim** pipes raw RGBA frames to `ffmpeg` (libx264, `-preset medium -crf 18`), so the
  comparison includes encoding on both sides.
- **Memory** is peak RSS of the whole process tree, sampled every 10 ms. For rsmanim both the
  Rust process and its `ffmpeg` child are reported separately; for Manim the Python process
  includes libav. The summary card quotes rsmanim's own-process figure and says so.
- **Output sizes** differ slightly because the encoders use different default settings. Manim's
  axes also draw extra default decorations (numbers/labels) that rsmanim's scenes do not.
- The scenes are 3–6 s synthetic demos on one laptop; read the factors as orders of magnitude,
  not guarantees. The raw samples (all three runs per cell) are in
  [`benchmarks/results.json`](benchmarks/results.json).

## Manim vs rsmanim

| | Manim Community (Python) | rsmanim (Rust) |
| --- | --- | --- |
| Language / runtime | Python 3.11+ + NumPy, SciPy, PyAV, PyCairo, Pango (ManimPango), skia-pathops, moderngl, networkx, … | Rust, one dependency ([`tiny-skia`](https://crates.io/crates/tiny-skia)) |
| Install | Python + system graphics libraries + ~30 Python packages | one binary (+ optional `ffmpeg` on `PATH` for MP4) |
| Cold start (`--version`) | see [cold start table](#footprint-and-cold-start) | see [cold start table](#footprint-and-cold-start) |
| Render engine | Cairo (CPU) / OpenGL renderer, one frame at a time | `tiny-skia` rasterizer, 60 Hz world-space timeline |
| Video encoding | PyAV (libav) in-process | `ffmpeg` child process (H.264, CRF 18) — or PNG frames with no ffmpeg at all |
| Scripting model | Python `Scene` subclasses | Rust library + `Scene` / `MobId`, or built-in CLI scenes |
| Config / plugins / interactivity | `manim.cfg`, plugin system, `-p` preview | not yet |

### Feature parity

Legend: ✅ supported · ⚠️ partial · ❌ not in rsmanim yet.

| Feature | Manim | rsmanim | Notes |
| --- | :---: | :---: | --- |
| Cubic-Bézier `VMobject` (points + style) | ✅ | ✅ | fill/stroke color, opacity, width, transforms baked into points |
| `Circle`, `Square`, `Rectangle`, `Polygon`, `RegularPolygon`, `Triangle`, `Line`, `Arrow`, `Dot` | ✅ | ✅ | shape constructors as constructor namespaces (`Circle::new`) |
| `Arc`, `Angle`, `Brace`, `Ellipse`, `Star`, `DashedVMobject` | ✅ | ❌ | roadmap |
| `VGroup` / submobjects | ✅ | ❌ | each mobject is a flat list of cubic segments; arrows are multi-subpath |
| `Text`, `MarkupText` (font shaping) | ✅ | ❌ | roadmap |
| `Tex`, `MathTex` (LaTeX / Typst) | ✅ | ❌ | roadmap |
| SVG import | ✅ | ❌ | roadmap |
| 3D scenes, `Surface`, OpenGL renderer | ✅ | ❌ | roadmap |
| Updaters: `ValueTracker`, `always_redraw`, `add_updater` | ✅ | ❌ | roadmap |
| `Create` | ✅ | ✅ | outline-then-fill, same two-phase `ShowPartial` behaviour |
| `FadeIn` (with `shift`, `scale`) / `FadeOut` (with `shift`) | ✅ | ✅ | |
| `Transform` | ✅ | ✅ | curve counts aligned by exact de Casteljau splitting |
| `Rotate`, `Scale`, `Shift` | ✅ | ✅ | `Rotate`/`Scale` optionally about a point |
| Concurrent `self.play(a, b, …)` | ✅ | ✅ | `scene.play_all(vec![…], run_time)` |
| `AnimationGroup`, `lag_ratio`, `Write`, `DrawBorderThenFill`, `MoveAlongPath`, `Indicate`, `Wiggle` | ✅ | ❌ | roadmap |
| Easing / rate functions | ~20 | 11 | includes Manim's default `smooth` (same logistic formula) |
| `Axes`, `coords_to_point`, `plot` | ✅ | ✅ | `x_axis`, `y_axis`, ticks, function plots |
| Axis labels, numbers, `NumberLine`, `NumberPlane`, `PolarPlane` | ✅ | ❌ | roadmap |
| `Wait` | ✅ | ✅ | `scene.wait(seconds)` |
| Quality presets | ✅ | ✅ | identical low 854×480@15, medium 1280×720@30, high 1920×1080@60 |
| Output: MP4 / PNG frames / last-frame PNG | ✅ | ✅ | rsmanim has no GIF output yet |
| CLI | full (`render`, `init`, `plugins`, `checkhealth`, …) | `render`, `list` | |
| Config file, plugins, interactive embed | ✅ | ❌ | |
| PyO3 bridge / drop-in Python package | — | ❌ | roadmap |
| Tests | large suite | 45 tests (math, timeline, pixel-level renders) | `cargo test`, clippy clean |

**Where Manim still wins:** text and LaTeX rendering, SVG import, 3D/OpenGL, updaters, plugins,
a decade of edge-case handling and a huge community. rsmanim ports the animation core, not the
whole ecosystem yet.

**Where rsmanim wins:** one native binary instead of a Python + Cairo + Pango + NumPy stack,
faster renders and startup, a fraction of the memory, and scenes that are type-checked Rust.
See the numbers in [Benchmark](#benchmark).

## Quick start

Requirements: **Rust 1.82+** (developed with 1.100). `ffmpeg` on `PATH` is needed only for MP4
output; `--frames` and `--last-frame` use the built-in PNG encoder and need nothing else.

```sh
git clone <your-fork-url> rsmanim && cd rsmanim

cargo run --release -- list                       # built-in scenes
cargo run --release -- render hello               # -> out/hello.mp4 (1280x720 @ 30 fps)
cargo run --release -- render graph -q high       # 1920x1080 @ 60 fps
cargo run --release -- render orbit --frames out/orbit-frames --last-frame out/orbit.png
cargo run --release --example square_to_circle    # Manim's README scene, in Rust
cargo test                                        # 45 tests
```

Demo: [`docs/demo.mp4`](docs/demo.mp4) — the `hello` scene, 6.2 s, 720p30, 139 KB.

### CLI reference

```text
rsmanim list
rsmanim render <scene> [OPTIONS]
rsmanim --help | --version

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

MP4 output requires `ffmpeg` with `libx264` on `PATH`. If it is missing, rsmanim says so and
suggests `--frames <dir>`.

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

Every Manim scene in the benchmark mirrors one of these four — see
[`benchmarks/manim_scenes.py`](benchmarks/manim_scenes.py) next to [`src/scenes.rs`](src/scenes.rs).

## Write your own scene

Scenes are ordinary Rust programs using the `rsmanim` library. Manim's README example, ported:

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
// rsmanim (Rust) — full file in examples/square_to_circle.rs
use std::f64::consts::TAU;
use rsmanim::*;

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

(The shapes are scaled 1.5× for a nicer frame; `flip` is not implemented yet.)

### Coming from Manim: API map

| Manim (Python) | rsmanim (Rust) |
| --- | --- |
| `Circle(radius=1.5, color=BLUE)` | `Circle::new(1.5).color(BLUE)` |
| `Square(side_length=2)` / `Rectangle(w, h)` | `Square::new(2.0)` / `Rectangle::new(w, h)` |
| `Polygon(*pts)`, `Triangle(a, b, c)`, `RegularPolygon(n, radius)` | `Polygon::new(&pts)`, `Triangle::new(a, b, c)`, `RegularPolygon::new(n, radius)` |
| `Line(a, b)`, `Arrow(a, b)`, `Dot(p)` | `Line::new(a, b)`, `Arrow::new(a, b)`, `Dot::new(p)` / `Dot::with_radius(p, r)` |
| `mob.set_fill(PINK, opacity=0.5)` | `.fill(PINK, 0.5)` (builder) or `mob.set_fill(PINK, 0.5)` (`&mut`) |
| `mob.set_stroke(BLUE, width=6)` | `.stroke(BLUE, 6.0)` / `set_stroke` |
| `mob.shift(UP); mob.rotate(PI/2); mob.scale(2)` | `mob.shift(UP); mob.rotate(PI/2, OUT, ORIGIN); mob.scale(2.0, ORIGIN)` or chain `.shifted(UP).rotated(...).scaled(...)` |
| `self.add(mob)` | `let id = scene.add(mob);` (`MobId` handle) |
| `self.play(Create(m), run_time=1.5)` | `scene.play(Create::new(id), 1.5)` |
| `self.play(a, b, ..., run_time=2)` | `scene.play_all(vec![Box::new(a), Box::new(b)], 2.0)` |
| `self.wait(1)` | `scene.wait(1.0)` |
| `rate_func=linear` | `scene.play_with(anim, 1.5, rate::linear)` |
| `Axes(x_range, y_range).plot(f)` | `Axes::new(x_range, y_range, len_x, len_y).plot(f, x_range, samples)` |
| `config.quality = "high"` | `Quality::High` (or CLI `-q high`) |
| `manim -qm scene.py SceneName` | `rsmanim render <built-in scene>`; custom scenes are Rust binaries using the library |

Available animations: `Create`, `FadeIn` (`.shift()`, `.scale()`), `FadeOut` (`.shift()`),
`Transform`, `Rotate` (`.about()`, `.axis()`), `Scale` (`.about()`), `Shift`.
Rate functions in `rate`: `linear`, `smooth` (default), `smoothstep`, `smootherstep`,
`smoothererstep`, `rush_into`, `rush_from`, `slow_into`, `double_smooth`, `there_and_back`,
`there_and_back_with_pause`.

## Build

```sh
cargo build --release          # target/release/rsmanim (~0.7 MB)
cargo test                     # 45 tests: math, timeline, pixel-level renders
cargo fmt --check && cargo clippy --all-targets
cargo run --release --example square_to_circle
```

The release profile uses `lto = "thin"` and `codegen-units = 1`. The only dependency is
`tiny-skia` (2D rasterizer + PNG encoder); `ffmpeg` is invoked only when writing MP4.

### How it works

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

| Module | Responsibility |
| --- | --- |
| `src/bezier.rs` | `cubic_at`, `split_cubic`, `partial_cubic`, `partial_path_points` (from `manim/utils/bezier.py`) |
| `src/rate.rs` | Manim's easing functions (`manim/utils/rate_functions.py`) |
| `src/space.rs`, `src/color.rs` | `[f64; 3]` math with Rodrigues rotation; RGBA and the core Manim palette |
| `src/vmobject.rs` | `VMobject`: points, style, transforms, `partial`, `with_curves`, `interpolate` |
| `src/geometry.rs`, `src/graphing.rs` | shape constructors and `Axes` |
| `src/animation.rs` | `Animation` trait and the seven animations |
| `src/scene.rs` | `Scene`: `add`, `play`, `play_with`, `play_all`, `wait`, timeline, render helpers |
| `src/render.rs` | rasterizer (`tiny-skia`), frame mapping, PNG/MP4 output |
| `src/scenes.rs` | the four built-in scenes |
| `src/main.rs` | the `rsmanim` CLI |

### Built with `rust-anything`

The port started from the analysis produced by
[`erkamyaman/rust-anything`](https://github.com/erkamyaman/rust-anything) v6.4.0 on the Manim
Community repository:

```sh
rust-anything analyze . --whole-app
```

- **62,566 lines** of Python in 201 files; `manim/` alone is **60,132 lines** in one tangled
  dependency piece and is flagged **blocked** for rust-anything's bridge/record pipeline
  (dynamic code and NumPy-array boundaries), with **0 recommended first ports**; app shape: **CLI**.
- Its dependency→crate fit pointed at the Rust stack: no pure-Rust match for Cairo/Pango/moderngl,
  partial matches for NumPy (`ndarray`) and `av` (`ffmpeg-next`); rsmanim therefore uses `tiny-skia`
  directly and keeps `ffmpeg` as the optional encode step.
- Because rust-anything's `record`/`diff`/`gate` verifies JSON/PyO3-bridged functions, rsmanim is
  **not** gated by it yet; verification is its own 45-test math/timeline/pixel suite. Bridging the
  pure math kernels (`bezier`, `rate_functions`) via PyO3 is the natural next step.

Full plan, findings and a module-by-module port status table:
[docs/migration-plan.md](docs/migration-plan.md).

### Reproduce the benchmark

```sh
# 1. build rsmanim and set up the Manim virtualenv
cargo build --release
uv venv benchmarks/.venv
uv pip install --python benchmarks/.venv/Scripts/python.exe manim psutil

# 2. run the full matrix (4 scenes × 3 qualities × 2 tools × 3 runs)
python benchmarks/run_bench.py --runs 3

# 3. regenerate the dashboard pages, then screenshot them at 2400 px wide into assets/
python benchmarks/make_visuals.py
python -m http.server 8734 --bind 127.0.0.1 --directory benchmarks
# open http://127.0.0.1:8734/cards/bench-summary.html (and bench-systems, bench-chart)
# with a headless browser at 2400 px width, full page, transparent background
```

Raw numbers: [`benchmarks/results.json`](benchmarks/results.json). The Manim scenes are in
[`benchmarks/manim_scenes.py`](benchmarks/manim_scenes.py), the runner in
[`benchmarks/run_bench.py`](benchmarks/run_bench.py).

## Roadmap

- [ ] **Text & LaTeX** — `Text` (font shaping), `MathTex`/`Tex` (LaTeX or typst), alignment
- [ ] **Groups & updaters** — `VGroup`/submobjects, `ValueTracker`, `always_redraw`
- [ ] **Richer animations** — `AnimationGroup` with `lag_ratio`, `DrawBorderThenFill`,
  `MoveAlongPath`, `UpdateFromAlphaFunc`, overshooting easing
- [ ] **More geometry** — `Arc`, `ArcBetweenPoints`, `Angle`, `Brace`, `Ellipse`, `DashedVMobject`
- [ ] **SVG import** (`usvg`/`resvg`)
- [ ] **3D & surfaces** — wgpu-based renderer, `ThreeDScene`, `Surface`
- [ ] **Drop-in bridge** — PyO3 module exposing `rsmanim` to Python; record/replay `bezier` and
  `rate_functions` with rust-anything
- [ ] **Project ergonomics** — config file, scene discovery, GIF output, more CLI commands

## License

MIT — see [LICENSE](LICENSE).

rsmanim is an independent project inspired by [Manim Community Edition](https://github.com/ManimCommunity/manim)
(also MIT licensed), originally created by Grant Sanderson and now maintained by The Manim
Community Developers. Palette values, animation semantics, defaults and the module mapping were
taken from the Manim source; rsmanim contains no Manim code and is not affiliated with or endorsed
by the Manim Community.

Logo and banner: [`assets/logo.png`](assets/logo.png), [`assets/readme-banner.png`](assets/readme-banner.png)
(hand-drawn flat SVG sources in [`assets/logo.html`](assets/logo.html) and
[`assets/banner.html`](assets/banner.html)).
