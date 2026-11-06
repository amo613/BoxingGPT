//! `person-reid`: appearance embedding of a person box, to tell the two
//! fighters, the referee and other people apart over a whole video; with the
//! output `boxer` also the probability that the person is a boxer.

use image::RgbImage;
use ndarray::Array4;
use ort::session::Session;
use ort::value::TensorRef;

use crate::image_ops::sample_rect;
use crate::models::{Ep, LoadedModel, Runtime};
use crate::{VisionError, ort_err};

/// Runs the embedding model on person boxes (stretched to the model input).
pub struct ReidEmbedder {
    session: Session,
    input: Array4<f32>,
    batch: usize,
    size: (usize, usize),
    mean: [f32; 3],
    std: [f32; 3],
    input_name: String,
    output_name: String,
    has_boxer: bool,
}

/// Embedding of one box.
#[derive(Clone, Debug)]
pub struct Embedding {
    /// L2 normalised.
    pub vector: Vec<f32>,
    /// Probability that the box shows a boxer (models with the `boxer` output).
    pub boxer: Option<f32>,
}

impl ReidEmbedder {
    /// Create the session from the verified model.
    pub fn new(rt: &Runtime, model: &LoadedModel, ep: Ep) -> Result<Self, VisionError> {
        let p = &model.manifest.preprocessing;
        let [h, w] = p
            .image_size
            .ok_or_else(|| VisionError::Config("person-reid needs image_size".into()))?;
        let batch = match model.manifest.inputs.first().and_then(|i| i.shape.first()) {
            Some(contracts::Dim::Fixed(b)) if *b > 0 => *b as usize,
            _ => 1,
        };
        let get = |v: &Option<Vec<f32>>, d: [f32; 3]| match v.as_deref() {
            Some([a, b, c]) => [*a, *b, *c],
            _ => d,
        };
        let name = |v: Option<&contracts::TensorSpec>, what: &str| {
            v.map(|t| t.name.clone())
                .ok_or_else(|| VisionError::Config(format!("person-reid needs an {what}")))
        };
        Ok(Self {
            session: rt.session(model, ep, 1)?,
            input: Array4::zeros((batch, 3, h as usize, w as usize)),
            batch,
            size: (h as usize, w as usize),
            mean: get(&p.mean, [0.0; 3]),
            std: get(&p.std, [255.0; 3]),
            input_name: name(model.manifest.inputs.first(), "input")?,
            output_name: name(model.manifest.outputs.first(), "output")?,
            has_boxer: model.manifest.outputs.iter().any(|o| o.name == "boxer"),
        })
    }

    /// Embedding of each box `(x, y, w, h)` in pixels of `img`.
    pub fn embed(
        &mut self,
        img: &RgbImage,
        boxes: &[[f32; 4]],
    ) -> Result<Vec<Embedding>, VisionError> {
        let (h, w) = self.size;
        let plane = 3 * h * w;
        let mut out = Vec::with_capacity(boxes.len());
        for chunk in boxes.chunks(self.batch) {
            {
                let slice = self
                    .input
                    .as_slice_mut()
                    .ok_or_else(|| VisionError::Output("input not contiguous".into()))?;
                for (i, b) in chunk.iter().enumerate() {
                    sample_rect(
                        img,
                        (b[0], b[1], b[2], b[3]),
                        w,
                        h,
                        self.mean,
                        self.std,
                        self.mean,
                        &mut slice[i * plane..(i + 1) * plane],
                    );
                }
            }
            let outputs = self
                .session
                .run(ort::inputs![self.input_name.as_str() => TensorRef::from_array_view(&self.input).map_err(ort_err)?])
                .map_err(ort_err)?;
            let e = outputs[self.output_name.as_str()]
                .try_extract_array::<f32>()
                .map_err(ort_err)?;
            let dim = e.len() / self.batch;
            let flat: Vec<f32> = e.iter().copied().collect();
            let boxer: Option<Vec<f32>> = if self.has_boxer {
                Some(
                    outputs["boxer"]
                        .try_extract_array::<f32>()
                        .map_err(ort_err)?
                        .iter()
                        .copied()
                        .collect(),
                )
            } else {
                None
            };
            for i in 0..chunk.len() {
                let v = &flat[i * dim..(i + 1) * dim];
                let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
                out.push(Embedding {
                    vector: v.iter().map(|x| x / n).collect(),
                    boxer: boxer.as_ref().and_then(|b| b.get(i).copied()),
                });
            }
        }
        Ok(out)
    }
}
