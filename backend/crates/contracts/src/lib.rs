//! Contracts shared with the ML workbench and later the web client.
//!
//! The JSON schemas under `backend/contracts/schemas/` are generated from
//! these types (`UPDATE_SCHEMAS=1 cargo test -p contracts`) and never edited by hand.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One axis of a tensor shape: a fixed size or a named dynamic axis.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Dim {
    Fixed(i64),
    Named(String),
}

/// Name, shape and element type of a model input or output.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TensorSpec {
    pub name: String,
    pub shape: Vec<Dim>,
    /// Element type, for example `float32`.
    pub dtype: String,
}

/// Channel order the model expects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ColorOrder {
    Rgb,
    Bgr,
}

/// How an image is brought to `image_size`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Resize {
    /// Keep the aspect ratio and pad (grey 114).
    Letterbox,
    /// Stretch to the size.
    Stretch,
    /// Crop a padded box around a person (top down pose models).
    AffineCrop,
}

/// Preprocessing of the model input; backend and training read it only from here.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Preprocessing {
    /// Input size `[h, w]` for image models.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_size: Option<[u32; 2]>,
    /// Per channel mean, applied to pixel values in 0..255: `(p - mean) / std`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mean: Option<Vec<f32>>,
    /// Per channel standard deviation in 0..255 units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub std: Option<Vec<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_order: Option<ColorOrder>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resize: Option<Resize>,
    /// Time window in seconds of temporal models.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_s: Option<f64>,
    /// Model specific numbers (crop padding, SimCC split ratio, thresholds such as `tau_left`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, f64>,
}

/// Calibration applied after the model (`kind` is `platt`, `temperature` or `isotonic`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Calibration {
    pub kind: String,
    pub values: serde_json::Value,
}

/// File format of a model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ModelFormat {
    Onnx,
    LogisticJson,
}

/// Description file `model.json` that every model ships with (Spec 0001b).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ModelManifest {
    /// Version of this format, now 1.
    pub schema_version: u32,
    pub name: String,
    pub version: u32,
    pub mlflow_run_id: String,
    pub git_commit: String,
    pub git_dirty: bool,
    pub data_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opset: Option<u32>,
    pub onnxruntime_version: String,
    pub inputs: Vec<TensorSpec>,
    pub outputs: Vec<TensorSpec>,
    pub preprocessing: Preprocessing,
    /// sha256 of the model file.
    pub sha256: String,
    pub tolerance: f64,
    pub tolerance_coreml: f64,
    /// Export time (ISO 8601).
    pub created_at: String,
    #[serde(default = "default_format")]
    pub format: ModelFormat,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub train_until: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calibrated_until: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calibration: Option<Calibration>,
}

fn default_format() -> ModelFormat {
    ModelFormat::Onnx
}

/// Generated JSON schemas by file name.
pub fn schemas() -> Vec<(&'static str, serde_json::Value)> {
    vec![(
        "model-manifest.json",
        serde_json::to_value(schemars::schema_for!(ModelManifest)).unwrap_or_default(),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn schemas_are_current() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/schemas");
        for (name, schema) in schemas() {
            let text = serde_json::to_string_pretty(&schema).unwrap() + "\n";
            let path = dir.join(name);
            if std::env::var("UPDATE_SCHEMAS").is_ok() {
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(&path, &text).unwrap();
            }
            let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
            assert_eq!(
                on_disk, text,
                "{name} is stale, run UPDATE_SCHEMAS=1 cargo test -p contracts"
            );
        }
    }

    #[test]
    fn manifest_roundtrip() {
        let json = r#"{"schema_version":1,"name":"pose","version":1,"mlflow_run_id":"x","git_commit":"y","git_dirty":false,
            "data_version":"z","opset":17,"onnxruntime_version":"1.31.1","inputs":[{"name":"input","shape":[4,3,256,192],"dtype":"float32"}],
            "outputs":[{"name":"simcc_x","shape":["batch",26,384],"dtype":"float32"}],"preprocessing":{"image_size":[256,192]},
            "sha256":"ab","tolerance":0.001,"tolerance_coreml":0.01,"created_at":"2026-11-06T00:00:00Z"}"#;
        let m: ModelManifest = serde_json::from_str(json).unwrap();
        assert_eq!(m.format, ModelFormat::Onnx);
        assert_eq!(m.outputs[0].shape[0], Dim::Named("batch".into()));
    }
}
