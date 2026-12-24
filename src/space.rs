//! 3D vector helpers. Manim builds on NumPy arrays; rsmanim uses plain `[f64; 3]`.

pub type Vec3 = [f64; 3];

pub const ORIGIN: Vec3 = [0.0, 0.0, 0.0];
pub const UP: Vec3 = [0.0, 1.0, 0.0];
pub const DOWN: Vec3 = [0.0, -1.0, 0.0];
pub const LEFT: Vec3 = [-1.0, 0.0, 0.0];
pub const RIGHT: Vec3 = [1.0, 0.0, 0.0];
pub const OUT: Vec3 = [0.0, 0.0, 1.0];

#[inline]
pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
pub fn scale(v: Vec3, s: f64) -> Vec3 {
    [v[0] * s, v[1] * s, v[2] * s]
}

#[inline]
pub fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
pub fn norm(v: Vec3) -> f64 {
    dot(v, v).sqrt()
}

#[inline]
pub fn normalize(v: Vec3) -> Vec3 {
    let n = norm(v);
    if n == 0.0 {
        v
    } else {
        scale(v, 1.0 / n)
    }
}

#[inline]
pub fn lerp(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Rotate `v` around `axis` by `angle` radians (Rodrigues' rotation formula).
pub fn rotate(v: Vec3, angle: f64, axis: Vec3) -> Vec3 {
    let k = normalize(axis);
    let (sin, cos) = angle.sin_cos();
    add(
        add(scale(v, cos), scale(cross(k, v), sin)),
        scale(k, dot(k, v) * (1.0 - cos)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    #[test]
    fn rotate_right_by_quarter_turn_is_up() {
        let r = rotate(RIGHT, TAU / 4.0, OUT);
        assert!((r[0]).abs() < 1e-12 && (r[1] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn lerp_hits_both_ends() {
        assert_eq!(lerp(LEFT, RIGHT, 0.0), LEFT);
        assert_eq!(lerp(LEFT, RIGHT, 1.0), RIGHT);
    }
}
