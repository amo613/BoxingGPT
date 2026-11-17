//! Vision adapter: model loading and the image stages of the analysis chain
//! (person detection, pose, tracking, camera motion, shot boundaries, colour
//! appearance).

pub mod appearance;
pub mod attributes;
pub mod audio;
pub mod camera;
pub mod detect;
pub mod gong;
pub mod image_ops;
pub mod models;
pub mod pose;
pub mod reid;
pub mod round_events;
pub mod shots;
pub mod strikes;
pub mod track;

use std::path::PathBuf;

/// Errors of the vision adapter.
#[derive(Debug, thiserror::Error)]
pub enum VisionError {
    #[error("model_missing: {0}")]
    ModelMissing(PathBuf),
    #[error("model_load_failed: {name} version {version}: {message}")]
    ModelLoad {
        name: String,
        version: u32,
        message: String,
    },
    #[error("checksum mismatch for {0}")]
    Checksum(PathBuf),
    #[error("onnx runtime: {0}")]
    Ort(String),
    #[error("bad model output: {0}")]
    Output(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("config error: {0}")]
    Config(String),
}

/// Map any ONNX Runtime error into [`VisionError::Ort`].
pub(crate) fn ort_err(e: impl std::fmt::Display) -> VisionError {
    VisionError::Ort(e.to_string())
}
