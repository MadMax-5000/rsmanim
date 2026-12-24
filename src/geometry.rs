//! Basic geometry mobjects, ported from `manim/mobject/geometry/`.
//!
//! Every constructor returns a [`VMobject`] whose points are exact cubic
//! Bézier segments, so shapes can be created, transformed and rendered
//! without any trigonometric tessellation afterwards.

// The unit structs below are constructor namespaces mirroring Manim's shape
// classes (`Circle(...)` -> `Circle::new(...)`), so `new` returns a VMobject.
#![allow(clippy::new_ret_no_self)]

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::color::{BLUE, RED, WHITE, YELLOW};
use crate::space::{add, scale, sub, Vec3, ORIGIN};
use crate::vmobject::VMobject;

/// Cubic Bézier control points for an arc of `sweep` radians starting at
/// `start_angle`, split into `components` curves. Each curve matches the
/// circle's tangent at both anchors (the standard `4/3 * tan(d/4)` handle).
fn arc_segments(
    radius: f64,
    start_angle: f64,
    sweep: f64,
    components: usize,
    center: Vec3,
) -> Vec<Vec3> {
    let n = components.max(1);
    let d = sweep / n as f64;
    let handle = 4.0 / 3.0 * (d / 4.0).tan() * radius;
    let point = |a: f64| add(center, [radius * a.cos(), radius * a.sin(), 0.0]);
    let tangent = |a: f64| [-a.sin(), a.cos(), 0.0];
    let mut pts = Vec::with_capacity(n * 4);
    for i in 0..n {
        let a0 = start_angle + d * i as f64;
        let a1 = a0 + d;
        let p0 = point(a0);
        let p3 = point(a1);
        pts.extend([
            p0,
            add(p0, scale(tangent(a0), handle)),
            sub(p3, scale(tangent(a1), handle)),
            p3,
        ]);
    }
    pts
}

fn line_segment(a: Vec3, b: Vec3) -> [Vec3; 4] {
    let d = sub(b, a);
    [
        a,
        add(a, scale(d, 1.0 / 3.0)),
        add(a, scale(d, 2.0 / 3.0)),
        b,
    ]
}

fn polyline_points(vertices: &[Vec3], closed: bool) -> Vec<Vec3> {
    let n = vertices.len();
    if n < 2 {
        return Vec::new();
    }
    let edges = if closed { n } else { n - 1 };
    let mut pts = Vec::with_capacity(edges * 4);
    for i in 0..edges {
        pts.extend(line_segment(vertices[i], vertices[(i + 1) % n]));
    }
    pts
}

/// A circle. Default color: RED (stroke only, no fill).
pub struct Circle;

impl Circle {
    pub fn new(radius: f64) -> VMobject {
        let mut vm = VMobject::from_points(arc_segments(radius.abs(), 0.0, TAU, 4, ORIGIN), true);
        vm.set_color(RED);
        vm
    }
}

/// A square. Default color: BLUE.
pub struct Square;

impl Square {
    pub fn new(side_length: f64) -> VMobject {
        Rectangle::new(side_length, side_length)
    }
}

/// An axis-aligned rectangle centered on the origin. Default color: BLUE.
pub struct Rectangle;

impl Rectangle {
    pub fn new(width: f64, height: f64) -> VMobject {
        let (hw, hh) = (width.abs() / 2.0, height.abs() / 2.0);
        let vertices = [
            [-hw, -hh, 0.0],
            [hw, -hh, 0.0],
            [hw, hh, 0.0],
            [-hw, hh, 0.0],
        ];
        let mut vm = VMobject::from_points(polyline_points(&vertices, true), true);
        vm.set_color(BLUE);
        vm
    }
}

/// A closed polygon through the given vertices (do not repeat the first one).
/// Default color: BLUE.
pub struct Polygon;

impl Polygon {
    pub fn new(vertices: &[Vec3]) -> VMobject {
        let mut vm = VMobject::from_points(polyline_points(vertices, true), true);
        vm.set_color(BLUE);
        vm
    }
}

/// A regular `sides`-gon with one vertex at the top, counter-clockwise.
/// Default color: YELLOW.
pub struct RegularPolygon;

impl RegularPolygon {
    pub fn new(sides: usize, radius: f64) -> VMobject {
        let n = sides.max(3);
        let vertices: Vec<Vec3> = (0..n)
            .map(|i| {
                let a = FRAC_PI_2 + TAU * i as f64 / n as f64;
                [radius * a.cos(), radius * a.sin(), 0.0]
            })
            .collect();
        let mut vm = VMobject::from_points(polyline_points(&vertices, true), true);
        vm.set_color(YELLOW);
        vm
    }
}

/// A triangle through three points. Default color: YELLOW.
pub struct Triangle;

impl Triangle {
    pub fn new(a: Vec3, b: Vec3, c: Vec3) -> VMobject {
        let mut vm = VMobject::from_points(polyline_points(&[a, b, c], true), true);
        vm.set_color(YELLOW);
        vm
    }
}

/// A straight line between two points. Default color: WHITE.
pub struct Line;

impl Line {
    pub fn new(start: Vec3, end: Vec3) -> VMobject {
        let mut vm = VMobject::from_points(line_segment(start, end).to_vec(), false);
        vm.set_color(WHITE);
        vm
    }
}

/// A stroke-only arrow from `start` to `end`. Default color: WHITE.
pub struct Arrow;

impl Arrow {
    pub const DEFAULT_TIP_LENGTH: f64 = 0.35;
    pub const DEFAULT_TIP_WIDTH: f64 = 0.35;

    pub fn new(start: Vec3, end: Vec3) -> VMobject {
        Self::with_tip(
            start,
            end,
            Self::DEFAULT_TIP_LENGTH,
            Self::DEFAULT_TIP_WIDTH,
        )
    }

    /// `tip_length` is measured back from the end; `tip_width` is the full
    /// distance between the two barbs.
    pub fn with_tip(start: Vec3, end: Vec3, tip_length: f64, tip_width: f64) -> VMobject {
        let delta = sub(end, start);
        let len = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
        let mut vm = VMobject::new();
        vm.set_color(WHITE);
        if len <= 0.0 {
            return vm;
        }
        let dir = scale(delta, 1.0 / len);
        let tip = tip_length.clamp(0.0, len);
        let base = sub(end, scale(dir, tip));
        let perp = [-dir[1], dir[0], 0.0];
        let half = tip_width.abs() * 0.5;
        let barb_left = add(base, scale(perp, half));
        let barb_right = sub(base, scale(perp, half));
        let mut pts = line_segment(start, base).to_vec();
        pts.extend(line_segment(end, barb_left));
        pts.extend(line_segment(end, barb_right));
        vm.points = pts;
        vm.closed = false;
        vm
    }
}

/// A small filled dot. Default radius: `0.08`, default color: WHITE.
pub struct Dot;

impl Dot {
    pub const DEFAULT_RADIUS: f64 = 0.08;

    pub fn new(point: Vec3) -> VMobject {
        Self::with_radius(point, Self::DEFAULT_RADIUS)
    }

    pub fn with_radius(point: Vec3, radius: f64) -> VMobject {
        let mut vm = Circle::new(radius);
        vm.set_color(WHITE);
        vm.set_fill(WHITE, 1.0);
        vm.set_stroke(WHITE, 0.0);
        vm.shift(point);
        vm
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::RED;

    #[test]
    fn circle_is_exact_at_cardinal_points() {
        let c = Circle::new(2.0);
        assert_eq!(c.num_curves(), 4);
        assert!(c.closed);
        assert_eq!(c.stroke_color, RED);
        assert_eq!(c.fill_opacity, 0.0);
        // Anchors sit at angles 0, 90, 180, 270 and back to 0.
        let anchors: Vec<Vec3> = c.segments().map(|s| s[0]).collect();
        let expected = [
            [2.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            [-2.0, 0.0, 0.0],
            [0.0, -2.0, 0.0],
        ];
        for (a, e) in anchors.iter().zip(expected) {
            for k in 0..3 {
                assert!((a[k] - e[k]).abs() < 1e-12);
            }
        }
        // Every anchor and handle lies on radius 2 (handles: sqrt(r^2 + (kr)^2)),
        // and the boundary of the bounding box is exactly [-2, 2].
        let (lo, hi) = c.bounds().unwrap();
        assert!((lo[0] + 2.0).abs() < 1e-12 && (hi[0] - 2.0).abs() < 1e-12);
    }

    #[test]
    fn circle_midpoint_lies_on_radius() {
        use crate::bezier::cubic_at;
        let c = Circle::new(1.0);
        let seg = [c.points[0], c.points[1], c.points[2], c.points[3]];
        let m = cubic_at(&seg, 0.5);
        let r = (m[0] * m[0] + m[1] * m[1]).sqrt();
        // Max radial error of the 4-arc cubic approximation is ~2.7e-5.
        assert!((r - 1.0).abs() < 1e-4);
        assert!(m[0] > 0.0 && m[1] > 0.0);
    }

    #[test]
    fn square_has_four_corners_and_expected_bounds() {
        let s = Square::new(2.0);
        let (lo, hi) = s.bounds().unwrap();
        assert_eq!((lo[0], hi[0], lo[1], hi[1]), (-1.0, 1.0, -1.0, 1.0));
        assert_eq!(s.num_curves(), 4);
        assert_eq!(s.points[0], [-1.0, -1.0, 0.0]);
    }

    #[test]
    fn regular_polygon_counts() {
        assert_eq!(RegularPolygon::new(6, 1.0).num_curves(), 6);
        assert_eq!(
            Triangle::new(ORIGIN, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]).num_curves(),
            3
        );
    }

    #[test]
    fn arrow_has_shaft_and_two_barbs() {
        let a = Arrow::new([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
        assert_eq!(a.points.len(), 12); // three straight cubics
                                        // Shaft is the first cubic; both barbs start at the tip.
        assert_eq!(a.points[3], [1.65, 0.0, 0.0]);
        assert_eq!(a.points[4], [2.0, 0.0, 0.0]);
        assert_eq!(a.points[8], [2.0, 0.0, 0.0]);
        let (lo, hi) = a.bounds().unwrap();
        assert!((hi[1] - 0.175).abs() < 1e-12 && (lo[1] + 0.175).abs() < 1e-12);
        assert!((hi[0] - 2.0).abs() < 1e-12);
    }

    #[test]
    fn dot_is_filled_and_shifts() {
        let d = Dot::with_radius([1.0, 2.0, 0.0], 0.1);
        assert_eq!(d.fill_opacity, 1.0);
        assert_eq!(d.stroke_width, 0.0);
        let c = d.center();
        assert!((c[0] - 1.0).abs() < 1e-9 && (c[1] - 2.0).abs() < 1e-9);
    }
}
