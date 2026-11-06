//! Media adapter: reads and writes video and audio through `ffmpeg` pipes and
//! draws the control video overlay.

pub mod decode;
pub mod encode;
pub mod overlay;
pub mod probe;

use std::path::PathBuf;

/// Errors of the media adapter.
#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("could not start {tool}: {source}")]
    Spawn {
        tool: &'static str,
        source: std::io::Error,
    },
    #[error("{tool} failed: {message}")]
    Tool { tool: &'static str, message: String },
    #[error("unreadable media info: {0}")]
    Probe(String),
    #[error("no video stream in {0}")]
    NoVideo(PathBuf),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("font error: {0}")]
    Font(String),
}

/// Time window of a video in seconds (`end_s` exclusive, `None` until the end).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Window {
    pub start_s: f64,
    pub end_s: Option<f64>,
}

impl Window {
    /// ffmpeg arguments that select the window (put before `-i`, plus `-t` after).
    pub(crate) fn seek_args(&self) -> Vec<String> {
        if self.start_s > 0.0 {
            vec!["-ss".into(), format!("{:.6}", self.start_s)]
        } else {
            vec![]
        }
    }

    pub(crate) fn duration_args(&self) -> Vec<String> {
        match self.end_s {
            Some(e) => vec!["-t".into(), format!("{:.6}", (e - self.start_s).max(0.0))],
            None => vec![],
        }
    }
}
