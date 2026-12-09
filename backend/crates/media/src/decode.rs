//! Decoding through an `ffmpeg` pipe.

use std::io::Read;
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};

use image::RgbImage;

use crate::probe::MediaInfo;
use crate::{MediaError, Window};

/// One decoded analysis frame.
pub struct Frame {
    /// Index of the frame in the original video.
    pub index: i64,
    pub image: RgbImage,
}

/// Size of decoded frames for an analysis height (never above the original height).
pub fn decode_size(info: &MediaInfo, max_height: u32) -> (u32, u32) {
    let h = max_height.min(info.height).max(2) & !1;
    let w = ((info.width as f64 * h as f64 / info.height as f64 / 2.0).round() as u32 * 2).max(2);
    (w, h)
}

/// Streams the frames of a window at analysis rate as `rgb24`.
pub struct VideoDecoder {
    child: Child,
    stdout: ChildStdout,
    width: u32,
    height: u32,
    next_index: i64,
    step: i64,
}

impl VideoDecoder {
    /// Start decoding `path` in `window`, keeping every `step`th frame, scaled to `size`.
    pub fn spawn(
        path: &Path,
        info: &MediaInfo,
        window: Window,
        step: u32,
        size: (u32, u32),
    ) -> Result<Self, MediaError> {
        let mut filters = Vec::new();
        if step > 1 {
            filters.push(format!("select=not(mod(n\\,{step}))"));
        }
        if size != (info.width, info.height) {
            filters.push(format!("scale={}:{}:flags=area", size.0, size.1));
        }
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-nostdin", "-v", "error", "-hwaccel", "videotoolbox"]);
        cmd.args(window.seek_args());
        cmd.arg("-i").arg(path);
        cmd.args(window.duration_args());
        cmd.args(["-map", "0:v:0", "-an", "-sn"]);
        if !filters.is_empty() {
            cmd.arg("-vf").arg(filters.join(","));
        }
        cmd.args([
            "-fps_mode",
            "passthrough",
            "-pix_fmt",
            "rgb24",
            "-f",
            "rawvideo",
            "-",
        ]);
        cmd.stdout(Stdio::piped()).stderr(Stdio::inherit());
        let mut child = cmd.spawn().map_err(|source| MediaError::Spawn {
            tool: "ffmpeg",
            source,
        })?;
        let stdout = child.stdout.take().ok_or(MediaError::Tool {
            tool: "ffmpeg",
            message: "no stdout".into(),
        })?;
        let first = (window.start_s * info.fps()).round() as i64;
        Ok(Self {
            child,
            stdout,
            width: size.0,
            height: size.1,
            next_index: first,
            step: step as i64,
        })
    }

    /// Next frame, `None` at the end of the window.
    pub fn next_frame(&mut self) -> Result<Option<Frame>, MediaError> {
        let mut buf = vec![0u8; self.width as usize * self.height as usize * 3];
        let mut filled = 0;
        while filled < buf.len() {
            let n = self.stdout.read(&mut buf[filled..])?;
            if n == 0 {
                break;
            }
            filled += n;
        }
        if filled < buf.len() {
            let status = self.child.wait()?;
            if !status.success() {
                return Err(MediaError::Tool {
                    tool: "ffmpeg",
                    message: format!("decoder exited with {status}"),
                });
            }
            return Ok(None);
        }
        let image = RgbImage::from_raw(self.width, self.height, buf).ok_or(MediaError::Tool {
            tool: "ffmpeg",
            message: "bad frame size".into(),
        })?;
        let index = self.next_index;
        self.next_index += self.step;
        Ok(Some(Frame { index, image }))
    }
}

impl Drop for VideoDecoder {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Mono 16 kHz audio of a window as `i16` samples; `None` without an audio track.
pub fn decode_audio(
    path: &Path,
    info: &MediaInfo,
    window: Window,
) -> Result<Option<Vec<i16>>, MediaError> {
    if !info.has_audio {
        return Ok(None);
    }
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-nostdin", "-v", "error"]);
    cmd.args(window.seek_args());
    cmd.arg("-i").arg(path);
    cmd.args(window.duration_args());
    cmd.args([
        "-map", "0:a:0", "-vn", "-ac", "1", "-ar", "16000", "-f", "s16le", "-",
    ]);
    let out = cmd.output().map_err(|source| MediaError::Spawn {
        tool: "ffmpeg",
        source,
    })?;
    if !out.status.success() {
        return Err(MediaError::Tool {
            tool: "ffmpeg",
            message: String::from_utf8_lossy(&out.stderr).into(),
        });
    }
    Ok(Some(
        out.stdout
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]))
            .collect(),
    ))
}

/// Grab single frames at the given times (seconds), scaled to `size`.
pub fn grab_frames(
    path: &Path,
    times: &[f64],
    size: (u32, u32),
) -> Result<Vec<RgbImage>, MediaError> {
    let mut out = Vec::with_capacity(times.len());
    for &t in times {
        let o = Command::new("ffmpeg")
            .args(["-nostdin", "-v", "error", "-ss", &format!("{t:.6}")])
            .arg("-i")
            .arg(path)
            .args([
                "-frames:v",
                "1",
                "-vf",
                &format!("scale={}:{}", size.0, size.1),
            ])
            .args(["-pix_fmt", "rgb24", "-f", "rawvideo", "-"])
            .output()
            .map_err(|source| MediaError::Spawn {
                tool: "ffmpeg",
                source,
            })?;
        let img = RgbImage::from_raw(size.0, size.1, o.stdout).ok_or(MediaError::Tool {
            tool: "ffmpeg",
            message: format!("no frame at {t:.2}s"),
        })?;
        out.push(img);
    }
    Ok(out)
}
