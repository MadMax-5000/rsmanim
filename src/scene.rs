//! Scene: a list of mobjects plus a timeline of sampled frames.
//!
//! This mirrors `manim/scene/scene.py` (`add`, `play`, `wait`) with one
//! simplification: instead of replaying animations at render time, every
//! 1/60 s sample of the mutable scene state is stored in world coordinates.
//! Rasterizing a frame is then a pure function of a snapshot, independent of
//! output resolution and frame rate.

use std::path::Path;

use crate::animation::Animation;
use crate::rate;
use crate::render::{self, RenderConfig, RenderError, RenderSummary};
use crate::vmobject::VMobject;

/// Animations are sampled at 60 Hz internally, like Manim's default frame rate.
pub const SAMPLES_PER_SECOND: f64 = 60.0;

/// Handle to a mobject in a [`Scene`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MobId(pub(crate) usize);

/// A Manim-style scene: add mobjects, play animations, then render.
#[derive(Debug, Default)]
pub struct Scene {
    pub(crate) mobjects: Vec<VMobject>,
    pub(crate) alive: Vec<bool>,
    // shortcut: every 60 Hz sample is stored as a world-space snapshot, so long scenes hold all frames in memory; move to keyframe tracks when scenes last minutes.
    pub(crate) frames: Vec<Vec<VMobject>>,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a mobject to the scene and get a handle for animating it.
    pub fn add(&mut self, mobject: VMobject) -> MobId {
        let id = MobId(self.mobjects.len());
        self.mobjects.push(mobject);
        self.alive.push(true);
        id
    }

    /// Current state of a mobject (after any animations played so far).
    pub fn mobject(&self, id: MobId) -> &VMobject {
        &self.mobjects[id.0]
    }

    /// Remove a mobject immediately (no fade).
    pub fn hide(&mut self, id: MobId) -> &mut Self {
        self.alive[id.0] = false;
        self
    }

    pub(crate) fn mobject_mut(&mut self, id: MobId) -> &mut VMobject {
        &mut self.mobjects[id.0]
    }

    /// Play one animation over `run_time` seconds with the default `smooth`
    /// rate function (Manim's default).
    pub fn play<A: Animation + 'static>(&mut self, animation: A, run_time: f64) -> &mut Self {
        self.play_with(animation, run_time, rate::smooth)
    }

    /// Play one animation with a custom rate function, e.g. `rate::linear`.
    pub fn play_with<A: Animation + 'static, F>(
        &mut self,
        animation: A,
        run_time: f64,
        rate_func: F,
    ) -> &mut Self
    where
        F: Fn(f64) -> f64,
    {
        self.play_all_with(vec![Box::new(animation)], run_time, rate_func)
    }

    /// Play several animations at the same time (Manim's
    /// `self.play(a, b, ...)`).
    pub fn play_all(&mut self, animations: Vec<Box<dyn Animation>>, run_time: f64) -> &mut Self {
        self.play_all_with(animations, run_time, rate::smooth)
    }

    /// Play several animations at the same time with a custom rate function.
    pub fn play_all_with(
        &mut self,
        mut animations: Vec<Box<dyn Animation>>,
        run_time: f64,
        rate_func: impl Fn(f64) -> f64,
    ) -> &mut Self {
        let samples = (run_time.max(0.0) * SAMPLES_PER_SECOND).round().max(1.0) as usize;
        for anim in &mut animations {
            anim.begin(self);
        }
        for i in 1..=samples {
            let t = i as f64 / samples as f64;
            let alpha = rate_func(t);
            for anim in &mut animations {
                anim.interpolate(alpha, self);
            }
            self.push_frame();
        }
        for anim in &mut animations {
            anim.finish(self);
        }
        self
    }

    /// Hold the current state for `duration` seconds.
    pub fn wait(&mut self, duration: f64) -> &mut Self {
        let samples = (duration.max(0.0) * SAMPLES_PER_SECOND).round() as usize;
        for _ in 0..samples {
            self.push_frame();
        }
        self
    }

    fn push_frame(&mut self) {
        let snapshot = self.snapshot();
        self.frames.push(snapshot);
    }

    /// All currently visible mobjects, in draw order.
    pub fn snapshot(&self) -> Vec<VMobject> {
        self.mobjects
            .iter()
            .zip(&self.alive)
            .filter(|(_, alive)| **alive)
            .map(|(m, _)| m.clone())
            .collect()
    }

    /// Sampled frames (60 per second) recorded by `play` and `wait`.
    pub fn frames(&self) -> &[Vec<VMobject>] {
        &self.frames
    }

    /// Total timeline duration in seconds.
    pub fn duration(&self) -> f64 {
        self.frames.len() as f64 / SAMPLES_PER_SECOND
    }

    /// Render the timeline to an MP4 (H.264) by piping raw RGBA frames to
    /// `ffmpeg`. Requires `ffmpeg` on `PATH`.
    pub fn render_video(
        &self,
        config: &RenderConfig,
        out: impl AsRef<Path>,
    ) -> Result<RenderSummary, RenderError> {
        render::render_video(self, config, out.as_ref())
    }

    /// Write every output frame as `frame_00000.png`, ... into `dir`.
    pub fn save_frames(
        &self,
        config: &RenderConfig,
        dir: impl AsRef<Path>,
    ) -> Result<RenderSummary, RenderError> {
        render::save_frames(self, config, dir.as_ref())
    }

    /// Write the last frame of the timeline as a PNG file.
    pub fn save_last_frame(
        &self,
        config: &RenderConfig,
        out: impl AsRef<Path>,
    ) -> Result<(), RenderError> {
        render::save_last_frame(self, config, out.as_ref())
    }

    /// Mobjects drawn on output frame `frame_index` (mapped from the 60 Hz
    /// samples to the configured frame rate).
    pub fn frame_mobjects(&self, config: &RenderConfig, frame_index: usize) -> Vec<VMobject> {
        if self.frames.is_empty() {
            return self.snapshot();
        }
        let idx = render::source_index(frame_index, config.fps, self.frames.len());
        self.frames[idx].clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::{Create, FadeOut};
    use crate::geometry::Circle;

    #[test]
    fn play_and_wait_sample_the_timeline_at_60hz() {
        let mut scene = Scene::new();
        let c = scene.add(Circle::new(1.0));
        scene.play(Create::new(c), 1.0);
        assert_eq!(scene.frames().len(), 60);
        assert!((scene.duration() - 1.0).abs() < 1e-9);
        scene.wait(0.5);
        assert_eq!(scene.frames().len(), 90);
        // Waiting repeats the same visible state.
        assert_eq!(scene.frames()[59].len(), 1);
        assert_eq!(scene.frames()[89][0].points, scene.frames()[59][0].points);
    }

    #[test]
    fn play_all_finishes_hidden_mobjects_together() {
        let mut scene = Scene::new();
        let a = scene.add(Circle::new(1.0));
        let b = scene.add(Circle::new(0.5));
        scene.play_all(
            vec![Box::new(FadeOut::new(a)), Box::new(FadeOut::new(b))],
            0.5,
        );
        assert!(scene.snapshot().is_empty());
        assert_eq!(scene.frames().len(), 30);
        // During the animation both are still present.
        assert_eq!(scene.frames()[0].len(), 2);
    }

    #[test]
    fn empty_scene_reports_zero_duration() {
        let scene = Scene::new();
        assert!(scene.frames().is_empty());
        assert_eq!(scene.duration(), 0.0);
    }
}
