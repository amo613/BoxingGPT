//! `person-detector` (D-FINE S on COCO): person boxes per analysis frame.

use contracts::Resize;
use image::RgbImage;
use ndarray::Array4;
use ort::session::Session;
use ort::value::TensorRef;
use serde::{Deserialize, Serialize};

use crate::image_ops::sample_rect;
use crate::models::{Ep, LoadedModel, Runtime};
use crate::{VisionError, ort_err};

/// Settings of the stage (section `[detect]` of `analysis.toml`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DetectConfig {
    /// Persons from this score.
    pub min_score: f32,
    /// Overlapping boxes above this IoU are merged (D-FINE rarely needs it).
    pub nms_iou: f32,
}

impl Default for DetectConfig {
    fn default() -> Self {
        Self {
            min_score: 0.35,
            nms_iou: 0.7,
        }
    }
}

/// A person box in pixels of the analysis frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detection {
    /// x, y, w, h.
    pub bbox: [f32; 4],
    pub score: f32,
}

/// Intersection over union of two x, y, w, h boxes.
pub fn iou(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let x0 = a[0].max(b[0]);
    let y0 = a[1].max(b[1]);
    let x1 = (a[0] + a[2]).min(b[0] + b[2]);
    let y1 = (a[1] + a[3]).min(b[1] + b[3]);
    let inter = (x1 - x0).max(0.0) * (y1 - y0).max(0.0);
    let union = a[2] * a[3] + b[2] * b[3] - inter;
    if union <= 0.0 { 0.0 } else { inter / union }
}

/// Preprocessing of the detector input; can run on another thread.
#[derive(Clone, Debug)]
pub struct DetectorInput {
    size: (usize, usize),
    mean: [f32; 3],
    std: [f32; 3],
    letterbox: bool,
}

/// A prepared input tensor and the source rectangle it covers.
pub struct Prepared {
    tensor: Array4<f32>,
    rect: (f32, f32, f32, f32),
    image: (f32, f32),
}

impl DetectorInput {
    /// Letterbox (or stretch) `img` into a normalised NCHW tensor.
    pub fn prepare(&self, img: &RgbImage) -> Result<Prepared, VisionError> {
        let (ih, iw) = (img.height() as f32, img.width() as f32);
        let (oh, ow) = (self.size.0 as f32, self.size.1 as f32);
        let (sx, sy) = if self.letterbox {
            let s = (ow / iw).min(oh / ih);
            (s, s)
        } else {
            (ow / iw, oh / ih)
        };
        let rect_w = ow / sx;
        let rect_h = oh / sy;
        let rect = ((iw - rect_w) / 2.0, (ih - rect_h) / 2.0, rect_w, rect_h);
        let mut tensor = Array4::zeros((1, 3, self.size.0, self.size.1));
        let slice = tensor
            .as_slice_mut()
            .ok_or_else(|| VisionError::Output("input not contiguous".into()))?;
        sample_rect(
            img,
            rect,
            self.size.1,
            self.size.0,
            self.mean,
            self.std,
            [114.0; 3],
            slice,
        );
        Ok(Prepared {
            tensor,
            rect,
            image: (iw, ih),
        })
    }
}

/// Runs the person detector.
pub struct PersonDetector {
    session: Session,
    input: DetectorInput,
    cfg: DetectConfig,
}

fn triple(v: &Option<Vec<f32>>, default: f32) -> [f32; 3] {
    match v.as_deref() {
        Some([a, b, c]) => [*a, *b, *c],
        _ => [default; 3],
    }
}

impl PersonDetector {
    /// Create the session from the verified model.
    pub fn new(
        rt: &Runtime,
        model: &LoadedModel,
        ep: Ep,
        cfg: DetectConfig,
    ) -> Result<Self, VisionError> {
        let p = &model.manifest.preprocessing;
        let [h, w] = p
            .image_size
            .ok_or_else(|| VisionError::Config("person-detector needs image_size".into()))?;
        Ok(Self {
            session: rt.session(model, ep, 4)?,
            input: DetectorInput {
                size: (h as usize, w as usize),
                mean: triple(&p.mean, 0.0),
                std: triple(&p.std, 255.0),
                letterbox: p.resize != Some(Resize::Stretch),
            },
            cfg,
        })
    }

    /// The preprocessing, for use on another thread.
    pub fn input(&self) -> DetectorInput {
        self.input.clone()
    }

    /// Person boxes of one frame, highest score first.
    pub fn detect(&mut self, img: &RgbImage) -> Result<Vec<Detection>, VisionError> {
        let p = self.input.prepare(img)?;
        self.detect_prepared(&p)
    }

    /// Person boxes from a prepared input.
    pub fn detect_prepared(&mut self, p: &Prepared) -> Result<Vec<Detection>, VisionError> {
        let (x0, y0, rect_w, rect_h) = p.rect;
        let (iw, ih) = p.image;
        let outputs = self
            .session
            .run(ort::inputs!["pixel_values" => TensorRef::from_array_view(&p.tensor).map_err(ort_err)?])
            .map_err(ort_err)?;
        let logits = outputs["logits"]
            .try_extract_array::<f32>()
            .map_err(ort_err)?;
        let boxes = outputs["pred_boxes"]
            .try_extract_array::<f32>()
            .map_err(ort_err)?;
        let n = logits.shape()[1];
        let mut dets = Vec::new();
        for q in 0..n {
            let score = 1.0 / (1.0 + (-logits[[0, q, 0]]).exp());
            if score < self.cfg.min_score {
                continue;
            }
            let (cx, cy, bw, bh) = (
                boxes[[0, q, 0]],
                boxes[[0, q, 1]],
                boxes[[0, q, 2]],
                boxes[[0, q, 3]],
            );
            let x = x0 + (cx - bw / 2.0) * rect_w;
            let y = y0 + (cy - bh / 2.0) * rect_h;
            let (w, h) = (bw * rect_w, bh * rect_h);
            let (xa, ya) = (x.max(0.0), y.max(0.0));
            let (xb, yb) = ((x + w).min(iw), (y + h).min(ih));
            if xb - xa < 2.0 || yb - ya < 2.0 {
                continue;
            }
            dets.push(Detection {
                bbox: [xa, ya, xb - xa, yb - ya],
                score,
            });
        }
        dets.sort_by(|a, b| b.score.total_cmp(&a.score));
        let mut kept: Vec<Detection> = Vec::with_capacity(dets.len());
        for d in dets {
            if kept
                .iter()
                .all(|k| iou(&k.bbox, &d.bbox) < self.cfg.nms_iou)
            {
                kept.push(d);
            }
        }
        Ok(kept)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iou_of_identical_boxes_is_one() {
        assert!((iou(&[0.0, 0.0, 10.0, 10.0], &[0.0, 0.0, 10.0, 10.0]) - 1.0).abs() < 1e-6);
        assert_eq!(iou(&[0.0, 0.0, 10.0, 10.0], &[20.0, 20.0, 5.0, 5.0]), 0.0);
    }
}
