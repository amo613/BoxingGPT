//! `strike-attributes`: technique, target, outcome and learned impact level of one
//! detected strike, from the keypoint features of both fighters around its start.

use domain::strike_attributes::AttributeProbs;
use domain::strike_features::ATTR_WIDTH;
use ndarray::Array3;
use ort::session::Session;
use ort::value::TensorRef;

use crate::models::{Ep, LoadedModel, Runtime};
use crate::{VisionError, ort_err};

/// The model with its window (steps before and after the start at 30 Hz).
pub struct StrikeAttributes {
    session: Session,
    input: Array3<f32>,
    /// Steps before the start in the window.
    pub before: usize,
    /// Steps after the start in the window.
    pub after: usize,
    /// The model also wants `lead_flags` on every step (`params.lead`).
    pub lead: bool,
}

impl StrikeAttributes {
    /// Create the session (CPU: the model is tiny).
    pub fn new(rt: &Runtime, model: &LoadedModel, ep: Ep) -> Result<Self, VisionError> {
        let p = &model.manifest.preprocessing.params;
        let get = |k: &str| {
            p.get(k)
                .copied()
                .ok_or_else(|| VisionError::Config(format!("strike-attributes needs params.{k}")))
        };
        let before = get("before_steps")? as usize;
        let after = get("after_steps")? as usize;
        let lead = p.get("lead").is_some_and(|v| *v > 0.5);
        let width = ATTR_WIDTH + if lead { 2 } else { 0 };
        Ok(Self {
            session: rt.session(model, ep, 1)?,
            input: Array3::zeros((1, before + after + 1, width)),
            before,
            after,
            lead,
        })
    }

    /// Class probabilities for one flattened window of `attribute_window` (with `lead`: plus
    /// `lead_flags` on every step, see `with_extra`).
    pub fn probs(&mut self, window: &[f32]) -> Result<AttributeProbs, VisionError> {
        let slice = self
            .input
            .as_slice_mut()
            .ok_or_else(|| VisionError::Output("input not contiguous".into()))?;
        if slice.len() != window.len() {
            return Err(VisionError::Output(format!(
                "window has {} values, the model wants {}",
                window.len(),
                slice.len()
            )));
        }
        slice.copy_from_slice(window);
        let out = self
            .session
            .run(ort::inputs!["x" => TensorRef::from_array_view(&self.input).map_err(ort_err)?])
            .map_err(ort_err)?;
        let head = |name: &str, n: usize| -> Result<Vec<f32>, VisionError> {
            let a = out[name].try_extract_array::<f32>().map_err(ort_err)?;
            let v: Vec<f32> = a.iter().copied().collect();
            if v.len() != n {
                return Err(VisionError::Output(format!(
                    "{name} has {} values",
                    v.len()
                )));
            }
            Ok(v)
        };
        let (t, g, o, i) = (
            head("technique", 5)?,
            head("target", 2)?,
            head("outcome", 6)?,
            head("impact", 3)?,
        );
        Ok(AttributeProbs {
            technique: [t[0], t[1], t[2], t[3], t[4]],
            target: [g[0], g[1]],
            outcome: [o[0], o[1], o[2], o[3], o[4], o[5]],
            impact: [i[0], i[1], i[2]],
        })
    }
}
