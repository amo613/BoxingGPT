//! Media information through `ffprobe`.

use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use crate::MediaError;

/// Facts about a video file.
#[derive(Clone, Debug, PartialEq)]
pub struct MediaInfo {
    pub width: u32,
    pub height: u32,
    pub fps_num: u32,
    pub fps_den: u32,
    /// Average frame rate as reported by the container.
    pub avg_fps: f64,
    pub duration_s: f64,
    pub has_audio: bool,
}

impl MediaInfo {
    /// Frames per second.
    pub fn fps(&self) -> f64 {
        self.fps_num as f64 / self.fps_den.max(1) as f64
    }

    /// Whether the frame rate is constant (nominal and average agree within 1 %).
    pub fn constant_frame_rate(&self) -> bool {
        (self.fps() - self.avg_fps).abs() <= 0.01 * self.fps()
    }

    /// Analysis step: every frame up to 30 fps, above that every second frame.
    pub fn analysis_step(&self) -> u32 {
        if self.fps() > 30.5 { 2 } else { 1 }
    }

    /// `t_video_s` of an original frame index.
    pub fn time_of(&self, frame_index: i64) -> f64 {
        frame_index as f64 * self.fps_den as f64 / self.fps_num as f64
    }
}

#[derive(Deserialize)]
struct ProbeOut {
    streams: Vec<Stream>,
    format: Format,
}

#[derive(Deserialize)]
struct Stream {
    codec_type: String,
    width: Option<u32>,
    height: Option<u32>,
    r_frame_rate: Option<String>,
    avg_frame_rate: Option<String>,
}

#[derive(Deserialize)]
struct Format {
    duration: Option<String>,
}

fn ratio(s: &str) -> Option<(u32, u32)> {
    let (n, d) = s.split_once('/')?;
    let (n, d) = (n.parse().ok()?, d.parse().ok()?);
    (d > 0 && n > 0).then_some((n, d))
}

/// Read width, height, frame rate, duration and audio presence of `path`.
pub fn probe(path: &Path) -> Result<MediaInfo, MediaError> {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_streams",
            "-show_format",
        ])
        .arg(path)
        .output()
        .map_err(|source| MediaError::Spawn {
            tool: "ffprobe",
            source,
        })?;
    if !out.status.success() {
        return Err(MediaError::Tool {
            tool: "ffprobe",
            message: String::from_utf8_lossy(&out.stderr).into(),
        });
    }
    let p: ProbeOut =
        serde_json::from_slice(&out.stdout).map_err(|e| MediaError::Probe(e.to_string()))?;
    let v = p
        .streams
        .iter()
        .find(|s| s.codec_type == "video")
        .ok_or_else(|| MediaError::NoVideo(path.to_path_buf()))?;
    let (fps_num, fps_den) = v
        .r_frame_rate
        .as_deref()
        .and_then(ratio)
        .ok_or_else(|| MediaError::Probe("missing frame rate".into()))?;
    let avg_fps = v
        .avg_frame_rate
        .as_deref()
        .and_then(ratio)
        .map_or(fps_num as f64 / fps_den as f64, |(n, d)| {
            n as f64 / d as f64
        });
    Ok(MediaInfo {
        width: v
            .width
            .ok_or_else(|| MediaError::Probe("missing width".into()))?,
        height: v
            .height
            .ok_or_else(|| MediaError::Probe("missing height".into()))?,
        fps_num,
        fps_den,
        avg_fps,
        duration_s: p
            .format
            .duration
            .and_then(|d| d.parse().ok())
            .unwrap_or(0.0),
        has_audio: p.streams.iter().any(|s| s.codec_type == "audio"),
    })
}
