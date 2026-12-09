//! `pose` (RTMPose m, Halpe 26): keypoints of up to four persons per frame.

use domain::keypoints::NUM_KEYPOINTS;
use domain::pose::{Keypoint, Pose};
use image::RgbImage;
use ndarray::Array4;
use ort::session::Session;
use ort::value::TensorRef;

use crate::image_ops::sample_rect;
use crate::models::{Ep, LoadedModel, Runtime};
use crate::{VisionError, ort_err};

/// Runs the top down pose model on person boxes.
pub struct PoseEstimator {
    session: Session,
    input: Array4<f32>,
    batch: usize,
    size: (usize, usize),
    mean: [f32; 3],
    std: [f32; 3],
    padding: f32,
    split: f32,
}

/// Crop box (x0, y0, w, h) around a person: enlarged by `padding`, aspect of the model input.
pub fn crop_box(bbox: &[f32; 4], padding: f32, aspect_w_over_h: f32) -> (f32, f32, f32, f32) {
    let cx = bbox[0] + bbox[2] / 2.0;
    let cy = bbox[1] + bbox[3] / 2.0;
    let (mut w, mut h) = (bbox[2] * padding, bbox[3] * padding);
    if w > h * aspect_w_over_h {
        h = w / aspect_w_over_h;
    } else {
        w = h * aspect_w_over_h;
    }
    (cx - w / 2.0, cy - h / 2.0, w, h)
}

impl PoseEstimator {
    /// Create the session from the verified model.
    pub fn new(rt: &Runtime, model: &LoadedModel, ep: Ep) -> Result<Self, VisionError> {
        let p = &model.manifest.preprocessing;
        let [h, w] = p
            .image_size
            .ok_or_else(|| VisionError::Config("pose needs image_size".into()))?;
        let batch = match model.manifest.inputs.first().and_then(|i| i.shape.first()) {
            Some(contracts::Dim::Fixed(b)) if *b > 0 => *b as usize,
            _ => 1,
        };
        let get = |v: &Option<Vec<f32>>, d: [f32; 3]| match v.as_deref() {
            Some([a, b, c]) => [*a, *b, *c],
            _ => d,
        };
        Ok(Self {
            session: rt.session(model, ep, 4)?,
            input: Array4::zeros((batch, 3, h as usize, w as usize)),
            batch,
            size: (h as usize, w as usize),
            mean: get(&p.mean, [123.675, 116.28, 103.53]),
            std: get(&p.std, [58.395, 57.12, 57.375]),
            padding: p.params.get("crop_padding").copied().unwrap_or(1.25) as f32,
            split: p.params.get("simcc_split_ratio").copied().unwrap_or(2.0) as f32,
        })
    }

    /// Keypoints for each box, in pixels of the frame.
    pub fn estimate(
        &mut self,
        img: &RgbImage,
        boxes: &[[f32; 4]],
    ) -> Result<Vec<Pose>, VisionError> {
        let (h, w) = self.size;
        let aspect = w as f32 / h as f32;
        let mut out = Vec::with_capacity(boxes.len());
        for chunk in boxes.chunks(self.batch) {
            let crops: Vec<(f32, f32, f32, f32)> = chunk
                .iter()
                .map(|b| crop_box(b, self.padding, aspect))
                .collect();
            let plane = 3 * h * w;
            {
                let slice = self
                    .input
                    .as_slice_mut()
                    .ok_or_else(|| VisionError::Output("input not contiguous".into()))?;
                for (i, c) in crops.iter().enumerate() {
                    sample_rect(
                        img,
                        *c,
                        w,
                        h,
                        self.mean,
                        self.std,
                        [0.0; 3],
                        &mut slice[i * plane..(i + 1) * plane],
                    );
                }
                for v in slice[crops.len() * plane..].iter_mut() {
                    *v = 0.0;
                }
            }
            let outputs = self
                .session
                .run(ort::inputs!["input" => TensorRef::from_array_view(&self.input).map_err(ort_err)?])
                .map_err(ort_err)?;
            let sx = outputs["simcc_x"]
                .try_extract_array::<f32>()
                .map_err(ort_err)?;
            let sy = outputs["simcc_y"]
                .try_extract_array::<f32>()
                .map_err(ort_err)?;
            if sx.shape()[1] != NUM_KEYPOINTS {
                return Err(VisionError::Output(format!(
                    "pose returns {} keypoints",
                    sx.shape()[1]
                )));
            }
            for (i, (x0, y0, cw, ch)) in crops.iter().enumerate() {
                let mut pose: Pose = [Keypoint::default(); NUM_KEYPOINTS];
                for (k, kpt) in pose.iter_mut().enumerate() {
                    let (mut bx, mut vx) = (0usize, f32::MIN);
                    for (j, v) in sx.slice(ndarray::s![i, k, ..]).iter().enumerate() {
                        if *v > vx {
                            vx = *v;
                            bx = j;
                        }
                    }
                    let (mut by, mut vy) = (0usize, f32::MIN);
                    for (j, v) in sy.slice(ndarray::s![i, k, ..]).iter().enumerate() {
                        if *v > vy {
                            vy = *v;
                            by = j;
                        }
                    }
                    let u = bx as f32 / self.split;
                    let v = by as f32 / self.split;
                    *kpt = Keypoint {
                        x: x0 + u / w as f32 * cw,
                        y: y0 + v / h as f32 * ch,
                        score: vx.min(vy).max(0.0),
                    };
                }
                out.push(pose);
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_box_keeps_aspect_and_centre() {
        let (x, y, w, h) = crop_box(&[100.0, 100.0, 50.0, 200.0], 1.25, 0.75);
        assert!((w / h - 0.75).abs() < 1e-5);
        assert!((x + w / 2.0 - 125.0).abs() < 1e-4 && (y + h / 2.0 - 200.0).abs() < 1e-4);
    }
}
