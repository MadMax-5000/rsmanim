//! # rsmanim — Manim, rebuilt in Rust
//!
//! A fast, pure-Rust math animation engine inspired by
//! [Manim Community Edition](https://github.com/ManimCommunity/manim).
//!
//! rsmanim keeps Manim's mental model — mobjects made of cubic Bézier curves,
//! animations such as `Create`, `FadeIn`, `Transform` and `Rotate`, and a
//! `Scene` you `play` them in — and replaces the Python runtime with a single
//! native library. Frames are rasterized by [`tiny_skia`] and encoded to MP4
//! through `ffmpeg` (or written as PNGs), with no dependency on NumPy, Cairo
//! or Pango.
//!
//! ```
//! use rsmanim::*;
//!
//! let mut scene = Scene::new();
//! let circle = scene.add(Circle::new(1.5).fill(PINK, 0.5));
//! let square = scene.add(Square::new(3.0));
//! scene.play(Create::new(square), 1.0);
//! scene.play(Transform::new(square, scene.mobject(circle).clone()), 1.5);
//! scene.play(FadeOut::new(square), 1.0);
//! assert_eq!(scene.frames().len(), 210); // 3.5 s sampled at 60 Hz
//! ```
//!
//! To write a video, add `scene.render_video(&RenderConfig::from_quality(Quality::High), "out/demo.mp4")`.
//! The default frame is 8 world units tall (width follows the aspect ratio,
//! 14.22 at 16:9), origin in the center, matching Manim.

pub mod animation;
pub mod bezier;
pub mod color;
pub mod geometry;
pub mod graphing;
pub mod rate;
pub mod render;
pub mod scene;
pub mod scenes;
pub mod space;
pub mod vmobject;

pub use animation::*;
pub use color::*;
pub use geometry::*;
pub use graphing::*;
pub use rate::*;
pub use render::*;
pub use scene::*;
pub use space::*;
pub use vmobject::*;

/// Library version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The mathematical constant tau (2π), as used throughout Manim.
pub const TAU: f64 = std::f64::consts::TAU;

/// The mathematical constant pi.
pub const PI: f64 = std::f64::consts::PI;

/// The exchange rate from degrees to radians (`TAU / 360`), as in Manim.
pub const DEGREES: f64 = TAU / 360.0;

#[cfg(test)]
mod doc_tests {
    #[test]
    fn constants_are_sane() {
        assert!((super::TAU - 2.0 * super::PI).abs() == 0.0);
        assert!((super::DEGREES * 360.0 - super::TAU).abs() < 1e-12);
    }
}
