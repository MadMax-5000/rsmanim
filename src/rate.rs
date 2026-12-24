//! Rate functions (easing curves), ported from `manim/utils/rate_functions.py`.
//! Every function maps `t` in `[0, 1]` to an animation progress; values
//! outside `[0, 1]` are clamped like Manim's `unit_interval` decorator.

pub fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

pub fn linear(t: f64) -> f64 {
    t.clamp(0.0, 1.0)
}

/// Manim's default rate function: a logistic S-curve.
pub fn smooth(t: f64) -> f64 {
    smooth_with_inflection(t, 10.0)
}

pub fn smooth_with_inflection(t: f64, inflection: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    let error = sigmoid(-inflection / 2.0);
    ((sigmoid(inflection * (t - 0.5)) - error) / (1.0 - 2.0 * error)).clamp(0.0, 1.0)
}

pub fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn smootherstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

pub fn smoothererstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * t * (35.0 - 84.0 * t + t * t * (70.0 - 20.0 * t))
}

pub fn rush_into(t: f64) -> f64 {
    2.0 * smooth(t / 2.0)
}

pub fn rush_from(t: f64) -> f64 {
    (2.0 * smooth(t / 2.0 + 0.5) - 1.0).clamp(0.0, 1.0)
}

pub fn slow_into(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    (1.0 - (1.0 - t) * (1.0 - t)).sqrt()
}

pub fn double_smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        0.5 * smooth(2.0 * t)
    } else {
        0.5 * (1.0 + smooth(2.0 * t - 1.0))
    }
}

/// Go from 0 to 1 and back to 0 over the run.
pub fn there_and_back(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    smooth(if t < 0.5 { 2.0 * t } else { 2.0 * (1.0 - t) })
}

/// Like `there_and_back` but holds at 1 for the middle third.
pub fn there_and_back_with_pause(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    let pause_ratio = 1.0 / 3.0;
    let a = 2.0 / (1.0 - pause_ratio);
    if t < 0.5 - pause_ratio / 2.0 {
        smooth(a * t)
    } else if t < 0.5 + pause_ratio / 2.0 {
        1.0
    } else {
        smooth(a * (1.0 - t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_functions_run_from_zero_to_one() {
        for f in [
            linear as fn(f64) -> f64,
            smooth,
            smoothstep,
            smootherstep,
            smoothererstep,
            rush_into,
            rush_from,
            slow_into,
            double_smooth,
        ] {
            assert!(f(0.0).abs() < 1e-9, "start: {}", f(0.0));
            assert!((f(1.0) - 1.0).abs() < 1e-9, "end: {}", f(1.0));
        }
    }

    #[test]
    fn smooth_is_symmetric_and_clamped() {
        assert!((smooth(0.5) - 0.5).abs() < 1e-9);
        let a = smooth(0.3);
        let b = smooth(0.7);
        assert!((a + b - 1.0).abs() < 1e-9);
        assert_eq!(smooth(-3.0), 0.0);
        assert_eq!(smooth(3.0), 1.0);
    }

    #[test]
    fn there_and_back_returns_home() {
        assert_eq!(there_and_back(0.0), 0.0);
        assert!((there_and_back(0.5) - 1.0).abs() < 1e-9);
        assert_eq!(there_and_back(1.0), 0.0);
    }
}
