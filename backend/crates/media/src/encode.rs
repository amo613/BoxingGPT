//! Encoding the control video through an `ffmpeg` pipe.

use std::io::Write;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};

use image::RgbImage;

use crate::{MediaError, Window};

/// Writes `rgb24` frames to an H.264 MP4, optionally with the source audio.
pub struct VideoEncoder {
    child: Child,
    stdin: Option<ChildStdin>,
}

impl VideoEncoder {
    /// Start an encoder for frames of `size` at `fps_num / fps_den`.
    pub fn spawn(
        out: &Path,
        size: (u32, u32),
        fps: (u32, u32),
        audio_from: Option<(&Path, Window)>,
    ) -> Result<Self, MediaError> {
        let mut cmd = Command::new("ffmpeg");
        cmd.args([
            "-nostdin", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24",
        ]);
        cmd.args([
            "-s",
            &format!("{}x{}", size.0, size.1),
            "-r",
            &format!("{}/{}", fps.0, fps.1),
            "-i",
            "-",
        ]);
        if let Some((src, w)) = audio_from {
            cmd.args(w.seek_args());
            cmd.arg("-i").arg(src);
            cmd.args(w.duration_args());
            cmd.args([
                "-map", "0:v", "-map", "1:a:0?", "-c:a", "aac", "-b:a", "128k",
            ]);
        }
        cmd.args([
            "-c:v",
            "h264_videotoolbox",
            "-b:v",
            "10M",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ]);
        cmd.args(["-shortest"]).arg(out);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit());
        let mut child = cmd.spawn().map_err(|source| MediaError::Spawn {
            tool: "ffmpeg",
            source,
        })?;
        let stdin = child.stdin.take();
        Ok(Self { child, stdin })
    }

    /// Append one frame.
    pub fn write(&mut self, frame: &RgbImage) -> Result<(), MediaError> {
        match self.stdin.as_mut() {
            Some(s) => Ok(s.write_all(frame.as_raw())?),
            None => Err(MediaError::Tool {
                tool: "ffmpeg",
                message: "encoder closed".into(),
            }),
        }
    }

    /// Close the pipe and wait for the file to be complete.
    pub fn finish(mut self) -> Result<(), MediaError> {
        drop(self.stdin.take());
        let status = self.child.wait()?;
        if status.success() {
            Ok(())
        } else {
            Err(MediaError::Tool {
                tool: "ffmpeg",
                message: format!("encoder exited with {status}"),
            })
        }
    }
}
