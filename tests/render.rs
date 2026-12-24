//! Rendering smoke tests: a frame with known geometry must produce the
//! expected pixels, and a timeline must produce the expected frame count.

use std::f64::consts::TAU;

use rsmanim::*;

fn small_config() -> RenderConfig {
    RenderConfig::new(160, 90, 30)
}

#[test]
fn circle_fill_hits_the_right_pixels() {
    // Frame is 16:9 at 160x90: world width = 8 * 160/90 = 14.222, height = 8.
    // A radius-1 filled circle around the origin covers ~11 px around center.
    let mob = Circle::new(1.0).fill(BLUE, 1.0).stroke(BLUE, 0.0);
    let pixmap = rasterize(&[mob], &small_config()).expect("frame rasterizes");

    // Center pixel is blue (tiny-skia stores premultiplied RGBA; alpha = 255).
    let center = pixmap.pixel(80, 45).expect("center pixel");
    assert!(center.alpha() == 255, "center must be opaque");
    assert!(center.blue() > 200, "expected blue center, got {center:?}");
    assert!(
        center.red() < 130,
        "expected blue, not white, got {center:?}"
    );

    // Corners stay background (black).
    let corner = pixmap.pixel(0, 0).expect("corner pixel");
    assert_eq!(
        (corner.red(), corner.green(), corner.blue(), corner.alpha()),
        (0, 0, 0, 255)
    );

    // Just outside the circle to the right (world x = 2.0 -> px 80 + 2*11.25 = 102.5).
    let outside = pixmap.pixel(106, 45).expect("outside pixel");
    assert_eq!(outside.red(), 0);
    assert_eq!(outside.blue(), 0);
}

#[test]
fn y_axis_points_up_in_world_space() {
    // A filled square at world (0, +2) must land ABOVE the center in the image
    // (smaller pixel y), matching Manim's +y = up convention.
    let mob = Square::new(1.0)
        .fill(YELLOW, 1.0)
        .stroke(YELLOW, 0.0)
        .shifted([0.0, 2.0, 0.0]);
    let pixmap = rasterize(&[mob], &small_config()).expect("frame rasterizes");
    // 2 world units up = 2 * (90/8) = 22.5 px -> pixel y ~ 22 from the top.
    let above = pixmap.pixel(80, 22).expect("above pixel");
    assert!(
        above.yellow_ish(),
        "expected yellow above center, got {above:?}"
    );
    let below = pixmap.pixel(80, 68).expect("below pixel");
    assert_eq!(below.red(), 0);
    assert_eq!(below.green(), 0);
}

trait PixelCheck {
    fn yellow_ish(self) -> bool;
}

impl PixelCheck for tiny_skia::PremultipliedColorU8 {
    fn yellow_ish(self) -> bool {
        self.red() > 200 && self.green() > 180 && self.blue() < 160
    }
}

#[test]
fn timeline_drives_pixels_over_time() {
    let mut scene = Scene::new();
    let c = scene.add(Circle::new(2.0).fill(RED, 1.0).stroke(RED, 0.0));
    scene.play(Create::new(c), 1.0);
    let config = small_config();
    assert_eq!(output_frame_count(&scene, config.fps), 30);

    // First output frame: the circle has only just started being drawn, so the
    // center is still background. The last frame is fully filled.
    let first = render_scene_frame(&scene, &config, 0).expect("first frame");
    let last = render_scene_frame(&scene, &config, 29).expect("last frame");
    let first_center = first.pixel(80, 45).expect("pixel");
    let last_center = last.pixel(80, 45).expect("pixel");
    assert_eq!(
        first_center.red(),
        0,
        "first frame should still be mostly empty"
    );
    assert!(last_center.red() > 200, "last frame should be filled red");
}

#[test]
fn transform_moves_render_from_square_to_circle() {
    // A small filled square in the corner of the frame is shown, then
    // transformed into a circle centered at origin; the final frame's center
    // must be filled and the old corner must be empty.
    let mut scene = Scene::new();
    let target = Circle::new(2.0).fill(BLUE, 1.0).stroke(BLUE, 0.0);
    let start = Square::new(0.5)
        .fill(BLUE, 1.0)
        .stroke(BLUE, 0.0)
        .shifted([-6.0, 3.0, 0.0]);
    let id = scene.add(start);
    scene.play(Transform::new(id, target), 1.0);
    let config = small_config();
    let last = render_scene_frame(&scene, &config, 29).expect("last frame");
    assert!(last.pixel(80, 45).expect("center").blue() > 200);
    // Old square location (-6, +3) -> px x = ( -6/14.222 + 0.5)*160 = 12.5, y = (0.5 - 3/8)*90 = 11.25.
    let old = last.pixel(12, 11).expect("old corner");
    assert_eq!(old.blue(), 0);
}

#[test]
fn png_encoding_produces_png_signature() {
    let mob = Circle::new(1.0).fill(GREEN, 1.0);
    let pixmap = rasterize(&[mob], &small_config()).expect("frame");
    let png = encode_png(&pixmap).expect("png");
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
}

#[test]
fn rotated_arrow_keeps_its_tip() {
    // Sanity check for the rotate rate + transform helpers together.
    let mut a = Arrow::new([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    a.rotate(TAU / 4.0, OUT, ORIGIN);
    let (lo, hi) = a.bounds().expect("bounds");
    // The arrow now points up: tip at y = 2, barbs spread 0.175 to either side of x = 0.
    assert!((hi[1] - 2.0).abs() < 1e-9);
    assert!((lo[1]).abs() < 1e-9);
    assert!((lo[0] + 0.175).abs() < 1e-9 && (hi[0] - 0.175).abs() < 1e-9);
}
