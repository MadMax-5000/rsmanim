//! The SquareToCircle scene from Manim's README, written against rsmanim.
//!
//! Run with `cargo run --release --example square_to_circle`.

use std::f64::consts::TAU;

use rsmanim::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut scene = Scene::new();

    // Circle() in Manim: radius 1, stroke only. Fill it pink at 50% opacity.
    let circle = scene.add(Circle::new(1.5).fill(PINK, 0.5));

    // Square() in Manim: side length 2. Rotate it by -3/8 of a turn.
    let square = scene.add(
        Square::new(3.0)
            .color(BLUE_C)
            .rotated(-3.0 * TAU / 8.0, OUT, ORIGIN),
    );

    scene.play(Create::new(square), 1.0);

    // Transform(square, circle): morph the square into the circle's shape.
    let target = scene.mobject(circle).clone();
    scene.play(Transform::new(square, target), 1.5);

    scene.play(FadeOut::new(square), 1.0);

    let config = RenderConfig::from_quality(Quality::Medium);
    let summary = scene.render_video(&config, "out/square_to_circle.mp4")?;
    println!(
        "wrote out/square_to_circle.mp4 ({}x{}, {} frames, {:.1}s)",
        summary.width, summary.height, summary.frames, summary.seconds
    );
    Ok(())
}
