# Migration plan: Manim (Python) → rsmanim (Rust)

This document records how [rust-anything](https://github.com/erkamyaman/rust-anything) v6.4.0
analyzed the upstream [Manim Community Edition](https://github.com/ManimCommunity/manim) checkout
(`v0.22.1`: 201 Python files, 62,566 lines) and how rsmanim follows that plan.

Commands run on 2026-12-24 from the `ManimCommunity/manim` repository root:

```sh
rust-anything analyze .               # core plan (Appendix A)
rust-anything analyze . --whole-app   # entry points, dependencies, decisions (Appendix B)
```

## What the tool found

- **Size**: 1 package, 201 source files (62,566 lines), 204 test files, 6 units.
- **Readiness**: 1 ready (`benchmarks/`), 3 caution, 2 blocked (`manim/`,
  `manim/utils/docbuild/`), 0 keep in the source language.
- **`manim/`** (60,132 lines, the whole library) is flagged **blocked** as a bridgeable unit:
  it uses dynamic code (`eval`, runtime-built code, computed imports) and its hot paths exchange
  NumPy arrays. The analyzer also lists 484 string-offset/slicing risks and 77 NumPy-array
  parameter boundaries. `bridge`/`record` cannot build a replay driver for it as-is.
- **Whole-app shape**: `cli`, entered through the `manim` and `manimce` console scripts
  (`manim.__main__:main` in `pyproject.toml`).
- **Pieces**: `manim/` is one tangled piece (60,132 lines); `scripts/` (944), `benchmarks/` (368),
  `example_scenes/` (374), `docker/` (30) and `manim/utils/docbuild/` (718) are separate.
- **Dependency-to-crate fit** (from the tool's report): `numpy → ndarray` (partial),
  `pillow → image` (partial), `av → ffmpeg-next` (partial), `click → clap` (good),
  `rich → owo-colors, anstream` (good), `tqdm → indicatif` (good), `jinja2 → minijinja` (good);
  no known crate for `manimpango`, `moderngl`, `pycairo`, `skia-pathops`, `mapbox-earcut`,
  `networkx` or `isosurfaces`.

### Reading the verdict

rust-anything's core loop is record/replay verification of *units behind a bridge*: it shines on
functions with plain arguments (numbers, strings, JSON-shaped values). Manim's core is a retained
scene graph of NumPy point arrays drawn through Cairo/OpenGL, so there is no bridgeable leaf worth
recording before a renderer exists. The tool itself defers every candidate unit here (0 recommended
first ports) and recommends resolving the blockers or isolating them behind data-only interfaces.

rsmanim therefore applies the plan the way the verdict suggests: a clean-room architectural port of
the data-only core, in dependency order.

1. **Math kernel** (`manim/utils/bezier.py`, `rate_functions.py`, `space_ops.py`, `color/`) has no
   dependency on the rest of Manim → ported first as pure `f64` math with unit tests.
2. **`VMobject`** (`manim/mobject/types/vectorized_mobject.py`) → cubic point buffers + style.
3. **Geometry** (`manim/mobject/geometry/`) → constructors that emit exact Bézier control points.
4. **Graphing** (`manim/mobject/graphing/axes.py`) → coordinate mapping and function sampling.
5. **Animations** (`manim/animation/{creation,fading,transform,...}.py`) → the `Animation` trait.
6. **Scene** (`manim/scene/scene.py`) → `add` / `play` / `play_all` / `wait` + a 60 Hz timeline.
7. **Renderer** (`manim/renderer/cairo/`, `manim/camera/camera.py`) → replaced by `tiny-skia`
   (pure Rust, no system Cairo) and an optional `ffmpeg` pipe for H.264; PNG frames need no ffmpeg.

## Port status by Manim module

| Manim source | rsmanim module | Status | Notes |
| --- | --- | --- | --- |
| `manim/utils/bezier.py` | `src/bezier.rs` | **ported** (core) | `cubic_at`, `split_cubic`, `partial_cubic`, `partial_path_points`; no `bezier_remap` or smoothing helpers |
| `manim/utils/rate_functions.py` | `src/rate.rs` | **ported** (core) | 11 easing functions including the default `smooth`; no `lingering`, `wiggle`, `exponential_decay` |
| `manim/utils/space_ops.py` | `src/space.rs` | partial | add/sub/scale/dot/cross/norm/normalize/lerp and Rodrigues `rotate` |
| `manim/utils/color/` | `src/color.rs` | partial | pure-Rust RGBA + core palette constants (including BLUE_A–E); no hex/CSS parsing or gradients |
| `manim/mobject/types/vectorized_mobject.py` | `src/vmobject.rs` | partial | cubic points, fill/stroke style, shift/scale/rotate, `partial`, `with_curves` (exact split alignment), `interpolate`; no submobjects, groups or updaters |
| `manim/mobject/geometry/` | `src/geometry.rs` | partial | `Circle`, `Square`, `Rectangle`, `Polygon`, `RegularPolygon`, `Triangle`, `Line`, `Arrow`, `Dot` |
| `manim/mobject/graphing/axes.py`, `functions.py` | `src/graphing.rs` | partial | `Axes::coords_to_point`, `x_axis`, `y_axis`, `ticks`, `plot`; no axis labels or number lines |
| `manim/animation/{creation,fading,transform}.py`, rotation/scaling | `src/animation.rs` | partial | `Create`, `FadeIn`, `FadeOut`, `Transform`, `Rotate`, `Scale`, `Shift`; no `lag_ratio`, `AnimationGroup` or updaters |
| `manim/scene/scene.py` | `src/scene.rs` | partial | `add`, `play`, `play_with`, `play_all`, `wait`, timeline; no nested scenes, sections or interactivity |
| `manim/renderer/cairo/`, `manim/camera/camera.py` | `src/render.rs` | **replaced** | `tiny-skia` rasterizer + `ffmpeg` stdin pipe; quality presets mirror Manim's low/medium/high |
| `manim/cli/` | `src/main.rs` | partial | hand-rolled `render` / `list` CLI; no `clap`, no config files |
| `manim/mobject/text/`, `svg/`, `three_d/` | — | not ported | roadmap: text/LaTeX, SVG, 3D |
| `manim/plugins/`, `_config/`, `_run/` | — | not ported | roadmap |

## Verification status

- `cargo test`: 45 tests — 35 library unit tests, 3 CLI parser tests, 6 pixel-level render
  integration tests and 1 doctest — all passing.
- `cargo clippy --all-targets`: clean.
- **Not** verified with rust-anything `record`/`diff`/`gate`: those compare a bridged function
  against a recording of the Python original. rsmanim's renderer replaces Cairo rather than calling
  it, and the core types are not JSON-bridgeable (point buffers, styles). The step that *would*
  fit the gate is bridging the pure math kernels (`bezier`, `rate_functions`, small `space_ops`
  helpers) through PyO3 and recording them; that is on the roadmap and is not claimed here.

## Appendix A — full output of `rust-anything analyze .`

```text
# Rust migration plan: manim (Python)

1 package, 201 source files (62566 lines), 204 test files, 0 UI files, grouped into 6 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 1 | 3 | 2 | 0 |

## Start here

All candidate units are deferred. Resolve parse errors, export name collisions or blocked runtime boundaries before choosing a first port.

## Why these picks, and what is left to decide

- `benchmarks/`: Defer this unit until the checks below are resolved. Runtime wave 1. Check `manim/` first.
  - Runtime dependency `manim/`. `Polygon` is defined twice. Rename one export. If they are in separate files, you can bridge a file alone.
  - Runtime dependency `manim/`. Resolve the blocker or isolate this dependency behind a data-only interface.
  - Runtime dependency `manim/`. Resolve the missing imports and check the dependency order again.
  - Runtime dependency `manim/`. Verify the external package boundary before choosing a Rust replacement.
  - Runtime dependency `manim/`. Trace one entry through the cycle and test that boundary before splitting it.
  - Runtime dependency `manim/`. Check for shared state on this path. Compare repeated calls and a fresh run.
  - Check for time or randomness on this path. Pin those inputs before recording.
  - Runtime dependency `manim/`. Check concurrent access and verify ordering under repeated runs.
  - Runtime dependency `manim/`. Compare arguments after each call as well as the return value.
  - Runtime dependency `manim/`. Capture and compare stdout. Check constructor output separately from class replay.
  - 11 of 12 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `manim/mobject/geometry/polygram.py:311`, `manim/utils/polylabel.py:21`, `manim/renderer/cairo/rendering.py`, `manim/_config/__init__.py:75`, `benchmarks/bench_lissajous.py:404`.
- `scripts/`: Defer this unit until the checks below are resolved. Runtime wave 0.
  - `main` is defined twice. Rename one export. If they are in separate files, you can bridge a file alone.
  - Check for shared state on this path. Compare repeated calls and a fresh run.
  - Check for time or randomness on this path. Pin those inputs before recording.
  - Capture and compare stdout. Check constructor output separately from class replay.
  - No Rust crate is known for `packaging`: find one, or port it first.
  - 8 of 37 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `scripts/extract_frames.py:10`, `scripts/release.py:1092`, `scripts/extract_frames.py:11`, `scripts/release.py:760`, `scripts/extract_frames.py:30`.

## Order by package

The full import wave includes type-only dependencies. Use the runtime plan under Start here for port order.

### 1. manim (`.`, portable, 204 test files)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `scripts/` | caution | 944 | 27 | PyO3 | String offsets and slicing (16); Regex features the `regex` crate lacks (10) |
| 0 | `manim/` | blocked | 60132 | 0 | PyO3 | String offsets and slicing (484); numpy array parameters (77) |
| 1 | `docker/` | caution | 30 | 100 | PyO3 | Class inheritance (1) |
| 1 | `benchmarks/` | ready | 368 | 84 | PyO3 | Class inheritance (7); Number semantics (6) |
| 1 | `example_scenes/` | caution | 374 | 80 | PyO3 | String offsets and slicing (1); Class inheritance (14) |
| 1 | `manim/utils/docbuild/` | blocked | 718 | 38 | PyO3 | String offsets and slicing (8); Dynamic code (eval, code built at runtime, computed import) (3) |

## PyPI dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `cloup` | 1 | ? | unknown |  |
| `dearpygui` | 1 | ? | unknown |  |
| `decorator` | 1 | ? | unknown |  |
| `docutils` | 1 | ? | unknown |  |
| `ipython` | 1 | ? | unknown |  |
| `isosurfaces` | 1 | ? | unknown |  |
| `manimpango` | 1 | ? | unknown |  |
| `mapbox-earcut` | 1 | ? | unknown |  |
| `moderngl` | 1 | ? | unknown |  |
| `moderngl-window` | 1 | ? | unknown |  |
| `networkx` | 1 | ? | unknown |  |
| `packaging` | 1 | ? | unknown |  |
| `pathops` | 1 | ? | unknown |  |
| `pyglet` | 1 | ? | unknown |  |
| `pygments` | 1 | ? | unknown |  |
| `screeninfo` | 1 | ? | unknown |  |
| `sphinx` | 1 | ? | unknown |  |
| `srt` | 1 | ? | unknown |  |
| `svgelements` | 1 | ? | unknown |  |
| `traitlets` | 1 | ? | unknown |  |
| `typst` | 1 | ? | unknown |  |
| `watchdog` | 1 | ? | unknown |  |
| `numpy` | 3 | ndarray | partial | Broadcasting and dtype rules differ; check numerics. |
| `pil` | 2 | image | partial |  |
| `av` | 1 | ffmpeg-next | partial | Binds the C libraries. For pure Rust, remade-ffmpeg covers a subset of codecs (and has an ffmpeg-compatible CLI): check its codec table. |
| `bs4` | 1 | quick-xml, scraper | partial |  |
| `scipy` | 1 | ndarray, statrs | partial |  |
| `click` | 2 | clap | good |  |
| `jinja2` | 1 | minijinja | good | Same template language, by Jinja's author. |
| `rich` | 1 | owo-colors, anstream | good |  |
| `tqdm` | 1 | indicatif | good |  |

Fit is a judgement; no row here was tested. An input in a note shows one known difference, not every one.

## Blocked

- `manim/`: Uses dynamic code (eval, code built at runtime or computed imports).
- `manim/utils/docbuild/`: Uses dynamic code (eval, code built at runtime or computed imports).

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Regexes built at runtime** (High): Patterns come from data or config, in the original language's regex syntax. Rust regex syntax differs, so user-visible behavior can change. Pin it with tests on real patterns.
- **Dynamic code (eval, code built at runtime, computed import)** (High): eval, code built and run at runtime, and computed imports have no Rust equivalent. Keep this part in the original language or replace it with an explicit registry.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Generators** (Medium): Lazy generators become iterators, or return a collected Vec across the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Reflection and prototypes** (Medium): Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation.
- **Number semantics** (Low): Python ints have no width: `&`, `|`, `^` and `>>` work on any size and read a negative number as two's complement with endless sign bits (`(1 << 70) | 1` is exact). A Rust integer has a fixed width: pick `i64`, `i128` or a bignum crate deliberately, and test negative values and values past 64 bits.
- **Integer width and overflow** (Medium): Python ints never overflow; C, Go and Java ints wrap or are undefined on overflow. Pick i64, i128 or a bignum crate deliberately, and use wrapping_* where the source wraps.
- **Division and modulo** (Medium): Python integer `//` and `%` floor toward negative infinity and the remainder takes the sign of the divisor. Rust `/` and `%` truncate. `div_euclid` and `rem_euclid` equal the floor forms only for a positive divisor (`7.div_euclid(-2)` is -3, Python's `7 // -2` is -4): write `q = a / b; if a % b != 0 && (a < 0) != (b < 0) { q - 1 }` and `r = a % b; if r != 0 && (r < 0) != (b < 0) { r + b }`, and record negative divisors. Floats floor too, but the formulas are for ints: `1.0 // 0.1` is 9.0 where `(1.0 / 0.1).floor()` is 10. A zero divisor raises ZeroDivisionError for ints and floats, where Rust panics for ints and gives an infinity or NaN for floats. Ints never overflow in Python, but `i64::MIN / -1` and `i64::MIN % -1` panic in Rust: use `checked_div` for the first and `wrapping_rem` for the second, whose answer is 0.
- **Hash iteration order** (High): Set and map iteration order comes from the source language's hash function. A port cannot reproduce it: sort before output, or make the order part of the contract.
- **Concurrency** (Medium): Threads, goroutines and locks need a design in Rust (channels, Send/Sync), not a line-by-line translation; keep concurrency in the caller where possible.
- **Runtime changes to code** (High): Code that rewrites classes or modules at runtime has no Rust equivalent: keep it in the source language and port the stable parts.
- **numpy array parameters** (High): `record` passes JSON values, never numpy arrays, so a function that takes `np.ndarray` gets no valid cases on the unit path. Record the app instead (`app record`, `app replay`), or port the function together with a caller that takes and returns plain lists.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.
```
