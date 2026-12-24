//! `VMobject`: a vectorized mobject, the building block of every shape.
//!
//! Ported from `manim/mobject/types/vectorized_mobject.py`. Geometry lives in
//! `points` as cubic Bézier control points (four per curve); style is kept as
//! separate fill and stroke colors plus opacities.

use crate::bezier::{partial_path_points, split_cubic};
use crate::color::{Rgba, WHITE};
use crate::space::{add, lerp, rotate, scale, sub, Vec3, ORIGIN, OUT};

/// Manim's default stroke width, in pixels at 1080p.
pub const DEFAULT_STROKE_WIDTH: f32 = 4.0;

#[derive(Clone, Debug)]
pub struct VMobject {
    /// Cubic Bézier control points, four per segment. May be empty.
    pub points: Vec<Vec3>,
    /// Whether the path is closed (stroke connects the last anchor to the first).
    pub closed: bool,
    pub fill_color: Rgba,
    pub fill_opacity: f32,
    pub stroke_color: Rgba,
    pub stroke_opacity: f32,
    /// Stroke width in Manim units (4 = default thickness at 1080p).
    pub stroke_width: f32,
}

impl Default for VMobject {
    fn default() -> Self {
        Self {
            points: Vec::new(),
            closed: false,
            fill_color: WHITE,
            fill_opacity: 0.0,
            stroke_color: WHITE,
            stroke_opacity: 1.0,
            stroke_width: DEFAULT_STROKE_WIDTH,
        }
    }
}

impl VMobject {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_points(points: Vec<Vec3>, closed: bool) -> Self {
        Self {
            points,
            closed,
            ..Self::default()
        }
    }

    pub fn num_curves(&self) -> usize {
        self.points.len() / 4
    }

    /// Iterate over the cubic segments as slices of four control points.
    pub fn segments(&self) -> impl Iterator<Item = &[Vec3]> {
        self.points.chunks_exact(4)
    }

    // ----- builder-style style setters (chainable on owned values) -----

    /// Set fill and stroke color together, like Manim's `color=` argument.
    pub fn color(mut self, color: Rgba) -> Self {
        self.set_color(color);
        self
    }

    /// Fill with `color` at `opacity` (0.0 = no fill).
    pub fn fill(mut self, color: Rgba, opacity: f32) -> Self {
        self.set_fill(color, opacity);
        self
    }

    /// Stroke with `color` and `width` in Manim units (4 = default).
    pub fn stroke(mut self, color: Rgba, width: f32) -> Self {
        self.set_stroke(color, width);
        self
    }

    pub fn opacity(mut self, opacity: f32) -> Self {
        self.set_opacity(opacity);
        self
    }

    // ----- in-place mutators (chainable on &mut) -----

    pub fn set_color(&mut self, color: Rgba) -> &mut Self {
        self.fill_color = color;
        self.stroke_color = color;
        self
    }

    pub fn set_fill(&mut self, color: Rgba, opacity: f32) -> &mut Self {
        self.fill_color = color;
        self.fill_opacity = opacity.clamp(0.0, 1.0);
        self
    }

    pub fn set_stroke(&mut self, color: Rgba, width: f32) -> &mut Self {
        self.stroke_color = color;
        self.stroke_width = width.max(0.0);
        self
    }

    pub fn set_opacity(&mut self, opacity: f32) -> &mut Self {
        let opacity = opacity.clamp(0.0, 1.0);
        self.fill_opacity = opacity;
        self.stroke_opacity = opacity;
        self
    }

    /// Multiply both opacities by `1 - darkness` (Manim's `fade`).
    pub fn fade(&mut self, darkness: f32) -> &mut Self {
        let keep = 1.0 - darkness.clamp(0.0, 1.0);
        self.fill_opacity *= keep;
        self.stroke_opacity *= keep;
        self
    }

    // ----- transform helpers (they bake into the points, like Manim) -----

    pub fn shift(&mut self, vector: Vec3) -> &mut Self {
        for p in &mut self.points {
            *p = add(*p, vector);
        }
        self
    }

    pub fn scale(&mut self, factor: f64, about: Vec3) -> &mut Self {
        for p in &mut self.points {
            *p = add(about, scale(sub(*p, about), factor));
        }
        self
    }

    pub fn rotate(&mut self, angle: f64, axis: Vec3, about: Vec3) -> &mut Self {
        for p in &mut self.points {
            *p = add(about, rotate(sub(*p, about), angle, axis));
        }
        self
    }

    /// Bounding box midpoint (ORIGIN when the path is empty).
    pub fn center(&self) -> Vec3 {
        match self.bounds() {
            Some((lo, hi)) => scale(add(lo, hi), 0.5),
            None => ORIGIN,
        }
    }

    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut iter = self.points.iter();
        let first = *iter.next()?;
        let (mut lo, mut hi) = (first, first);
        for p in iter {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        Some((lo, hi))
    }

    /// Move the center of the mobject to `point`.
    pub fn move_to(&mut self, point: Vec3) -> &mut Self {
        let delta = sub(point, self.center());
        self.shift(delta)
    }

    // ----- path operations used by animations -----

    /// The portion `[a, b]` of this path as a new mobject with the same style.
    pub fn partial(&self, a: f64, b: f64) -> Self {
        let mut out = self.clone();
        out.points = partial_path_points(&self.points, a, b);
        out
    }

    /// The same path with exactly `target_curves` cubic segments whenever
    /// `target_curves` is larger than the current count. Extra segments are
    /// added by splitting existing curves in half with de Casteljau, so the
    /// geometry (including sharp corners) is preserved exactly. Returns a
    /// clone unchanged when `target_curves` is not larger.
    pub fn with_curves(&self, target_curves: usize) -> VMobject {
        let mut out = self.clone();
        if target_curves <= out.num_curves() || out.points.is_empty() {
            return out;
        }
        while out.num_curves() < target_curves {
            let d2 = |a: Vec3, b: Vec3| {
                let d = sub(a, b);
                d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
            };
            let mut best = 0;
            let mut best_len = -1.0;
            for c in 0..out.num_curves() {
                let s = &out.points[4 * c..4 * c + 4];
                let len = d2(s[0], s[1]) + d2(s[1], s[2]) + d2(s[2], s[3]);
                if len > best_len {
                    best_len = len;
                    best = c;
                }
            }
            let i = 4 * best;
            let seg = [
                out.points[i],
                out.points[i + 1],
                out.points[i + 2],
                out.points[i + 3],
            ];
            let (left, right) = split_cubic(&seg, 0.5);
            out.points.splice(i..i + 4, left.into_iter().chain(right));
        }
        out
    }

    /// Interpolate geometry and style toward `target` by `alpha` in `[0, 1]`.
    /// Shapes with different curve counts are aligned by splitting the
    /// shorter path into more curves, so style and geometry always have
    /// matching point arrays.
    pub fn interpolate(&self, target: &VMobject, alpha: f64) -> VMobject {
        if alpha <= 0.0 {
            return self.clone();
        }
        let curves = self.num_curves().max(target.num_curves());
        let from = self.with_curves(curves);
        let to = target.with_curves(curves);
        if alpha >= 1.0 {
            return to;
        }
        let a = alpha as f32;
        let mut out = from.clone();
        out.points = from
            .points
            .iter()
            .zip(&to.points)
            .map(|(p, q)| lerp(*p, *q, alpha))
            .collect();
        out.closed = if alpha >= 0.5 { to.closed } else { from.closed };
        out.fill_color = from.fill_color.mix(to.fill_color, a);
        out.fill_opacity = from.fill_opacity + (to.fill_opacity - from.fill_opacity) * a;
        out.stroke_color = from.stroke_color.mix(to.stroke_color, a);
        out.stroke_opacity = from.stroke_opacity + (to.stroke_opacity - from.stroke_opacity) * a;
        out.stroke_width = from.stroke_width + (to.stroke_width - from.stroke_width) * a;
        out
    }
}

// Convenience so callers can write `Circle::new(1.0).rotate(...)`,
// `.shift(...)`, `.scale(...)` in a builder chain.
impl VMobject {
    pub fn rotated(mut self, angle: f64, axis: Vec3, about: Vec3) -> Self {
        self.rotate(angle, axis, about);
        self
    }

    pub fn shifted(mut self, vector: Vec3) -> Self {
        self.shift(vector);
        self
    }

    pub fn scaled(mut self, factor: f64, about: Vec3) -> Self {
        self.scale(factor, about);
        self
    }

    pub fn rotated_about_origin(self, angle: f64) -> Self {
        self.rotated(angle, OUT, ORIGIN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::{BLUE, RED};
    use crate::geometry::{Circle, Square};

    #[test]
    fn center_of_unit_circle_is_origin() {
        let c = Circle::new(1.0);
        let ctr = c.center();
        for v in ctr {
            assert!(v.abs() < 1e-12);
        }
    }

    #[test]
    fn shift_and_scale_bake_into_points() {
        let mut c = Circle::new(1.0);
        c.shift([2.0, 3.0, 0.0]).scale(2.0, ORIGIN);
        let (lo, hi) = c.bounds().unwrap();
        assert!((lo[0] - 2.0).abs() < 1e-9 && (hi[0] - 6.0).abs() < 1e-9);
        assert!((lo[1] - 4.0).abs() < 1e-9 && (hi[1] - 8.0).abs() < 1e-9);
    }

    #[test]
    fn interpolate_endpoints_and_alignment() {
        let square = Square::new(2.0).fill(BLUE, 1.0);
        let circle = Circle::new(1.0).fill(RED, 0.0);
        // Square has 4 curves, circle 4 curves: same count.
        let start = square.interpolate(&circle, 0.0);
        assert_eq!(start.points, square.points);
        let end = square.interpolate(&circle, 1.0);
        for (a, b) in end.points.iter().zip(&circle.points) {
            for k in 0..3 {
                assert!((a[k] - b[k]).abs() < 1e-9);
            }
        }
        let mid = square.interpolate(&circle, 0.5);
        assert!((mid.fill_opacity - 0.5).abs() < 1e-6);
        assert_eq!(mid.fill_color, BLUE.mix(RED, 0.5));
    }

    #[test]
    fn curve_alignment_preserves_corners_and_hits_target_shape() {
        let tri = crate::geometry::RegularPolygon::new(3, 1.0); // 3 curves
        let circle = Circle::new(1.0); // 4 curves
        assert_eq!(tri.num_curves(), 3);

        // Splitting a triangle up to 4 curves keeps every original corner.
        let split = tri.with_curves(4);
        assert_eq!(split.points.len(), 16);
        for vertex in [tri.points[0], tri.points[4], tri.points[8]] {
            assert!(
                split.segments().any(|s| s[0] == vertex),
                "corner {vertex:?} was lost"
            );
        }

        // Transform from a 3-curve triangle to a 4-curve circle ends exactly
        // on the circle.
        let end = tri.interpolate(&circle, 1.0);
        assert_eq!(end.points, circle.points);
        assert_eq!(end.fill_color, circle.fill_color);
        // Just before the end it is already close to the circle's first anchor.
        let almost = tri.interpolate(&circle, 0.999);
        for k in 0..3 {
            assert!((almost.points[0][k] - circle.points[0][k]).abs() < 1e-2);
        }
    }

    #[test]
    fn with_curves_never_drops_curves() {
        let circle = Circle::new(1.0);
        let same = circle.with_curves(2);
        assert_eq!(same.points, circle.points);
        assert_eq!(circle.with_curves(9).num_curves(), 9);
    }
}
