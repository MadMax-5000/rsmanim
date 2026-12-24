//! Cubic Bézier math, ported from `manim/utils/bezier.py`.
//!
//! A path is stored the Manim way: a flat `Vec<Vec3>` in groups of four
//! control points `(anchor, handle, handle, anchor)` per cubic segment.

use crate::space::{lerp, Vec3};

/// Evaluate a cubic Bézier curve at `t` with de Casteljau's algorithm.
pub fn cubic_at(p: &[Vec3; 4], t: f64) -> Vec3 {
    let q0 = lerp(p[0], p[1], t);
    let q1 = lerp(p[1], p[2], t);
    let q2 = lerp(p[2], p[3], t);
    let r0 = lerp(q0, q1, t);
    let r1 = lerp(q1, q2, t);
    lerp(r0, r1, t)
}

/// Split a cubic curve at `t` into its `[0, t]` and `[t, 1]` halves.
pub fn split_cubic(p: &[Vec3; 4], t: f64) -> ([Vec3; 4], [Vec3; 4]) {
    let q0 = lerp(p[0], p[1], t);
    let q1 = lerp(p[1], p[2], t);
    let q2 = lerp(p[2], p[3], t);
    let r0 = lerp(q0, q1, t);
    let r1 = lerp(q1, q2, t);
    let s = lerp(r0, r1, t);
    ([p[0], q0, r0, s], [s, r1, q2, p[3]])
}

/// The portion of a cubic curve on `[a, b]`, as four new control points.
/// Matches `partial_bezier_points` in Manim.
pub fn partial_cubic(p: &[Vec3; 4], a: f64, b: f64) -> [Vec3; 4] {
    let a = a.clamp(0.0, 1.0);
    let b = b.clamp(0.0, 1.0);
    if a >= 1.0 {
        return [p[3]; 4];
    }
    if b <= 0.0 {
        return [p[0]; 4];
    }
    if b <= a {
        return [cubic_at(p, a); 4];
    }
    let (_, right) = split_cubic(p, a);
    let u = (b - a) / (1.0 - a);
    let (mid, _) = split_cubic(&right, u);
    mid
}

/// The portion `[a, b]` of a full path (groups of four points).
/// Returns an empty path when `b <= a`.
pub fn partial_path_points(points: &[Vec3], a: f64, b: f64) -> Vec<Vec3> {
    let n = points.len() / 4;
    let a = a.clamp(0.0, 1.0);
    let b = b.clamp(0.0, 1.0);
    if n == 0 || b <= a {
        return Vec::new();
    }
    let start = a * n as f64;
    let end = b * n as f64;
    let first = start.floor() as usize;
    let last = (end.ceil() as usize).min(n);
    let mut out = Vec::with_capacity((last - first) * 4);
    for i in first..last {
        let seg = [
            points[4 * i],
            points[4 * i + 1],
            points[4 * i + 2],
            points[4 * i + 3],
        ];
        let local_a = (start - i as f64).max(0.0);
        let local_b = (end - i as f64).min(1.0);
        let sub = if local_a <= 0.0 && local_b >= 1.0 {
            seg
        } else {
            partial_cubic(&seg, local_a, local_b)
        };
        out.extend_from_slice(&sub);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_cubic() -> [Vec3; 4] {
        // Straight line from (0,0,0) to (10,0,0) with linear handles.
        [
            [0.0, 0.0, 0.0],
            [10.0 / 3.0, 0.0, 0.0],
            [20.0 / 3.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
        ]
    }

    fn curved() -> [Vec3; 4] {
        [
            [0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            [2.0, 2.0, 0.0],
            [2.0, 0.0, 0.0],
        ]
    }

    #[test]
    fn cubic_endpoints() {
        let p = curved();
        assert_eq!(cubic_at(&p, 0.0), p[0]);
        assert_eq!(cubic_at(&p, 1.0), p[3]);
    }

    #[test]
    fn split_keeps_the_curve() {
        let p = curved();
        let mid = cubic_at(&p, 0.3);
        let (l, r) = split_cubic(&p, 0.3);
        assert_eq!(l[0], p[0]);
        assert_eq!(l[3], mid);
        assert_eq!(r[0], mid);
        assert_eq!(r[3], p[3]);
        // Right half at local 0.5 is the original curve at 0.65.
        let expected = cubic_at(&p, 0.65);
        let got = cubic_at(&r, 0.5);
        for k in 0..3 {
            assert!((expected[k] - got[k]).abs() < 1e-12);
        }
    }

    #[test]
    fn partial_cubic_bounds() {
        let p = curved();
        assert_eq!(partial_cubic(&p, 0.0, 1.0), p);
        let sub = partial_cubic(&p, 0.25, 0.75);
        assert_eq!(sub[0], cubic_at(&p, 0.25));
        assert_eq!(sub[3], cubic_at(&p, 0.75));
        let mid = cubic_at(&sub, 0.5);
        let expected = cubic_at(&p, 0.5);
        for k in 0..3 {
            assert!((expected[k] - mid[k]).abs() < 1e-12);
        }
    }

    #[test]
    fn partial_path_walks_equal_curve_fractions() {
        let pts: Vec<Vec3> = line_cubic().to_vec();
        // First half of the single cubic.
        let half = partial_path_points(&pts, 0.0, 0.5);
        assert_eq!(half.len(), 4);
        assert!((half[3][0] - 5.0).abs() < 1e-9);
        assert!(partial_path_points(&pts, 0.5, 0.5).is_empty());
    }
}
