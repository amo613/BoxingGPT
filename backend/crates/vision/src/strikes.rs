//! `strike-spotter`: per 30 Hz window the probability that a left or right arm
//! extension of each fighter starts 0.5 s before the window end.

use domain::strike_features::{N_FEAT, WINDOW};
use ndarray::Array4;
use ort::session::Session;
use ort::value::TensorRef;

use crate::models::{Ep, LoadedModel, Runtime};
use crate::{VisionError, ort_err};

/// The model with its threshold and calibration from `model.json`.
pub struct StrikeSpotter {
    session: Session,
    input: Array4<f32>,
    /// Peak threshold τ.
    pub tau: f32,
    platt: (f32, f32),
    /// Peak rule window before and after the evaluated step (seconds).
    pub peak_before_s: f64,
    pub peak_after_s: f64,
}

impl StrikeSpotter {
    /// Create the session (CPU: the model is tiny).
    pub fn new(rt: &Runtime, model: &LoadedModel, ep: Ep) -> Result<Self, VisionError> {
        let p = &model.manifest.preprocessing.params;
        let get = |k: &str| {
            p.get(k)
                .copied()
                .ok_or_else(|| VisionError::Config(format!("strike-spotter needs params.{k}")))
        };
        let platt = match &model.manifest.calibration {
            Some(c) if c.kind == "platt" => (
                c.values["a"].as_f64().unwrap_or(1.0) as f32,
                c.values["b"].as_f64().unwrap_or(0.0) as f32,
            ),
            _ => (1.0, 0.0),
        };
        Ok(Self {
            session: rt.session(model, ep, 1)?,
            input: Array4::zeros((1, WINDOW, 2, N_FEAT)),
            tau: get("tau")? as f32,
            platt,
            peak_before_s: get("peak_before_s")?,
            peak_after_s: get("peak_after_s")?,
        })
    }

    /// Probabilities `[fighter][hand]` for one flattened window.
    pub fn probs(&mut self, window: &[f32]) -> Result<[[f32; 2]; 2], VisionError> {
        let slice = self
            .input
            .as_slice_mut()
            .ok_or_else(|| VisionError::Output("input not contiguous".into()))?;
        slice.copy_from_slice(window);
        let out = self
            .session
            .run(ort::inputs!["x" => TensorRef::from_array_view(&self.input).map_err(ort_err)?])
            .map_err(ort_err)?;
        let p = out["probs"].try_extract_array::<f32>().map_err(ort_err)?;
        Ok([[p[[0, 0, 0]], p[[0, 0, 1]]], [p[[0, 1, 0]], p[[0, 1, 1]]]])
    }

    /// Calibrated confidence of a peak value (Platt scaling on the logit).
    pub fn calibrate(&self, p: f32) -> f32 {
        let p = p.clamp(1e-6, 1.0 - 1e-6);
        let z = (p / (1.0 - p)).ln();
        1.0 / (1.0 + (-(self.platt.0 * z + self.platt.1)).exp())
    }
}
