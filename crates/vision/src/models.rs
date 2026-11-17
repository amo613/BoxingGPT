//! Model loading: `models.toml` names the versions, every model directory
//! holds `model.onnx`, `model.json` and `golden.npz`; the checksum must match.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use contracts::ModelManifest;
use ort::ep::coreml::{ComputeUnits, ModelFormat};
use ort::session::Session;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{VisionError, ort_err};

/// Content of `backend/config/models.toml`.
#[derive(Clone, Debug, Deserialize)]
pub struct ModelsToml {
    pub models: BTreeMap<String, u32>,
}

impl ModelsToml {
    /// Read and parse the file.
    pub fn read(path: &Path) -> Result<Self, VisionError> {
        let text = std::fs::read_to_string(path)?;
        toml::from_str(&text).map_err(|e| VisionError::Config(e.to_string()))
    }

    /// Version configured for `name`.
    pub fn version(&self, name: &str) -> Result<u32, VisionError> {
        self.models
            .get(name)
            .copied()
            .ok_or_else(|| VisionError::Config(format!("{name} missing in models.toml")))
    }
}

/// A verified model on disk.
#[derive(Clone, Debug)]
pub struct LoadedModel {
    pub dir: PathBuf,
    pub manifest: ModelManifest,
}

impl LoadedModel {
    /// Path of `model.onnx`.
    pub fn onnx(&self) -> PathBuf {
        self.dir.join("model.onnx")
    }

    /// `name@version` for cache keys and logs.
    pub fn id(&self) -> String {
        format!("{}@{}", self.manifest.name, self.manifest.version)
    }
}

/// sha256 of a file as lowercase hex.
pub fn sha256_file(path: &Path) -> Result<String, VisionError> {
    use std::io::Read;
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Load and verify `MODEL_DIR/<name>/<version>`.
pub fn load(model_dir: &Path, name: &str, version: u32) -> Result<LoadedModel, VisionError> {
    let dir = model_dir.join(name).join(version.to_string());
    let json = dir.join("model.json");
    if !json.exists() || !dir.join("model.onnx").exists() {
        return Err(VisionError::ModelMissing(dir));
    }
    let manifest: ModelManifest =
        serde_json::from_slice(&std::fs::read(&json)?).map_err(|e| VisionError::ModelLoad {
            name: name.into(),
            version,
            message: e.to_string(),
        })?;
    if manifest.name != name || manifest.version != version {
        return Err(VisionError::ModelLoad {
            name: name.into(),
            version,
            message: "model.json names another model".into(),
        });
    }
    let onnx = dir.join("model.onnx");
    if sha256_file(&onnx)? != manifest.sha256 {
        return Err(VisionError::Checksum(onnx));
    }
    Ok(LoadedModel { dir, manifest })
}

/// Models that always run on the CPU: the shot model fails on CoreML and the
/// strike and round event models are tiny and differ on CoreML beyond their tolerance.
pub const CPU_ONLY: [&str; 5] = [
    "shot-boundary",
    "strike-spotter",
    "strike-attributes",
    "round-events",
    "gong-detector",
];

/// Execution kind of the ONNX Runtime sessions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ep {
    CoreMl,
    Cpu,
}

impl Ep {
    /// Name used in cache keys.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CoreMl => "coreml",
            Self::Cpu => "cpu",
        }
    }
}

/// ONNX Runtime environment plus the execution kind.
pub struct Runtime {
    env: ort::environment::Environment,
    pub ep: Ep,
    cache_dir: PathBuf,
}

impl Runtime {
    /// Create the environment from the ONNX Runtime library at `dylib`; CoreML on macOS unless `cpu_only`.
    pub fn new(dylib: &Path, cpu_only: bool, cache_dir: PathBuf) -> Result<Self, VisionError> {
        let env = ort::init_from(dylib)
            .map_err(ort_err)?
            .with_name("boxinggpt")
            .build()
            .map_err(ort_err)?;
        let ep = if cfg!(target_os = "macos") && !cpu_only {
            Ep::CoreMl
        } else {
            Ep::Cpu
        };
        Ok(Self { env, ep, cache_dir })
    }

    /// ONNX Runtime version string for manifests and cache keys.
    pub fn version() -> String {
        format!("1.{}", ort::MINOR_VERSION)
    }

    /// New session for `model` (CoreML when available, CPU otherwise).
    pub fn session(
        &self,
        model: &LoadedModel,
        ep: Ep,
        intra_threads: usize,
    ) -> Result<Session, VisionError> {
        let mut b = Session::builder(&self.env).map_err(ort_err)?;
        b = b.with_intra_threads(intra_threads).map_err(ort_err)?;
        // Several analyses and the labelling tools share the CPU: idle threads sleep.
        b = b.with_intra_op_spinning(false).map_err(ort_err)?;
        b = b
            .with_optimization_level(ort::session::builder::GraphOptimizationLevel::All)
            .map_err(ort_err)?;
        // Never let ONNX Runtime pick a device on its own; CoreML only when asked for below.
        b = b
            .with_auto_device(ort::session::builder::AutoDevicePolicy::Default)
            .map_err(ort_err)?;
        if ep == Ep::CoreMl {
            let dir = self
                .cache_dir
                .join(&model.manifest.name)
                .join(model.manifest.version.to_string());
            std::fs::create_dir_all(&dir)?;
            b = b
                .with_execution_providers([ort::ep::CoreML::default()
                    .with_model_format(ModelFormat::MLProgram)
                    .with_compute_units(ComputeUnits::All)
                    .with_model_cache_dir(dir.display())
                    .build()])
                .map_err(ort_err)?;
        }
        b.commit_from_file(model.onnx())
            .map_err(|e| VisionError::ModelLoad {
                name: model.manifest.name.clone(),
                version: model.manifest.version,
                message: e.to_string(),
            })
    }
}

/// Detections (score, box) of a DETR style output pair above `thr`.
fn detections(
    logits: &ndarray::ArrayViewD<f32>,
    boxes: &ndarray::ArrayViewD<f32>,
    thr: f32,
) -> Vec<(f32, [f32; 4])> {
    let n = logits.shape()[1];
    (0..n)
        .filter_map(|q| {
            let s = 1.0 / (1.0 + (-logits[[0, q, 0]]).exp());
            (s >= thr).then(|| {
                (
                    s,
                    [
                        boxes[[0, q, 0]],
                        boxes[[0, q, 1]],
                        boxes[[0, q, 2]],
                        boxes[[0, q, 3]],
                    ],
                )
            })
        })
        .collect()
}

fn iou_cxcywh(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let to = |v: &[f32; 4]| [v[0] - v[2] / 2.0, v[1] - v[3] / 2.0, v[2], v[3]];
    crate::detect::iou(&to(a), &to(b))
}

/// Worst score difference between matched detections; 1.0 for a detection without a partner.
fn detection_diff(want: &[(f32, [f32; 4])], got: &[(f32, [f32; 4])]) -> f64 {
    let mut worst = 0.0f64;
    for (a, b) in [(want, got), (got, want)] {
        for (s, bx) in a {
            let best = b
                .iter()
                .filter(|(_, by)| iou_cxcywh(bx, by) >= 0.9)
                .map(|(t, _)| (s - t).abs())
                .fold(f32::MAX, f32::min);
            worst = worst.max(if best == f32::MAX { 1.0 } else { best as f64 });
        }
    }
    worst
}

/// Reproduce `golden.npz` with `ep`; returns the largest absolute difference.
/// Models with `params.parity_detections` compare their detections above that
/// score instead of raw tensors (query order of DETR style models is not stable).
pub fn check_golden(rt: &Runtime, model: &LoadedModel, ep: Ep) -> Result<f64, VisionError> {
    use ndarray::ArrayD;
    use ndarray_npy::NpzReader;
    let mut session = rt.session(model, ep, 4)?;
    let file = std::fs::File::open(model.dir.join("golden.npz"))?;
    let mut npz = NpzReader::new(file).map_err(|e| VisionError::Output(e.to_string()))?;
    let input = model
        .manifest
        .inputs
        .first()
        .ok_or_else(|| VisionError::Output("no input".into()))?;
    let parity_det = model
        .manifest
        .preprocessing
        .params
        .get("parity_detections")
        .map(|v| *v as f32);
    let mut worst = 0.0f64;
    for i in 0..3 {
        let x: ArrayD<f32> = npz
            .by_name(&format!("input_{}_{i}", input.name))
            .map_err(|e| VisionError::Output(e.to_string()))?;
        let outs = session
            .run(ort::inputs![input.name.as_str() => ort::value::TensorRef::from_array_view(&x).map_err(ort_err)?])
            .map_err(ort_err)?;
        let mut want_all = Vec::new();
        for o in &model.manifest.outputs {
            let want: ArrayD<f32> = npz
                .by_name(&format!("output_{}_{i}", o.name))
                .map_err(|e| VisionError::Output(e.to_string()))?;
            want_all.push(want);
        }
        if let (Some(thr), [wl, wb]) = (parity_det, &want_all[..]) {
            let gl = outs["logits"].try_extract_array::<f32>().map_err(ort_err)?;
            let gb = outs["pred_boxes"]
                .try_extract_array::<f32>()
                .map_err(ort_err)?;
            worst = worst.max(detection_diff(
                &detections(&wl.view(), &wb.view(), thr),
                &detections(&gl, &gb, thr),
            ));
            continue;
        }
        for (o, want) in model.manifest.outputs.iter().zip(&want_all) {
            let got = outs[o.name.as_str()]
                .try_extract_array::<f32>()
                .map_err(ort_err)?;
            if got.shape() != want.shape() {
                return Err(VisionError::Output(format!(
                    "{} has shape {:?}, golden {:?}",
                    o.name,
                    got.shape(),
                    want.shape()
                )));
            }
            let d = got
                .iter()
                .zip(want.iter())
                .map(|(a, b)| (a - b).abs() as f64)
                .fold(0.0, f64::max);
            worst = worst.max(d);
        }
    }
    Ok(worst)
}
