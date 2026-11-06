//! Audio features: log mel spectrogram and loudness peaks (gong candidates for labelling).

use rustfft::FftPlanner;
use rustfft::num_complex::Complex32;
use serde::{Deserialize, Serialize};

/// Settings of the stage (section `[audio]` of `analysis.toml`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioConfig {
    pub sample_rate: u32,
    pub n_mels: usize,
    pub win_s: f64,
    pub hop_s: f64,
    pub fmin: f32,
    pub fmax: f32,
    pub peak_db_above_median: f32,
    pub peak_min_gap_s: f64,
}

fn hz_to_mel(f: f32) -> f32 {
    2595.0 * (1.0 + f / 700.0).log10()
}

fn mel_to_hz(m: f32) -> f32 {
    700.0 * (10f32.powf(m / 2595.0) - 1.0)
}

/// Log mel spectrogram (`frames × n_mels`, natural log of power plus 1e-6) and RMS in dB per frame.
pub fn log_mel(samples: &[i16], cfg: &AudioConfig) -> (Vec<Vec<f32>>, Vec<f32>) {
    let sr = cfg.sample_rate as f32;
    let win = (cfg.win_s * sr as f64).round() as usize;
    let hop = (cfg.hop_s * sr as f64).round() as usize;
    let n_fft = win.next_power_of_two();
    let fft = FftPlanner::new().plan_fft_forward(n_fft);
    let hann: Vec<f32> = (0..win)
        .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / win as f32).cos())
        .collect();
    let bins = n_fft / 2 + 1;
    let (mlo, mhi) = (hz_to_mel(cfg.fmin), hz_to_mel(cfg.fmax.min(sr / 2.0)));
    let edges: Vec<f32> = (0..cfg.n_mels + 2)
        .map(|i| {
            mel_to_hz(mlo + (mhi - mlo) * i as f32 / (cfg.n_mels + 1) as f32) * n_fft as f32 / sr
        })
        .collect();
    let mut mel = Vec::new();
    let mut rms_db = Vec::new();
    let mut buf = vec![Complex32::default(); n_fft];
    let mut start = 0usize;
    while start + win <= samples.len() {
        let mut energy = 0.0f32;
        for (i, b) in buf.iter_mut().enumerate() {
            *b = if i < win {
                let s = samples[start + i] as f32 / 32768.0;
                energy += s * s;
                Complex32::new(s * hann[i], 0.0)
            } else {
                Complex32::default()
            };
        }
        fft.process(&mut buf);
        let power: Vec<f32> = buf[..bins].iter().map(|c| c.norm_sqr()).collect();
        let mut row = vec![0.0f32; cfg.n_mels];
        for (m, r) in row.iter_mut().enumerate() {
            let (l, c, h) = (edges[m], edges[m + 1], edges[m + 2]);
            let mut acc = 0.0;
            for (k, p) in power.iter().enumerate() {
                let kf = k as f32;
                let w = if kf > l && kf <= c {
                    (kf - l) / (c - l).max(1e-6)
                } else if kf > c && kf < h {
                    (h - kf) / (h - c).max(1e-6)
                } else {
                    0.0
                };
                acc += w * p;
            }
            *r = (acc + 1e-6).ln();
        }
        mel.push(row);
        rms_db.push(10.0 * (energy / win as f32 + 1e-10).log10());
        start += hop;
    }
    (mel, rms_db)
}

/// Times (seconds from the window start) of loudness peaks well above the median.
pub fn loudness_peaks(rms_db: &[f32], cfg: &AudioConfig) -> Vec<f64> {
    if rms_db.is_empty() {
        return Vec::new();
    }
    let mut sorted = rms_db.to_vec();
    sorted.sort_by(f32::total_cmp);
    let median = sorted[sorted.len() / 2];
    let gap = (cfg.peak_min_gap_s / cfg.hop_s).round() as usize;
    let mut out: Vec<(usize, f32)> = Vec::new();
    for i in 1..rms_db.len().saturating_sub(1) {
        let v = rms_db[i];
        if v < median + cfg.peak_db_above_median || v < rms_db[i - 1] || v < rms_db[i + 1] {
            continue;
        }
        match out.last_mut() {
            Some(last) if i - last.0 < gap => {
                if v > last.1 {
                    *last = (i, v);
                }
            }
            _ => out.push((i, v)),
        }
    }
    out.into_iter().map(|(i, _)| i as f64 * cfg.hop_s).collect()
}
