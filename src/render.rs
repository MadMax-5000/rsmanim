//! Rasterizing and encoding: cubic paths -> pixels (`tiny-skia`) -> PNG or
//! H.264 video (via `ffmpeg`).

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform,
};

use crate::color::{Rgba, BLACK};
use crate::scene::{Scene, SAMPLES_PER_SECOND};
use crate::space::Vec3;
use crate::vmobject::VMobject;

/// World-space height of the frame, matching Manim's `frame_height = 8`.
/// Width follows the output aspect ratio.
pub const FRAME_HEIGHT: f64 = 8.0;

/// Output quality presets, matching Manim's `low_quality`, `medium_quality`
/// and `high_quality` configurations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Low,
    Medium,
    High,
}

impl Quality {
    pub fn dimensions(self) -> (u32, u32) {
        match self {
            Quality::Low => (854, 480),
            Quality::Medium => (1280, 720),
            Quality::High => (1920, 1080),
        }
    }

    pub fn fps(self) -> u32 {
        match self {
            Quality::Low => 15,
            Quality::Medium => 30,
            Quality::High => 60,
        }
    }
}

#[derive(Clone, Debug)]
pub struct RenderConfig {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub background: Rgba,
}

impl RenderConfig {
    pub fn new(width: u32, height: u32, fps: u32) -> Self {
        Self {
            width: width.max(1),
            height: height.max(1),
            fps: fps.max(1),
            background: BLACK,
        }
    }

    pub fn from_quality(quality: Quality) -> Self {
        let (width, height) = quality.dimensions();
        Self::new(width, height, quality.fps())
    }

    pub fn with_fps(mut self, fps: u32) -> Self {
        self.fps = fps.max(1);
        self
    }

    pub fn with_background(mut self, color: Rgba) -> Self {
        self.background = color;
        self
    }

    /// World-space frame width derived from the output aspect ratio.
    pub fn frame_width(&self) -> f64 {
        FRAME_HEIGHT * self.width as f64 / self.height as f64
    }
}

#[derive(Debug)]
pub enum RenderError {
    Io(io::Error),
    Encode(String),
    FfmpegMissing,
    Ffmpeg(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::Io(e) => write!(f, "io error: {e}"),
            RenderError::Encode(msg) => write!(f, "could not encode frame: {msg}"),
            RenderError::FfmpegMissing => write!(
                f,
                "ffmpeg was not found on PATH; install ffmpeg or use --frames <dir> to write PNG frames instead"
            ),
            RenderError::Ffmpeg(msg) => write!(f, "ffmpeg failed: {msg}"),
        }
    }
}

impl std::error::Error for RenderError {}

impl From<io::Error> for RenderError {
    fn from(e: io::Error) -> Self {
        RenderError::Io(e)
    }
}

#[derive(Clone, Debug)]
pub struct RenderSummary {
    pub frames: u64,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub seconds: f64,
}

/// Map an output frame index to a 60 Hz sample index.
pub(crate) fn source_index(out_index: usize, fps: u32, samples: usize) -> usize {
    let fps = fps.max(1) as f64;
    let idx = (out_index as f64 * SAMPLES_PER_SECOND / fps).round() as usize;
    idx.min(samples.saturating_sub(1))
}

/// How many output frames the scene's timeline produces at `fps`.
pub fn output_frame_count(scene: &Scene, fps: u32) -> usize {
    let samples = scene.frames().len();
    if samples == 0 {
        return 1;
    }
    let fps = fps.max(1) as f64;
    ((samples as f64 * fps / SAMPLES_PER_SECOND).round() as usize).max(1)
}

/// Rasterize one frame of `mobjects` (world coordinates) to a pixmap.
pub fn rasterize(mobjects: &[VMobject], config: &RenderConfig) -> Result<Pixmap, RenderError> {
    let (w, h) = (config.width, config.height);
    let Some(mut pixmap) = Pixmap::new(w, h) else {
        return Err(RenderError::Encode(format!("invalid frame size {w}x{h}")));
    };
    let bg = config.background.to_rgba8(1.0);
    pixmap.fill(Color::from_rgba8(bg[0], bg[1], bg[2], bg[3]));

    let fw = config.frame_width();
    let fh = FRAME_HEIGHT;
    let stroke_scale = h as f32 / 1080.0;

    for mob in mobjects {
        if mob.points.len() < 4 {
            continue;
        }
        let draws_fill = mob.fill_opacity > 0.0 && mob.fill_color.a > 0.0;
        let draws_stroke =
            mob.stroke_opacity > 0.0 && mob.stroke_color.a > 0.0 && mob.stroke_width > 0.0;
        if !draws_fill && !draws_stroke {
            continue;
        }

        // Build the skia path in pixel coordinates. World (0,0) is the center
        // of the frame, +y is up in Manim and down in image space.
        let to_px = |p: &Vec3| -> (f32, f32) {
            (
                ((p[0] / fw + 0.5) * w as f64) as f32,
                ((0.5 - p[1] / fh) * h as f64) as f32,
            )
        };
        let mut pb = PathBuilder::new();
        let mut prev_end: Option<Vec3> = None;
        for seg in mob.segments() {
            if let [p0, p1, p2, p3] = seg {
                let (x0, y0) = to_px(p0);
                let starts_new_subpath = match prev_end {
                    None => true,
                    Some(prev) => {
                        let d = [prev[0] - p0[0], prev[1] - p0[1], prev[2] - p0[2]];
                        d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > 1e-18
                    }
                };
                if starts_new_subpath {
                    pb.move_to(x0, y0);
                }
                let (x1, y1) = to_px(p1);
                let (x2, y2) = to_px(p2);
                let (x3, y3) = to_px(p3);
                pb.cubic_to(x1, y1, x2, y2, x3, y3);
                prev_end = Some(*p3);
            }
        }
        if mob.closed {
            pb.close();
        }
        let Some(path) = pb.finish() else {
            continue;
        };

        if draws_fill {
            let [r, g, b, a] = mob.fill_color.to_rgba8(mob.fill_opacity);
            let mut paint = Paint::default();
            paint.set_color(Color::from_rgba8(r, g, b, a));
            paint.anti_alias = true;
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }

        if draws_stroke {
            let [r, g, b, a] = mob.stroke_color.to_rgba8(mob.stroke_opacity);
            let mut paint = Paint::default();
            paint.set_color(Color::from_rgba8(r, g, b, a));
            paint.anti_alias = true;
            let stroke = Stroke {
                width: mob.stroke_width * stroke_scale,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    Ok(pixmap)
}

/// Rasterize output frame `frame_index` of a scene.
pub fn render_scene_frame(
    scene: &Scene,
    config: &RenderConfig,
    frame_index: usize,
) -> Result<Pixmap, RenderError> {
    let mobjects = scene.frame_mobjects(config, frame_index);
    rasterize(&mobjects, config)
}

/// Encode a pixmap as PNG bytes.
pub fn encode_png(pixmap: &Pixmap) -> Result<Vec<u8>, RenderError> {
    pixmap
        .encode_png()
        .map_err(|e| RenderError::Encode(e.to_string()))
}

fn ensure_parent(path: &Path) -> Result<(), RenderError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    Ok(())
}

/// Write the last frame of the timeline as a PNG file.
pub fn save_last_frame(
    scene: &Scene,
    config: &RenderConfig,
    out: &Path,
) -> Result<(), RenderError> {
    let last = output_frame_count(scene, config.fps).saturating_sub(1);
    let pixmap = render_scene_frame(scene, config, last)?;
    ensure_parent(out)?;
    fs::write(out, encode_png(&pixmap)?)?;
    Ok(())
}

/// Write every output frame as `frame_00000.png`, ... into `dir`.
pub fn save_frames(
    scene: &Scene,
    config: &RenderConfig,
    dir: &Path,
) -> Result<RenderSummary, RenderError> {
    fs::create_dir_all(dir)?;
    let total = output_frame_count(scene, config.fps);
    for i in 0..total {
        let pixmap = render_scene_frame(scene, config, i)?;
        fs::write(dir.join(format!("frame_{i:05}.png")), encode_png(&pixmap)?)?;
    }
    Ok(RenderSummary {
        frames: total as u64,
        width: config.width,
        height: config.height,
        fps: config.fps,
        seconds: total as f64 / config.fps as f64,
    })
}

/// Render the timeline to an MP4 file by piping raw RGBA frames to `ffmpeg`.
pub fn render_video(
    scene: &Scene,
    config: &RenderConfig,
    out: &Path,
) -> Result<RenderSummary, RenderError> {
    let total = output_frame_count(scene, config.fps);
    ensure_parent(out)?;

    let args = vec![
        "-y".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
        "-f".to_string(),
        "rawvideo".to_string(),
        "-pix_fmt".to_string(),
        "rgba".to_string(),
        "-s".to_string(),
        format!("{}x{}", config.width, config.height),
        "-framerate".to_string(),
        config.fps.to_string(),
        "-i".to_string(),
        "-".to_string(),
        "-c:v".to_string(),
        "libx264".to_string(),
        "-preset".to_string(),
        "medium".to_string(),
        "-crf".to_string(),
        "18".to_string(),
        "-pix_fmt".to_string(),
        "yuv420p".to_string(),
        "-movflags".to_string(),
        "+faststart".to_string(),
        out.to_string_lossy().into_owned(),
    ];

    let mut child = Command::new("ffmpeg")
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => RenderError::FfmpegMissing,
            _ => RenderError::Io(e),
        })?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| RenderError::Encode("ffmpeg stdin was not piped".to_string()))?;
    let mut write_result: Result<(), io::Error> = Ok(());
    for i in 0..total {
        let pixmap = render_scene_frame(scene, config, i)?;
        if let Err(e) = stdin.write_all(pixmap.data()) {
            write_result = Err(e);
            break;
        }
    }
    drop(stdin);

    let output = child.wait_with_output()?;
    if !output.status.success() {
        let msg = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(RenderError::Ffmpeg(if msg.is_empty() {
            format!("ffmpeg exited with {}", output.status)
        } else {
            msg
        }));
    }
    write_result?;

    Ok(RenderSummary {
        frames: total as u64,
        width: config.width,
        height: config.height,
        fps: config.fps,
        seconds: total as f64 / config.fps as f64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_index_maps_60hz_samples_to_fps() {
        assert_eq!(source_index(0, 30, 60), 0);
        assert_eq!(source_index(1, 30, 60), 2);
        assert_eq!(source_index(29, 30, 60), 58);
        assert_eq!(source_index(59, 60, 60), 59);
        assert_eq!(source_index(999, 15, 60), 59);
    }

    #[test]
    fn output_frame_count_matches_samples() {
        let mut scene = Scene::new();
        let c = scene.add(crate::geometry::Circle::new(1.0));
        scene.play(crate::animation::Create::new(c), 1.0);
        assert_eq!(output_frame_count(&scene, 60), 60);
        assert_eq!(output_frame_count(&scene, 30), 30);
        assert_eq!(output_frame_count(&scene, 15), 15);
    }
}
