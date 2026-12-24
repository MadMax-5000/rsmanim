//! Animations: small state machines that mutate one mobject over an `alpha`
//! in `[0, 1]`. Ported from `manim/animation/`.
//!
//! [`crate::Scene::play`] calls `begin`, then `interpolate` for every sampled
//! frame, then `finish`. Each animation snapshots what it needs in `begin`,
//! so non-monotonic rate functions (like `there_and_back`) work correctly.

use crate::scene::{MobId, Scene};
use crate::space::{scale, Vec3, ORIGIN, OUT};
use crate::vmobject::VMobject;

pub trait Animation {
    /// Capture the starting state before the first frame.
    fn begin(&mut self, scene: &mut Scene);
    /// Set the scene state at progress `alpha` (0 = start, 1 = end).
    fn interpolate(&mut self, alpha: f64, scene: &mut Scene);
    /// Called once after the last sampled frame. Defaults to `alpha = 1`.
    fn finish(&mut self, scene: &mut Scene) {
        self.interpolate(1.0, scene);
    }
}

/// Incrementally draw a mobject, following `Create` and `ShowPartial`:
/// the first half traces the outline path, the second half fades the fill in.
pub struct Create {
    id: MobId,
    original: Option<VMobject>,
}

impl Create {
    pub fn new(id: MobId) -> Self {
        Self { id, original: None }
    }
}

impl Animation for Create {
    fn begin(&mut self, scene: &mut Scene) {
        self.original = Some(scene.mobject(self.id).clone());
    }

    fn interpolate(&mut self, alpha: f64, scene: &mut Scene) {
        let Some(orig) = &self.original else { return };
        let mut outline = orig.clone();
        outline.fill_opacity = 0.0;
        let m = if alpha < 0.5 {
            let mut partial = outline.partial(0.0, alpha * 2.0);
            partial.fill_opacity = 0.0;
            partial
        } else {
            let grow = ((alpha - 0.5) * 2.0) as f32;
            let mut full = outline.clone();
            full.fill_opacity = orig.fill_opacity * grow;
            full.stroke_opacity =
                outline.stroke_opacity + (orig.stroke_opacity - outline.stroke_opacity) * grow;
            full
        };
        *scene.mobject_mut(self.id) = m;
    }
}

/// Fade a mobject in: opacity goes 0 -> 1, optionally shifting in from
/// `-shift * (1 - alpha)` and scaling from `scale` to 1 around its center.
pub struct FadeIn {
    id: MobId,
    original: Option<VMobject>,
    shift: Vec3,
    scale: f64,
}

impl FadeIn {
    pub fn new(id: MobId) -> Self {
        Self {
            id,
            original: None,
            shift: ORIGIN,
            scale: 1.0,
        }
    }

    pub fn shift(mut self, vector: Vec3) -> Self {
        self.shift = vector;
        self
    }

    pub fn scale(mut self, factor: f64) -> Self {
        self.scale = factor;
        self
    }
}

impl Animation for FadeIn {
    fn begin(&mut self, scene: &mut Scene) {
        self.original = Some(scene.mobject(self.id).clone());
    }

    fn interpolate(&mut self, alpha: f64, scene: &mut Scene) {
        let Some(orig) = &self.original else { return };
        let mut m = orig.clone();
        if self.scale != 1.0 {
            let factor = self.scale + (1.0 - self.scale) * alpha;
            m.scale(factor, orig.center());
        }
        if self.shift != ORIGIN {
            m.shift(scale(self.shift, alpha - 1.0));
        }
        m.fill_opacity *= alpha as f32;
        m.stroke_opacity *= alpha as f32;
        *scene.mobject_mut(self.id) = m;
    }
}

/// Fade a mobject out (opacity 1 -> 0, optionally drifting by `shift`), then
/// remove it from the scene.
pub struct FadeOut {
    id: MobId,
    original: Option<VMobject>,
    shift: Vec3,
}

impl FadeOut {
    pub fn new(id: MobId) -> Self {
        Self {
            id,
            original: None,
            shift: ORIGIN,
        }
    }

    pub fn shift(mut self, vector: Vec3) -> Self {
        self.shift = vector;
        self
    }
}

impl Animation for FadeOut {
    fn begin(&mut self, scene: &mut Scene) {
        self.original = Some(scene.mobject(self.id).clone());
    }

    fn interpolate(&mut self, alpha: f64, scene: &mut Scene) {
        let Some(orig) = &self.original else { return };
        let mut m = orig.clone();
        if self.shift != ORIGIN {
            m.shift(scale(self.shift, alpha));
        }
        let keep = (1.0 - alpha).clamp(0.0, 1.0) as f32;
        m.fill_opacity *= keep;
        m.stroke_opacity *= keep;
        *scene.mobject_mut(self.id) = m;
    }

    fn finish(&mut self, scene: &mut Scene) {
        self.interpolate(1.0, scene);
        scene.hide(self.id);
    }
}

/// Morph a mobject into `target`, like Manim's `Transform` (the mobject keeps
/// its identity; subsequent animations keep targeting it).
pub struct Transform {
    id: MobId,
    target: VMobject,
    from: Option<VMobject>,
}

impl Transform {
    pub fn new(id: MobId, target: VMobject) -> Self {
        Self {
            id,
            target,
            from: None,
        }
    }
}

impl Animation for Transform {
    fn begin(&mut self, scene: &mut Scene) {
        self.from = Some(scene.mobject(self.id).clone());
    }

    fn interpolate(&mut self, alpha: f64, scene: &mut Scene) {
        let Some(from) = &self.from else { return };
        *scene.mobject_mut(self.id) = from.interpolate(&self.target, alpha);
    }
}

/// Rotate a mobject by `angle` radians around `axis` through `about`.
/// Defaults: axis `OUT` (the z axis), about the world origin.
pub struct Rotate {
    id: MobId,
    angle: f64,
    axis: Vec3,
    about: Vec3,
    original: Option<VMobject>,
}

impl Rotate {
    pub fn new(id: MobId, angle: f64) -> Self {
        Self {
            id,
            angle,
            axis: OUT,
            about: ORIGIN,
            original: None,
        }
    }

    pub fn about(mut self, point: Vec3) -> Self {
        self.about = point;
        self
    }

    pub fn axis(mut self, axis: Vec3) -> Self {
        self.axis = axis;
        self
    }
}

impl Animation for Rotate {
    fn begin(&mut self, scene: &mut Scene) {
        self.original = Some(scene.mobject(self.id).clone());
    }

    fn interpolate(&mut self, alpha: f64, scene: &mut Scene) {
        let Some(orig) = &self.original else { return };
        let mut m = orig.clone();
        m.rotate(self.angle * alpha, self.axis, self.about);
        *scene.mobject_mut(self.id) = m;
    }
}

/// Scale a mobject by `factor`. Scales around `about` when set, otherwise
/// around the mobject's center (Manim's default).
pub struct Scale {
    id: MobId,
    factor: f64,
    about: Option<Vec3>,
    original: Option<(VMobject, Vec3)>,
}

impl Scale {
    pub fn new(id: MobId, factor: f64) -> Self {
        Self {
            id,
            factor,
            about: None,
            original: None,
        }
    }

    pub fn about(mut self, point: Vec3) -> Self {
        self.about = Some(point);
        self
    }
}

impl Animation for Scale {
    fn begin(&mut self, scene: &mut Scene) {
        let mob = scene.mobject(self.id).clone();
        let about = self.about.unwrap_or_else(|| mob.center());
        self.original = Some((mob, about));
    }

    fn interpolate(&mut self, alpha: f64, scene: &mut Scene) {
        let Some((orig, about)) = &self.original else {
            return;
        };
        let mut m = orig.clone();
        m.scale(self.factor.powf(alpha), *about);
        *scene.mobject_mut(self.id) = m;
    }
}

/// Translate a mobject by `vector`.
pub struct Shift {
    id: MobId,
    vector: Vec3,
    original: Option<VMobject>,
}

impl Shift {
    pub fn new(id: MobId, vector: Vec3) -> Self {
        Self {
            id,
            vector,
            original: None,
        }
    }
}

impl Animation for Shift {
    fn begin(&mut self, scene: &mut Scene) {
        self.original = Some(scene.mobject(self.id).clone());
    }

    fn interpolate(&mut self, alpha: f64, scene: &mut Scene) {
        let Some(orig) = &self.original else { return };
        let mut m = orig.clone();
        m.shift(scale(self.vector, alpha));
        *scene.mobject_mut(self.id) = m;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::{BLUE, RED};
    use crate::geometry::{Circle, Square};

    #[test]
    fn create_traces_outline_then_fades_fill() {
        let mut scene = Scene::new();
        let id = scene.add(Circle::new(1.0).fill(BLUE, 1.0));
        let mut anim = Create::new(id);
        anim.begin(&mut scene);
        anim.interpolate(0.25, &mut scene);
        let quarter = scene.mobject(id).clone();
        assert_eq!(quarter.fill_opacity, 0.0);
        assert_eq!(quarter.num_curves(), 2); // half the circle path
        anim.interpolate(0.75, &mut scene);
        let three_quarter = scene.mobject(id).clone();
        assert_eq!(three_quarter.num_curves(), 4);
        assert!((three_quarter.fill_opacity - 0.5).abs() < 1e-6);
        anim.finish(&mut scene);
        let done = scene.mobject(id);
        assert_eq!(done.num_curves(), 4);
        assert!((done.fill_opacity - 1.0).abs() < 1e-6);
    }

    #[test]
    fn fade_out_hides_the_mobject() {
        let mut scene = Scene::new();
        let id = scene.add(Circle::new(1.0));
        scene.play(FadeOut::new(id), 0.5);
        assert!(scene.snapshot().is_empty());
        assert_eq!(scene.frames().len(), 30);
    }

    #[test]
    fn transform_ends_exactly_on_target() {
        let mut scene = Scene::new();
        let id = scene.add(Square::new(2.0).fill(BLUE, 1.0));
        let target = Circle::new(1.0).fill(RED, 0.5);
        let mut anim = Transform::new(id, target.clone());
        anim.begin(&mut scene);
        anim.interpolate(0.5, &mut scene);
        assert!((scene.mobject(id).fill_opacity - 0.75).abs() < 1e-6);
        anim.finish(&mut scene);
        assert_eq!(scene.mobject(id).points, target.points);
        assert_eq!(scene.mobject(id).fill_color, RED);
    }

    #[test]
    fn rotate_scale_shift_compose_from_snapshots() {
        let mut scene = Scene::new();
        let id = scene.add(Square::new(2.0));
        let mut rotate = Rotate::new(id, std::f64::consts::FRAC_PI_2);
        rotate.begin(&mut scene);
        rotate.interpolate(1.0, &mut scene);
        let (lo, hi) = scene.mobject(id).bounds().unwrap();
        assert!((lo[0] + 1.0).abs() < 1e-9 && (hi[1] - 1.0).abs() < 1e-9);

        let mut scale = Scale::new(id, 0.5);
        scale.begin(&mut scene);
        scale.interpolate(1.0, &mut scene);
        let (lo, hi) = scene.mobject(id).bounds().unwrap();
        assert!((hi[0] - 0.5).abs() < 1e-9 && (lo[0] + 0.5).abs() < 1e-9);

        let mut shift = Shift::new(id, [1.0, 2.0, 0.0]);
        shift.begin(&mut scene);
        shift.interpolate(1.0, &mut scene);
        let c = scene.mobject(id).center();
        assert!((c[0] - 1.0).abs() < 1e-9 && (c[1] - 2.0).abs() < 1e-9);
    }
}
