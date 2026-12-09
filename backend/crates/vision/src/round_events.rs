//! `round-events`: per 10 Hz step the probabilities of clinch, referee break and referee pause
//! from the keypoint features of both fighters, the live flag and the third person between them.

use domain::round_events::{EVENTS, Post, WIDTH};
use ndarray::Array3;
use ort::session::Session;
use ort::value::TensorRef;

use crate::models::{Ep, LoadedModel, Runtime};
use crate::{VisionError, ort_err};

/// The model with its step and the post-processing per event (order of `EVENTS`).
pub struct RoundEvents {
    session: Session,
    /// 30 Hz feature steps per model step.
    pub stride: usize,
    /// Threshold, shortest span and closed gap per event.
    pub post: [Post; 3],
}

impl RoundEvents {
    /// Create the session (CPU: the model is small).
    pub fn new(rt: &Runtime, model: &LoadedModel, ep: Ep) -> Result<Self, VisionError> {
        let p = &model.manifest.preprocessing.params;
        let get = |k: &str| {
            p.get(k)
                .copied()
                .ok_or_else(|| VisionError::Config(format!("round-events needs params.{k}")))
        };
        if get("width")? as usize != WIDTH {
            return Err(VisionError::Config(format!(
                "round-events wants {} values per step, the worker builds {WIDTH}",
                get("width")?
            )));
        }
        let post = |ev: &str| -> Result<Post, VisionError> {
            Ok(Post {
                threshold: get(&format!("{ev}_threshold"))? as f32,
                min_s: get(&format!("{ev}_min_s"))?,
                gap_s: get(&format!("{ev}_gap_s"))?,
            })
        };
        Ok(Self {
            session: rt.session(model, ep, 1)?,
            stride: get("stride")? as usize,
            post: [post(EVENTS[0])?, post(EVENTS[1])?, post(EVENTS[2])?],
        })
    }

    /// Probabilities `[step][event]` for `x` = `steps` rows of `WIDTH` values.
    pub fn probs(&mut self, x: Vec<f32>, steps: usize) -> Result<Vec<[f32; 3]>, VisionError> {
        let input = Array3::from_shape_vec((1, steps, WIDTH), x)
            .map_err(|e| VisionError::Output(format!("round-events input: {e}")))?;
        let out = self
            .session
            .run(ort::inputs!["x" => TensorRef::from_array_view(&input).map_err(ort_err)?])
            .map_err(ort_err)?;
        let a = out["probs"].try_extract_array::<f32>().map_err(ort_err)?;
        let v: Vec<f32> = a.iter().copied().collect();
        if v.len() != steps * 3 {
            return Err(VisionError::Output(format!("probs has {} values", v.len())));
        }
        Ok(v.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect())
    }
}
