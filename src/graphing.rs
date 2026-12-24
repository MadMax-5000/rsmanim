//! Coordinate axes and function plots, a small slice of
//! `manim/mobject/graphing/axes.py` and `functions.py`.

use crate::color::{GRAY, WHITE};
use crate::geometry::Arrow;
use crate::space::Vec3;
use crate::vmobject::VMobject;

/// A 2D coordinate system drawn at the world origin.
///
/// `x_range` and `y_range` are `(min, max, step)`; `x_length` and `y_length`
/// are the on-screen sizes in Manim units (the default frame is 14.22 x 8).
#[derive(Clone, Debug)]
pub struct Axes {
    pub x_range: (f64, f64, f64),
    pub y_range: (f64, f64, f64),
    pub x_length: f64,
    pub y_length: f64,
}

impl Axes {
    pub fn new(
        x_range: (f64, f64, f64),
        y_range: (f64, f64, f64),
        x_length: f64,
        y_length: f64,
    ) -> Self {
        Self {
            x_range,
            y_range,
            x_length,
            y_length,
        }
    }

    /// Map graph coordinates `(x, y)` to a world-space point.
    pub fn coords_to_point(&self, x: f64, y: f64) -> Vec3 {
        let (x0, x1, _) = self.x_range;
        let (y0, y1, _) = self.y_range;
        let u = (x - x0) / (x1 - x0);
        let v = (y - y0) / (y1 - y0);
        [(u - 0.5) * self.x_length, (v - 0.5) * self.y_length, 0.0]
    }

    /// The horizontal axis as an arrow through `y = 0`.
    pub fn x_axis(&self) -> VMobject {
        let mut axis = Arrow::with_tip(
            self.coords_to_point(self.x_range.0, 0.0),
            self.coords_to_point(self.x_range.1, 0.0),
            0.3,
            0.24,
        );
        axis.set_color(WHITE);
        axis.set_stroke(WHITE, 3.0);
        axis
    }

    /// The vertical axis as an arrow through `x = 0`.
    pub fn y_axis(&self) -> VMobject {
        let mut axis = Arrow::with_tip(
            self.coords_to_point(0.0, self.y_range.0),
            self.coords_to_point(0.0, self.y_range.1),
            0.3,
            0.24,
        );
        axis.set_color(WHITE);
        axis.set_stroke(WHITE, 3.0);
        axis
    }

    /// Short tick marks along both axes at every step, as one stroke path.
    pub fn ticks(&self) -> VMobject {
        let (x0, x1, x_step) = self.x_range;
        let (y0, y1, y_step) = self.y_range;
        let half = 0.06;
        let mut pts: Vec<Vec3> = Vec::new();
        let mut add_line = |a: Vec3, b: Vec3| {
            let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let third = [d[0] / 3.0, d[1] / 3.0, d[2] / 3.0];
            pts.extend([
                a,
                [a[0] + third[0], a[1] + third[1], a[2] + third[2]],
                [b[0] - third[0], b[1] - third[1], b[2] - third[2]],
                b,
            ]);
        };
        if x_step > 0.0 {
            let mut x = (x0 / x_step).ceil() * x_step;
            while x <= x1 + 1e-9 {
                let p = self.coords_to_point(x, 0.0);
                add_line([p[0], p[1] - half, 0.0], [p[0], p[1] + half, 0.0]);
                x += x_step;
            }
        }
        if y_step > 0.0 {
            let mut y = (y0 / y_step).ceil() * y_step;
            while y <= y1 + 1e-9 {
                let p = self.coords_to_point(0.0, y);
                add_line([p[0] - half, p[1], 0.0], [p[0] + half, p[1], 0.0]);
                y += y_step;
            }
        }
        let mut vm = VMobject::from_points(pts, false);
        vm.set_color(GRAY);
        vm.set_stroke(GRAY, 2.0);
        vm
    }

    /// Sample `f(x)` over `x_range` and connect the samples into a smooth
    /// stroked path. Non-finite values are skipped.
    pub fn plot(&self, f: impl Fn(f64) -> f64, x_range: (f64, f64), samples: usize) -> VMobject {
        let n = samples.max(1);
        let (xa, xb) = x_range;
        let points: Vec<(f64, f64)> = (0..=n)
            .map(|i| xa + (xb - xa) * i as f64 / n as f64)
            .filter_map(|x| {
                let y = f(x);
                if y.is_finite() {
                    Some((x, y))
                } else {
                    None
                }
            })
            .collect();
        let mut pts = Vec::with_capacity(points.len().saturating_sub(1) * 4);
        for w in points.windows(2) {
            let a = self.coords_to_point(w[0].0, w[0].1);
            let b = self.coords_to_point(w[1].0, w[1].1);
            let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            pts.extend([
                a,
                [a[0] + d[0] / 3.0, a[1] + d[1] / 3.0, a[2] + d[2] / 3.0],
                [b[0] - d[0] / 3.0, b[1] - d[1] / 3.0, b[2] - d[2] / 3.0],
                b,
            ]);
        }
        let mut vm = VMobject::from_points(pts, false);
        vm.set_color(WHITE);
        vm
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coords_map_corners_and_origin() {
        let axes = Axes::new((-4.0, 4.0, 1.0), (-2.0, 2.0, 1.0), 8.0, 4.0);
        assert_eq!(axes.coords_to_point(0.0, 0.0), [0.0, 0.0, 0.0]);
        assert_eq!(axes.coords_to_point(-4.0, -2.0), [-4.0, -2.0, 0.0]);
        assert_eq!(axes.coords_to_point(4.0, 2.0), [4.0, 2.0, 0.0]);
        assert_eq!(axes.coords_to_point(2.0, 1.0), [2.0, 1.0, 0.0]);
    }

    #[test]
    fn plot_follows_the_function() {
        // With symmetric ranges and equal lengths the world coordinates
        // coincide with the graph coordinates.
        let axes = Axes::new((-2.0, 2.0, 1.0), (-2.0, 2.0, 1.0), 4.0, 4.0);
        let p = axes.plot(|x| x * x, (-2.0, 2.0), 8);
        assert_eq!(p.num_curves(), 8);
        // First sample is (-2, 4); last is (2, 4).
        let first = p.points[0];
        let last = p.points[p.points.len() - 1];
        assert!((first[0] + 2.0).abs() < 1e-12 && (first[1] - 4.0).abs() < 1e-12);
        assert!((last[0] - 2.0).abs() < 1e-12 && (last[1] - 4.0).abs() < 1e-12);
        // The middle sample (x = 0, y = 0) sits at the world origin.
        let mid = p.points[4 * 4];
        for v in mid {
            assert!(v.abs() < 1e-12);
        }
    }
}
