//! Input features of `strike-spotter` v1; must equal
//! `boxinggpt_ml.data.strike_features` (parity test against a Python fixture).
//!
//! Per 30 Hz step and fighter, 60 values: 17 COCO points relative to the own
//! hip centre divided by the torso length (without hips: shoulder centre and
//! shoulder width), 17 masks, speeds of both wrists, vector to the opponent's
//! hip centre, distances of both wrists to the opponent's head, opponent mask.

use crate::keypoints::{NUM_COCO, kp};
use crate::pose::Pose;

/// Features per fighter and step.
pub const N_FEAT: usize = 60;
/// Window length in 30 Hz steps (2 s).
pub const WINDOW: usize = 60;
/// Steps after the evaluated step inside a window (0.5 s).
pub const LOOKAHEAD: usize = 15;
/// Rate of the temporal models.
pub const RATE_HZ: f64 = 30.0;
const CLIP: f32 = 12.0;
const MIN_SCORE: f32 = 0.3;

/// Keypoints of both fighters on the 30 Hz grid.
#[derive(Clone, Debug, Default)]
pub struct Seq30 {
    pub t: Vec<f64>,
    /// `[step][fighter][point] = (x, y)`, 0 when missing.
    pub xy: Vec<[[[f32; 2]; NUM_COCO]; 2]>,
    pub mask: Vec<[[bool; NUM_COCO]; 2]>,
}

/// Resample per frame poses (`None` when the fighter is missing) to 30 Hz with
/// linear interpolation between a frame and the next one.
pub fn resample(t: &[f64], poses: &[[Option<Pose>; 2]], t_start: f64, t_end: f64) -> Seq30 {
    let mut out = Seq30::default();
    if t.is_empty() {
        return out;
    }
    let step = 1.0 / RATE_HZ;
    let n = ((t_end - t_start) / step).ceil().max(0.0) as usize;
    for k in 0..n {
        let g_t = t_start + k as f64 * step;
        let idx = t
            .partition_point(|&x| x <= g_t)
            .saturating_sub(1)
            .min(t.len() - 1);
        let nxt = (idx + 1).min(t.len() - 1);
        let span = (t[nxt] - t[idx]).max(1e-9);
        let w = ((g_t - t[idx]) / span).clamp(0.0, 1.0) as f32;
        let mut xy = [[[0.0f32; 2]; NUM_COCO]; 2];
        let mut mask = [[false; NUM_COCO]; 2];
        for g in 0..2 {
            for p in 0..NUM_COCO {
                let a = poses[idx][g]
                    .map(|po| po[p])
                    .filter(|k| k.score >= MIN_SCORE);
                let b = poses[nxt][g]
                    .map(|po| po[p])
                    .filter(|k| k.score >= MIN_SCORE);
                match (a, b) {
                    (Some(a), Some(b)) => {
                        xy[g][p] = [a.x + (b.x - a.x) * w, a.y + (b.y - a.y) * w];
                        mask[g][p] = true;
                    }
                    (Some(a), None) => {
                        xy[g][p] = [a.x, a.y];
                        mask[g][p] = true;
                    }
                    _ => {}
                }
            }
        }
        out.t.push(g_t);
        out.xy.push(xy);
        out.mask.push(mask);
    }
    out
}

fn mid(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

fn norm(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// Origin, scale and validity of the body frame of one fighter at one step.
fn body_frame(xy: &[[f32; 2]; NUM_COCO], m: &[bool; NUM_COCO]) -> ([f32; 2], f32, bool) {
    let hips = m[kp::L_HIP] && m[kp::R_HIP];
    let sh = m[kp::L_SHOULDER] && m[kp::R_SHOULDER];
    let hip_mid = mid(xy[kp::L_HIP], xy[kp::R_HIP]);
    let sh_mid = mid(xy[kp::L_SHOULDER], xy[kp::R_SHOULDER]);
    let torso = norm(sh_mid, hip_mid);
    let sh_w = norm(xy[kp::L_SHOULDER], xy[kp::R_SHOULDER]);
    if hips && sh && torso > 1.0 {
        (hip_mid, torso, true)
    } else if sh && sh_w > 1.0 {
        (sh_mid, sh_w, true)
    } else {
        (sh_mid, 1.0, false)
    }
}

fn head(xy: &[[f32; 2]; NUM_COCO], m: &[bool; NUM_COCO]) -> Option<[f32; 2]> {
    if m[kp::NOSE] {
        Some(xy[kp::NOSE])
    } else if m[kp::L_EYE] && m[kp::R_EYE] {
        Some(mid(xy[kp::L_EYE], xy[kp::R_EYE]))
    } else {
        None
    }
}

/// Features `[step][fighter][60]` of a sequence.
pub fn features(seq: &Seq30) -> Vec<[[f32; N_FEAT]; 2]> {
    let n = seq.t.len();
    let frames: Vec<[([f32; 2], f32, bool); 2]> = (0..n)
        .map(|i| [0, 1].map(|g| body_frame(&seq.xy[i][g], &seq.mask[i][g])))
        .collect();
    let mut out = vec![[[0.0f32; N_FEAT]; 2]; n];
    let rel = |i: usize, g: usize, p: usize| -> [f32; 2] {
        let (o, s, _) = frames[i][g];
        [
            (seq.xy[i][g][p][0] - o[0]) / s,
            (seq.xy[i][g][p][1] - o[1]) / s,
        ]
    };
    for i in 0..n {
        for g in 0..2 {
            let o = 1 - g;
            let (origin, scale, ok) = frames[i][g];
            if !ok {
                continue;
            }
            let f = &mut out[i][g];
            let m = |p: usize| seq.mask[i][g][p];
            for p in 0..NUM_COCO {
                if m(p) {
                    let r = rel(i, g, p);
                    f[2 * p] = r[0];
                    f[2 * p + 1] = r[1];
                    f[34 + p] = 1.0;
                }
            }
            for (j, w) in [kp::L_WRIST, kp::R_WRIST].into_iter().enumerate() {
                if i > 0 && m(w) && seq.mask[i - 1][g][w] && frames[i - 1][g].2 {
                    let (a, b) = (rel(i, g, w), rel(i - 1, g, w));
                    f[51 + 2 * j] = (a[0] - b[0]) * RATE_HZ as f32;
                    f[52 + 2 * j] = (a[1] - b[1]) * RATE_HZ as f32;
                }
            }
            let (o_origin, _, o_ok) = frames[i][o];
            if o_ok {
                f[55] = (o_origin[0] - origin[0]) / scale;
                f[56] = (o_origin[1] - origin[1]) / scale;
            }
            if let Some(hd) = head(&seq.xy[i][o], &seq.mask[i][o]) {
                for (j, w) in [kp::L_WRIST, kp::R_WRIST].into_iter().enumerate() {
                    if m(w) {
                        f[57 + j] = norm(seq.xy[i][g][w], hd) / scale;
                    }
                }
            }
            f[59] = if o_ok { 1.0 } else { 0.0 };
            for v in f.iter_mut() {
                *v = v.clamp(-CLIP, CLIP);
            }
        }
    }
    out
}

/// Window `[60][2][60]` (flattened) whose evaluated step `i` lies 0.5 s before its end.
pub fn window_at(feat: &[[[f32; N_FEAT]; 2]], i: usize) -> Vec<f32> {
    let mut w = vec![0.0f32; WINDOW * 2 * N_FEAT];
    let end = i as i64 + LOOKAHEAD as i64 + 1;
    let start = end - WINDOW as i64;
    for (k, s) in (start..end).enumerate() {
        if s >= 0 && (s as usize) < feat.len() {
            for (g, f) in feat[s as usize].iter().enumerate() {
                let o = (k * 2 + g) * N_FEAT;
                w[o..o + N_FEAT].copy_from_slice(f);
            }
        }
    }
    w
}

/// Values per step of the `strike-attributes` input: striker, opponent, one hot hand.
pub const ATTR_WIDTH: usize = 2 * N_FEAT + 2;

/// Input `[before + after + 1][ATTR_WIDTH]` (flattened) of `strike-attributes` for the
/// strike of fighter `g` with `hand` (0 left, 1 right) that starts at step `i`: per step
/// from `i - before` to `i + after` the striker's features, the opponent's features and
/// the one hot hand. Like in training the window is moved inside the sequence when the
/// start lies closer than `before` or `after` to an end; steps beyond a too short
/// sequence stay zero.
pub fn attribute_window(
    feat: &[[[f32; N_FEAT]; 2]],
    i: usize,
    g: usize,
    hand: usize,
    before: usize,
    after: usize,
) -> Vec<f32> {
    let steps = before + after + 1;
    let mut w = vec![0.0f32; steps * ATTR_WIDTH];
    let centre = if feat.len() >= steps {
        i.clamp(before, feat.len() - after - 1)
    } else {
        i
    };
    for k in 0..steps {
        let s = centre as i64 - before as i64 + k as i64;
        let o = k * ATTR_WIDTH;
        if s >= 0 && (s as usize) < feat.len() {
            let f = &feat[s as usize];
            w[o..o + N_FEAT].copy_from_slice(&f[g]);
            w[o + N_FEAT..o + 2 * N_FEAT].copy_from_slice(&f[1 - g]);
        }
        w[o + 2 * N_FEAT + hand.min(1)] = 1.0;
    }
    w
}

/// The two extra inputs of `strike-attributes` with `params.lead`: whether the punching hand
/// (0 left, 1 right) is the lead hand for `stance` (0 orthodox: the left leads, 1 southpaw),
/// and whether the stance is known (-1 unknown). Both stay when a punch is mirrored.
pub fn lead_flags(stance: i8, hand: usize) -> [f32; 2] {
    if stance < 0 {
        return [0.0, 0.0];
    }
    let lead = usize::from(stance != 0);
    [if hand == lead { 1.0 } else { 0.0 }, 1.0]
}

/// `window` (steps of `width` values) with `extra` appended to every step.
pub fn with_extra(window: &[f32], width: usize, extra: &[f32]) -> Vec<f32> {
    let mut out = Vec::with_capacity(window.len() / width.max(1) * (width + extra.len()));
    for step in window.chunks_exact(width) {
        out.extend_from_slice(step);
        out.extend_from_slice(extra);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndarray::{Array3, Array4};

    #[test]
    fn lead_flags_follow_the_stance() {
        assert_eq!(lead_flags(0, 0), [1.0, 1.0]); // orthodox, left hand leads
        assert_eq!(lead_flags(0, 1), [0.0, 1.0]);
        assert_eq!(lead_flags(1, 1), [1.0, 1.0]); // southpaw, right hand leads
        assert_eq!(lead_flags(-1, 0), [0.0, 0.0]);
        let w = with_extra(&[1.0, 2.0, 3.0, 4.0], 2, &[9.0, 8.0]);
        assert_eq!(w, vec![1.0, 2.0, 9.0, 8.0, 3.0, 4.0, 9.0, 8.0]);
    }

    #[test]
    fn attribute_window_puts_striker_first_and_stays_inside() {
        // Step s, fighter g: every feature is 10 s + g.
        let feat: Vec<[[f32; N_FEAT]; 2]> = (0..40)
            .map(|s| [0, 1].map(|g| [(10 * s + g) as f32; N_FEAT]))
            .collect();
        let w = attribute_window(&feat, 20, 1, 0, 9, 18);
        assert_eq!(w.len(), 28 * ATTR_WIDTH);
        // First step is 11: striker B (111) before opponent A (110), then the left hand.
        assert_eq!(w[0], 111.0);
        assert_eq!(w[N_FEAT], 110.0);
        assert_eq!((w[2 * N_FEAT], w[2 * N_FEAT + 1]), (1.0, 0.0));
        // A start at step 2 is moved to step 9, so the window begins at the first step.
        let w = attribute_window(&feat, 2, 0, 1, 9, 18);
        assert_eq!(w[0], 0.0);
        assert_eq!(w[ATTR_WIDTH], 10.0);
        assert_eq!(w[ATTR_WIDTH - 1], 1.0);
        // Near the end the window ends on the last step.
        let w = attribute_window(&feat, 39, 0, 0, 9, 18);
        assert_eq!(w[27 * ATTR_WIDTH], 390.0);
    }
    use ndarray_npy::NpzReader;

    #[test]
    fn matches_python_features() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/strike_features.npz");
        let mut npz = NpzReader::new(std::fs::File::open(path).unwrap()).unwrap();
        let xy: Array4<f32> = npz.by_name("xy").unwrap();
        let mask: Array3<u8> = npz.by_name("mask").unwrap();
        let want: Array3<f32> = npz.by_name("feat").unwrap();
        let n = xy.shape()[0];
        let mut seq = Seq30::default();
        for i in 0..n {
            let mut x = [[[0.0f32; 2]; NUM_COCO]; 2];
            let mut m = [[false; NUM_COCO]; 2];
            for g in 0..2 {
                for p in 0..NUM_COCO {
                    x[g][p] = [xy[[i, g, p, 0]], xy[[i, g, p, 1]]];
                    m[g][p] = mask[[i, g, p]] == 1;
                }
            }
            seq.t.push(i as f64 / RATE_HZ);
            seq.xy.push(x);
            seq.mask.push(m);
        }
        let got = features(&seq);
        let mut worst = 0.0f32;
        for i in 0..n {
            for g in 0..2 {
                for k in 0..N_FEAT {
                    worst = worst.max((got[i][g][k] - want[[i, g, k]]).abs());
                }
            }
        }
        assert!(worst < 1e-4, "largest difference {worst}");
    }

    #[test]
    fn window_puts_evaluated_step_before_lookahead() {
        let mut feat = vec![[[0.0f32; N_FEAT]; 2]; 100];
        feat[50][0][0] = 7.0;
        let w = window_at(&feat, 50);
        assert_eq!(w[(WINDOW - LOOKAHEAD - 1) * 2 * N_FEAT], 7.0);
    }
}
