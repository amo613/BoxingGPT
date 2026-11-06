//! `shot-boundary` (TransNetV2): cut probability per analysis frame, run in
//! overlapping windows of 100 thumbnails (48 × 27) with 50 frames step.

use std::collections::VecDeque;

use ndarray::Array5;
use ort::session::Session;
use ort::value::TensorRef;

use crate::models::{Ep, LoadedModel, Runtime};
use crate::{VisionError, ort_err};

/// Thumbnail width and height of the model.
pub const THUMB_W: usize = 48;
pub const THUMB_H: usize = 27;
const WIN: usize = 100;
const STEP: usize = 50;
const CTX: usize = 25;
/// The shot model runs on the CPU: it keeps the GPU free and fails on CoreML.
pub const EP: Ep = Ep::Cpu;

/// Streaming shot boundary detector.
pub struct ShotBoundary {
    session: Session,
    input_name: String,
    sigmoid: bool,
    /// Thumbnails starting at frame `buf_start` (unpadded index).
    buf: VecDeque<Vec<u8>>,
    buf_start: i64,
    first: Option<Vec<u8>>,
    pushed: i64,
    next_window: i64,
    preds: Vec<f32>,
}

impl ShotBoundary {
    /// Create the session (CPU keeps the GPU free for detection and pose).
    pub fn new(rt: &Runtime, model: &LoadedModel, ep: Ep) -> Result<Self, VisionError> {
        let session = rt.session(model, ep, 4)?;
        let input_name = session
            .inputs()
            .first()
            .map(|i| i.name().to_string())
            .unwrap_or_else(|| "input".into());
        let sigmoid = model
            .manifest
            .preprocessing
            .params
            .get("apply_sigmoid")
            .copied()
            .unwrap_or(1.0)
            > 0.5;
        Ok(Self {
            session,
            input_name,
            sigmoid,
            buf: VecDeque::new(),
            buf_start: 0,
            first: None,
            pushed: 0,
            next_window: 0,
            preds: Vec::new(),
        })
    }

    fn frame(&self, f: i64) -> &[u8] {
        let clamped = f.clamp(0, self.pushed - 1);
        if clamped < self.buf_start {
            return self.first.as_deref().unwrap_or(&[]);
        }
        &self.buf[(clamped - self.buf_start) as usize]
    }

    fn run_window(&mut self, k: i64) -> Result<(), VisionError> {
        let start = k * STEP as i64 - CTX as i64;
        let mut x = Array5::<f32>::zeros((1, WIN, THUMB_H, THUMB_W, 3));
        {
            let slice = x
                .as_slice_mut()
                .ok_or_else(|| VisionError::Output("input not contiguous".into()))?;
            let fsz = THUMB_H * THUMB_W * 3;
            for i in 0..WIN {
                let src = self.frame(start + i as i64);
                for (d, s) in slice[i * fsz..(i + 1) * fsz].iter_mut().zip(src) {
                    *d = *s as f32;
                }
            }
        }
        let outputs = self
            .session
            .run(ort::inputs![self.input_name.as_str() => TensorRef::from_array_view(&x).map_err(ort_err)?])
            .map_err(ort_err)?;
        let single = outputs[0].try_extract_array::<f32>().map_err(ort_err)?;
        for i in CTX..CTX + STEP {
            let f = start + i as i64;
            if f >= self.pushed {
                break;
            }
            let v = single[[0, i, 0]];
            self.preds.push(if self.sigmoid {
                1.0 / (1.0 + (-v).exp())
            } else {
                v
            });
        }
        // Keep only what later windows still need.
        let keep_from = (k + 1) * STEP as i64 - CTX as i64;
        while self.buf_start < keep_from && self.buf.len() > 1 {
            self.buf.pop_front();
            self.buf_start += 1;
        }
        Ok(())
    }

    /// Add the next thumbnail (`48 × 27` RGB bytes).
    pub fn push(&mut self, thumb: Vec<u8>) -> Result<(), VisionError> {
        if self.first.is_none() {
            self.first = Some(thumb.clone());
        }
        self.buf.push_back(thumb);
        self.pushed += 1;
        while self.next_window * (STEP as i64) + (WIN - CTX) as i64 <= self.pushed {
            let k = self.next_window;
            self.run_window(k)?;
            self.next_window += 1;
        }
        Ok(())
    }

    /// Run the remaining windows and return one probability per pushed frame.
    pub fn finish(mut self) -> Result<Vec<f32>, VisionError> {
        while (self.preds.len() as i64) < self.pushed {
            let k = self.next_window;
            self.run_window(k)?;
            self.next_window += 1;
        }
        Ok(self.preds)
    }
}
