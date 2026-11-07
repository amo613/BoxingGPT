//! `gong-detector`: YAMNet (log mel patches of 0.96 s) with a head that gives
//! the probability of a boxing bell; the front end must equal
//! `boxinggpt_ml.audio.yamnet` (parity test against a Python fixture).

use ndarray::Array4;
use ort::session::Session;
use ort::value::TensorRef;
use rustfft::FftPlanner;
use rustfft::num_complex::Complex32;

use crate::models::{Ep, LoadedModel, Runtime};
use crate::{VisionError, ort_err};

const SR: f32 = 16000.0;
const WIN: usize = 400;
const HOP: usize = 160;
const NFFT: usize = 512;
/// Mel bands of a frame.
pub const N_MELS: usize = 64;
/// Frames of one patch (0.96 s).
pub const PATCH: usize = 96;
/// Seconds between two log mel frames.
pub const FRAME_S: f64 = HOP as f64 / SR as f64;

fn hz_to_mel(f: f32) -> f32 {
    1127.0 * (1.0 + f / 700.0).ln()
}

/// `[257][64]` like `tf.signal.linear_to_mel_weight_matrix` (125 to 7500 Hz, no DC).
fn mel_matrix() -> Vec<[f32; N_MELS]> {
    let bins = NFFT / 2 + 1;
    let (lo, hi) = (hz_to_mel(125.0), hz_to_mel(7500.0));
    let edges: Vec<f32> = (0..N_MELS + 2)
        .map(|i| lo + (hi - lo) * i as f32 / (N_MELS + 1) as f32)
        .collect();
    (0..bins)
        .map(|k| {
            let mut row = [0.0f32; N_MELS];
            if k == 0 {
                return row;
            }
            let m = hz_to_mel(k as f32 * (SR / 2.0) / (bins - 1) as f32);
            for (j, r) in row.iter_mut().enumerate() {
                let up = (m - edges[j]) / (edges[j + 1] - edges[j]);
                let down = (edges[j + 2] - m) / (edges[j + 2] - edges[j + 1]);
                *r = up.min(down).max(0.0);
            }
            row
        })
        .collect()
}

/// Log mel frames `[n][64]` of mono 16 kHz samples; frame `k` starts at sample `k * 160`.
pub fn log_mel(samples: &[i16]) -> Vec<[f32; N_MELS]> {
    if samples.len() < WIN {
        return Vec::new();
    }
    let n = 1 + (samples.len() - WIN) / HOP;
    let window: Vec<f32> = (0..WIN)
        .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / WIN as f32).cos())
        .collect();
    let mel = mel_matrix();
    let fft = FftPlanner::new().plan_fft_forward(NFFT);
    let mut buf = vec![Complex32::default(); NFFT];
    let mut out = Vec::with_capacity(n);
    for f in 0..n {
        for (i, b) in buf.iter_mut().enumerate() {
            *b = if i < WIN {
                Complex32::new(samples[f * HOP + i] as f32 / 32768.0 * window[i], 0.0)
            } else {
                Complex32::default()
            };
        }
        fft.process(&mut buf);
        let mut row = [0.0f32; N_MELS];
        for (k, w) in mel.iter().enumerate() {
            let mag = buf[k].norm();
            for (r, wj) in row.iter_mut().zip(w.iter()) {
                *r += mag * wj;
            }
        }
        for r in row.iter_mut() {
            *r = (*r + 0.001).ln();
        }
        out.push(row);
    }
    out
}

/// The model with its peak threshold.
pub struct GongDetector {
    session: Session,
    input: Array4<f32>,
    /// Peak threshold of the bell probability.
    pub tau: f32,
    /// Smallest gap between two gongs (seconds).
    pub min_gap_s: f64,
}

impl GongDetector {
    /// Create the session (CPU: one small patch at a time).
    pub fn new(rt: &Runtime, model: &LoadedModel, ep: Ep) -> Result<Self, VisionError> {
        let p = &model.manifest.preprocessing.params;
        Ok(Self {
            session: rt.session(model, ep, 2)?,
            input: Array4::zeros((1, 1, PATCH, N_MELS)),
            tau: p.get("tau").copied().unwrap_or(0.5) as f32,
            min_gap_s: p.get("min_gap_s").copied().unwrap_or(2.0),
        })
    }

    /// Bell probability of the patch starting at frame `start`.
    pub fn prob(&mut self, mel: &[[f32; N_MELS]], start: usize) -> Result<f32, VisionError> {
        {
            let slice = self
                .input
                .as_slice_mut()
                .ok_or_else(|| VisionError::Output("input not contiguous".into()))?;
            for (i, row) in mel[start..start + PATCH].iter().enumerate() {
                slice[i * N_MELS..(i + 1) * N_MELS].copy_from_slice(row);
            }
        }
        let out = self
            .session
            .run(ort::inputs!["audio" => TensorRef::from_array_view(&self.input).map_err(ort_err)?])
            .map_err(ort_err)?;
        let g = out["gong"].try_extract_array::<f32>().map_err(ort_err)?;
        g.iter()
            .next()
            .copied()
            .ok_or_else(|| VisionError::Output("empty gong output".into()))
    }

    /// Gong times (seconds from the first sample): local maxima of the bell
    /// probability above `tau`, patches every `hop_frames`, at least `min_gap_s` apart.
    pub fn gongs(
        &mut self,
        mel: &[[f32; N_MELS]],
        hop_frames: usize,
    ) -> Result<Vec<f64>, VisionError> {
        if mel.len() < PATCH {
            return Ok(Vec::new());
        }
        let starts: Vec<usize> = (0..=mel.len() - PATCH).step_by(hop_frames.max(1)).collect();
        let mut probs = Vec::with_capacity(starts.len());
        for s in &starts {
            probs.push(self.prob(mel, *s)?);
        }
        let centre = |i: usize| (starts[i] as f64 + PATCH as f64 / 2.0) * FRAME_S;
        let mut order: Vec<usize> = (0..probs.len()).filter(|&i| probs[i] >= self.tau).collect();
        order.sort_by(|a, b| probs[*b].total_cmp(&probs[*a]));
        let mut out: Vec<f64> = Vec::new();
        for i in order {
            let t = centre(i);
            if out.iter().all(|u| (u - t).abs() >= self.min_gap_s) {
                out.push(t);
            }
        }
        out.sort_by(f64::total_cmp);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndarray::{Array1, Array2};
    use ndarray_npy::NpzReader;

    #[test]
    fn log_mel_matches_python() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/yamnet_logmel.npz");
        let mut npz = NpzReader::new(std::fs::File::open(path).unwrap()).unwrap();
        let samples: Array1<i16> = npz.by_name("samples").unwrap();
        let want: Array2<f32> = npz.by_name("logmel").unwrap();
        let got = log_mel(samples.as_slice().unwrap());
        assert_eq!(got.len(), want.shape()[0]);
        let mut worst = 0.0f32;
        for (i, row) in got.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                worst = worst.max((v - want[[i, j]]).abs());
            }
        }
        assert!(worst < 1e-3, "largest difference {worst}");
    }
}
