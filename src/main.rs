//! `rsmanim` command line: render a built-in scene to MP4 or PNG frames.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use rsmanim::{scenes, Quality, RenderConfig};

const HELP: &str = "\
rsmanim - Manim, rebuilt in Rust

USAGE:
    rsmanim list
    rsmanim render <scene> [OPTIONS]
    rsmanim --help | --version

OPTIONS (render):
    -q, --quality <low|medium|high>   Resolution and frame rate preset [default: medium]
        --fps <N>                     Override the preset frame rate
    -o, --out <FILE>                  Output video path [default: out/<scene>.mp4]
        --frames <DIR>                Write PNG frames into DIR instead of a video
        --last-frame <FILE>           Also save the last frame as a PNG
    -h, --help                        Show this help

QUALITY PRESETS:
    low     854x480   @ 15 fps
    medium  1280x720  @ 30 fps
    high    1920x1080 @ 60 fps

EXAMPLES:
    rsmanim render hello
    rsmanim render graph -q high
    rsmanim render orbit --frames out/orbit-frames --last-frame out/orbit.png
    cargo run --example square_to_circle
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let Some(first) = args.first() else {
        print!("{HELP}");
        return Ok(());
    };
    match first.as_str() {
        "-h" | "--help" | "help" => {
            print!("{HELP}");
            Ok(())
        }
        "-V" | "--version" => {
            println!("rsmanim {}", rsmanim::VERSION);
            Ok(())
        }
        "list" => {
            for name in scenes::NAMES {
                println!("{name}");
            }
            Ok(())
        }
        "render" => render_command(&args[1..]),
        other => Err(format!("unknown command `{other}`\n\n{HELP}")),
    }
}

struct RenderArgs {
    scene: String,
    quality: Quality,
    fps: Option<u32>,
    out: Option<PathBuf>,
    frames: Option<PathBuf>,
    last_frame: Option<PathBuf>,
}

fn parse_quality(value: &str) -> Result<Quality, String> {
    match value.to_ascii_lowercase().as_str() {
        "low" | "l" => Ok(Quality::Low),
        "medium" | "m" => Ok(Quality::Medium),
        "high" | "h" => Ok(Quality::High),
        other => Err(format!(
            "unknown quality `{other}` (expected low, medium or high)"
        )),
    }
}

fn parse_render_args(args: &[String]) -> Result<Option<RenderArgs>, String> {
    let mut scene: Option<String> = None;
    let mut quality = Quality::Medium;
    let mut fps = None;
    let mut out = None;
    let mut frames = None;
    let mut last_frame = None;

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        let mut next_value = |flag: &str| -> Result<String, String> {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("`{flag}` needs a value"))
        };
        match arg {
            "-h" | "--help" => return Ok(None),
            "-q" | "--quality" => quality = parse_quality(&next_value(arg)?)?,
            "--fps" => {
                let raw = next_value(arg)?;
                let value: u32 = raw
                    .parse()
                    .map_err(|_| format!("`--fps` expects a positive integer, got `{raw}`"))?;
                if value == 0 {
                    return Err("`--fps` must be greater than 0".to_string());
                }
                fps = Some(value);
            }
            "-o" | "--out" => out = Some(PathBuf::from(next_value(arg)?)),
            "--frames" => frames = Some(PathBuf::from(next_value(arg)?)),
            "--last-frame" => last_frame = Some(PathBuf::from(next_value(arg)?)),
            flag if flag.starts_with('-') => return Err(format!("unknown option `{flag}`")),
            positional => {
                if scene.is_some() {
                    return Err(format!("unexpected extra argument `{positional}`"));
                }
                scene = Some(positional.to_string());
            }
        }
        i += 1;
    }

    let Some(scene) = scene else {
        return Err("`render` needs a scene name; run `rsmanim list` to see them".to_string());
    };
    Ok(Some(RenderArgs {
        scene,
        quality,
        fps,
        out,
        frames,
        last_frame,
    }))
}

fn render_command(args: &[String]) -> Result<(), String> {
    let Some(parsed) = parse_render_args(args)? else {
        print!("{HELP}");
        return Ok(());
    };
    let Some(scene) = scenes::build(&parsed.scene) else {
        return Err(format!(
            "unknown scene `{}`\nbuilt-in scenes: {}",
            parsed.scene,
            scenes::NAMES.join(", ")
        ));
    };
    let mut config = RenderConfig::from_quality(parsed.quality);
    if let Some(fps) = parsed.fps {
        config = config.with_fps(fps);
    }

    let started = Instant::now();

    if let Some(dir) = &parsed.frames {
        let summary = scene
            .save_frames(&config, dir)
            .map_err(|e| format!("could not write PNG frames to {}: {e}", dir.display()))?;
        report(
            &parsed.scene,
            &summary,
            &dir.display().to_string(),
            started.elapsed().as_secs_f64(),
        );
    }

    if parsed.out.is_some() || parsed.frames.is_none() {
        let out = parsed
            .out
            .clone()
            .unwrap_or_else(|| PathBuf::from("out").join(format!("{}.mp4", parsed.scene)));
        let summary = scene
            .render_video(&config, &out)
            .map_err(|e| format!("could not render video to {}: {e}", out.display()))?;
        report(
            &parsed.scene,
            &summary,
            &out.display().to_string(),
            started.elapsed().as_secs_f64(),
        );
    }

    if let Some(png) = &parsed.last_frame {
        scene
            .save_last_frame(&config, png)
            .map_err(|e| format!("could not save last frame to {}: {e}", png.display()))?;
        println!("last frame: {}", png.display());
    }
    Ok(())
}

fn report(scene: &str, summary: &rsmanim::RenderSummary, target: &str, elapsed_secs: f64) {
    println!(
        "{scene}: {}x{} @ {} fps, {} frames, {:.2}s -> {target} ({elapsed_secs:.2}s)",
        summary.width, summary.height, summary.fps, summary.frames, summary.seconds
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_aliases_parse() {
        assert_eq!(parse_quality("l").unwrap(), Quality::Low);
        assert_eq!(parse_quality("Medium").unwrap(), Quality::Medium);
        assert_eq!(parse_quality("high").unwrap(), Quality::High);
        assert!(parse_quality("ultra").is_err());
    }

    #[test]
    fn render_args_parse_scene_and_flags() {
        let args: Vec<String> = [
            "hello",
            "-q",
            "high",
            "--fps",
            "24",
            "-o",
            "a.mp4",
            "--frames",
            "f",
            "--last-frame",
            "l.png",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let parsed = parse_render_args(&args).unwrap().unwrap();
        assert_eq!(parsed.scene, "hello");
        assert_eq!(parsed.quality, Quality::High);
        assert_eq!(parsed.fps, Some(24));
        assert_eq!(parsed.out.unwrap(), PathBuf::from("a.mp4"));
        assert_eq!(parsed.frames.unwrap(), PathBuf::from("f"));
        assert_eq!(parsed.last_frame.unwrap(), PathBuf::from("l.png"));
    }

    #[test]
    fn render_args_reject_bad_input() {
        let empty: Vec<String> = vec![];
        assert!(parse_render_args(&empty).is_err());
        let bad_fps: Vec<String> = ["hello", "--fps", "0"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(parse_render_args(&bad_fps).is_err());
        let unknown: Vec<String> = ["hello", "--nope"].iter().map(|s| s.to_string()).collect();
        assert!(parse_render_args(&unknown).is_err());
    }
}
