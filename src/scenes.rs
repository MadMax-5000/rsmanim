//! Built-in demo scenes, used by the CLI (`rsmanim render <name>`) and great
//! starting points for your own scenes.

use std::f64::consts::TAU;

use crate::animation::{Animation, Create, FadeIn, FadeOut, Rotate, Transform};
use crate::color::{BLUE, BLUE_C, GOLD, GRAY, GREEN, PINK, RED, YELLOW};
use crate::geometry::{Circle, Dot, RegularPolygon, Square};
use crate::graphing::Axes;
use crate::scene::Scene;
use crate::space::{ORIGIN, OUT};

/// Names of the built-in scenes, in showcase order.
pub const NAMES: &[&str] = &["hello", "graph", "orbit", "square_to_circle"];

/// Build one of the built-in scenes by name, or `None` if the name is unknown.
pub fn build(name: &str) -> Option<Scene> {
    match name {
        "hello" => Some(hello()),
        "graph" => Some(graph()),
        "orbit" => Some(orbit()),
        "square_to_circle" => Some(square_to_circle()),
        _ => None,
    }
}

/// Shapes that create, overlap, morph and rotate.
pub fn hello() -> Scene {
    let mut scene = Scene::new();
    let circle = scene.add(
        Circle::new(1.5)
            .color(BLUE)
            .fill(BLUE, 0.15)
            .stroke(BLUE, 8.0),
    );
    scene.play(Create::new(circle), 1.2);

    let square = scene.add(Square::new(2.2).color(GOLD).stroke(GOLD, 6.0));
    scene.play(FadeIn::new(square).shift([0.6, 0.0, 0.0]), 0.8);

    let hexagon = RegularPolygon::new(6, 1.6)
        .color(GREEN)
        .fill(GREEN, 0.25)
        .stroke(GREEN, 6.0);
    scene.play(Transform::new(circle, hexagon), 1.4);

    scene.play(Rotate::new(circle, TAU / 2.0), 1.6);
    scene.play(FadeOut::new(square), 0.8);
    scene.wait(0.4);
    scene
}

/// Axes with ticks and two plotted functions.
pub fn graph() -> Scene {
    let mut scene = Scene::new();
    let axes = Axes::new((-4.0, 4.0, 1.0), (-2.0, 2.0, 1.0), 10.0, 4.6);

    let x_axis = scene.add(axes.x_axis());
    let y_axis = scene.add(axes.y_axis());
    let ticks = scene.add(axes.ticks());
    scene.play_all(
        vec![Box::new(Create::new(x_axis)), Box::new(Create::new(y_axis))],
        1.0,
    );
    scene.play(FadeIn::new(ticks), 0.4);

    let sine = scene.add(
        axes.plot(|x| x.sin(), (-4.0, 4.0), 160)
            .color(BLUE_C)
            .stroke(BLUE_C, 6.0),
    );
    scene.play(Create::new(sine), 1.6);

    let parabola = scene.add(
        axes.plot(|x| x * x / 4.0 - 1.5, (-2.4, 2.4), 80)
            .color(YELLOW)
            .stroke(YELLOW, 6.0),
    );
    scene.play(Create::new(parabola), 1.4);
    scene.wait(0.5);
    scene
}

/// A sun, three planets and their orbit ring rotating around the origin.
pub fn orbit() -> Scene {
    let mut scene = Scene::new();
    let radius = 2.2;

    let ring = scene.add(Circle::new(radius).color(GRAY).stroke(GRAY, 2.0));
    let sun = scene.add(Dot::with_radius(ORIGIN, 0.35).color(YELLOW));
    scene.play_all(
        vec![Box::new(FadeIn::new(ring)), Box::new(FadeIn::new(sun))],
        0.6,
    );

    let colors = [BLUE_C, GREEN, RED];
    let mut planets = Vec::new();
    for (i, color) in colors.into_iter().enumerate() {
        let angle = TAU * i as f64 / 3.0;
        let at = [radius * angle.cos(), radius * angle.sin(), 0.0];
        let planet = Circle::new(0.32)
            .color(color)
            .fill(color, 0.95)
            .stroke(color, 4.0)
            .shifted(at);
        planets.push(scene.add(planet));
    }
    let fade_ins: Vec<Box<dyn Animation>> = planets
        .iter()
        .map(|&id| Box::new(FadeIn::new(id)) as Box<dyn Animation>)
        .collect();
    scene.play_all(fade_ins, 0.8);

    scene.play_all(
        vec![
            Box::new(Rotate::new(planets[0], TAU / 2.0)),
            Box::new(Rotate::new(planets[1], -TAU / 3.0)),
            Box::new(Rotate::new(planets[2], TAU / 4.0)),
        ],
        3.0,
    );
    scene.wait(0.4);
    scene
}

/// The classic SquareToCircle scene from Manim's README, in Rust.
pub fn square_to_circle() -> Scene {
    let mut scene = Scene::new();
    let circle = scene.add(Circle::new(1.5).fill(PINK, 0.5));
    let square = scene.add(
        Square::new(3.0)
            .color(BLUE_C)
            .rotated(-3.0 * TAU / 8.0, OUT, ORIGIN),
    );
    scene.play(Create::new(square), 1.0);
    let target = scene.mobject(circle).clone();
    scene.play(Transform::new(square, target), 1.5);
    scene.play(FadeOut::new(square), 1.0);
    scene
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_scene_builds_a_timeline() {
        for name in NAMES {
            let scene = build(name).unwrap_or_else(|| panic!("scene {name} is listed but missing"));
            assert!(!scene.frames().is_empty(), "scene {name} has no frames");
            assert!(scene.duration() > 1.0, "scene {name} is too short");
        }
        assert!(build("does-not-exist").is_none());
    }
}
