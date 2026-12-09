//! Environment of the worker, checked once at start.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};

/// Settings from environment variables.
#[derive(Clone, Debug)]
pub struct Env {
    /// Published models (`MODEL_DIR/<name>/<version>`).
    pub model_dir: PathBuf,
    /// Media storage; the stage cache lives in `MEDIA_ROOT/analysis`.
    pub media_root: PathBuf,
    /// Decode height of analysis frames.
    pub decode_height: Option<u32>,
    /// Compiled CoreML models.
    pub coreml_cache_dir: PathBuf,
    /// Font of the control video.
    pub overlay_font: PathBuf,
    /// Folder with `models.toml` and `analysis.toml`.
    pub config_dir: PathBuf,
    /// ONNX Runtime library (official release 1.31).
    pub ort_dylib: PathBuf,
}

fn path_var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

impl Env {
    /// Read and check all variables; fails with a clear message.
    pub fn load() -> Result<Self> {
        let mut missing = Vec::new();
        let model_dir = path_var("MODEL_DIR");
        let media_root = path_var("MEDIA_ROOT");
        if model_dir.is_none() {
            missing.push("MODEL_DIR");
        }
        let ort_dylib = path_var("ORT_DYLIB_PATH");
        if ort_dylib.is_none() {
            missing.push("ORT_DYLIB_PATH");
        }
        if media_root.is_none() {
            missing.push("MEDIA_ROOT");
        }
        let (Some(model_dir), Some(media_root), Some(ort_dylib)) =
            (model_dir, media_root, ort_dylib)
        else {
            bail!("missing environment variables: {}", missing.join(", "));
        };
        let decode_height = match std::env::var("ANALYSIS_DECODE_HEIGHT") {
            Ok(v) if !v.is_empty() => Some(
                v.parse()
                    .context("ANALYSIS_DECODE_HEIGHT must be a whole number")?,
            ),
            _ => None,
        };
        let env = Self {
            coreml_cache_dir: path_var("COREML_CACHE_DIR")
                .unwrap_or_else(|| media_root.join("coreml-cache")),
            overlay_font: path_var("OVERLAY_FONT").unwrap_or_else(|| {
                PathBuf::from("/System/Library/Fonts/Supplemental/Arial Bold.ttf")
            }),
            config_dir: path_var("BACKEND_CONFIG_DIR").unwrap_or_else(|| PathBuf::from("config")),
            model_dir,
            media_root,
            decode_height,
            ort_dylib,
        };
        for (name, p) in [
            ("MODEL_DIR", &env.model_dir),
            ("MEDIA_ROOT", &env.media_root),
            ("BACKEND_CONFIG_DIR", &env.config_dir),
        ] {
            if !p.is_dir() {
                bail!("{name} points to {} which is not a folder", p.display());
            }
        }
        if !env.ort_dylib.is_file() {
            bail!("ORT_DYLIB_PATH {} not found", env.ort_dylib.display());
        }
        if !env.overlay_font.is_file() {
            bail!("OVERLAY_FONT {} not found", env.overlay_font.display());
        }
        Ok(env)
    }
}
