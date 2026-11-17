//! `round-events`: model input per 10 Hz step and event spans from its probabilities
//! (Spec 0004d AC-3, clinch, referee break and referee pause learned instead of rules).
//!
//! Mirrors `boxinggpt_ml.train.round_events` and `boxinggpt_ml.data.third_person`.

use crate::strike_features::N_FEAT;

/// Event kinds in the order of the model output.
pub const EVENTS: [&str; 3] = ["clinch", "referee_break", "referee_pause"];
/// Values of the third person between the fighters.
pub const N_THIRD: usize = 6;
/// Values per model step: features of both fighters, live flag, third person.
pub const WIDTH: usize = 2 * N_FEAT + 1 + N_THIRD;
/// Search radius around the fighters' midpoint in mean fighter box heights.
const NEAR: f64 = 2.5;

/// The person nearest to the midpoint between the fighters among `others` (every other person
/// box of the frame), all boxes `x, y, w, h` in pixels: present, along (0 at fighter A, 1 at B),
/// distance from the line between the fighters, size, distance from the midpoint (lengths in mean
/// fighter box heights) and the number of people that close divided by 3. All 0 when a fighter is
/// missing or nobody is close.
pub fn third_person(fighters: [Option<[f32; 4]>; 2], others: &[[f32; 4]]) -> [f32; N_THIRD] {
    let mut out = [0.0f32; N_THIRD];
    let (Some(a), Some(b)) = (fighters[0], fighters[1]) else {
        return out;
    };
    if others.is_empty() {
        return out;
    }
    let centre = |x: &[f32; 4]| {
        (
            f64::from(x[0]) + f64::from(x[2]) / 2.0,
            f64::from(x[1]) + f64::from(x[3]) / 2.0,
        )
    };
    let (ca, cb) = (centre(&a), centre(&b));
    let h = (f64::from(a[3]) + f64::from(b[3])) / 2.0;
    if h <= 0.0 {
        return out;
    }
    let m = ((ca.0 + cb.0) / 2.0, (ca.1 + cb.1) / 2.0);
    let dist: Vec<f64> = others
        .iter()
        .map(|o| {
            let c = centre(o);
            (c.0 - m.0).hypot(c.1 - m.1) / h
        })
        .collect();
    let mut k = 0;
    for (i, d) in dist.iter().enumerate() {
        if *d < dist[k] {
            k = i;
        }
    }
    if dist[k] > NEAR {
        return out;
    }
    let v = (cb.0 - ca.0, cb.1 - ca.1);
    let length = v.0.hypot(v.1).max(1e-3);
    let c = centre(&others[k]);
    let d = (c.0 - ca.0, c.1 - ca.1);
    out[0] = 1.0;
    out[1] = ((d.0 * v.0 + d.1 * v.1) / (length * length)).clamp(-1.0, 2.0) as f32;
    out[2] = ((v.0 * d.1 - v.1 * d.0).abs() / (length * h)).min(3.0) as f32;
    out[3] = (f64::from(others[k][3]) / h).min(2.0) as f32;
    out[4] = dist[k] as f32;
    out[5] = (dist.iter().filter(|d| **d <= NEAR).count().min(3) as f64 / 3.0) as f32;
    out
}

/// Post-processing of one event: probability threshold, shortest span and longest gap closed (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Post {
    pub threshold: f32,
    pub min_s: f64,
    pub gap_s: f64,
}

/// Spans `(start, end)` of one event from its probabilities at times `t`: median over 5 steps
/// (edges repeated), threshold, gaps up to `gap_s` closed, spans shorter than `min_s` dropped.
pub fn spans(prob: &[f32], t: &[f64], post: &Post) -> Vec<(f64, f64)> {
    let n = prob.len().min(t.len());
    let on: Vec<bool> = (0..n)
        .map(|i| {
            let mut w = [0.0f32; 5];
            for (j, x) in w.iter_mut().enumerate() {
                *x = prob[(i + j).saturating_sub(2).min(n - 1)];
            }
            w.sort_by(f32::total_cmp);
            w[2] >= post.threshold
        })
        .collect();
    let mut out: Vec<(f64, f64)> = Vec::new();
    let mut i = 0;
    while i < n {
        if !on[i] {
            i += 1;
            continue;
        }
        let mut j = i;
        while j + 1 < n && on[j + 1] {
            j += 1;
        }
        let (a, b) = (t[i], t[j]);
        match out.last_mut() {
            Some(last) if a - last.1 <= post.gap_s => last.1 = b,
            _ => out.push((a, b)),
        }
        i = j + 1;
    }
    out.retain(|(a, b)| b - a >= post.min_s - 1e-6);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const POST: Post = Post {
        threshold: 0.5,
        min_s: 0.3,
        gap_s: 0.3,
    };

    fn times(n: usize) -> Vec<f64> {
        (0..n).map(|i| i as f64 * 0.1).collect()
    }

    #[test]
    fn median_removes_single_spikes_and_keeps_runs() {
        let mut p = vec![0.0f32; 30];
        p[3] = 0.9;
        for x in &mut p[10..16] {
            *x = 0.8;
        }
        assert_eq!(spans(&p, &times(30), &POST), vec![(1.0, 1.5)]);
    }

    #[test]
    fn close_gaps_and_drop_short_spans() {
        let mut p = vec![0.0f32; 40];
        for i in (5..10).chain(14..19).chain(30..33) {
            p[i] = 0.9;
        }
        // Runs 0.5..0.9 and 1.4..1.8 s; 3.0..3.2 s is shorter than 0.3 s.
        let t = times(40);
        assert_eq!(spans(&p, &t, &POST).len(), 2);
        let wide = Post { gap_s: 0.6, ..POST };
        let s = spans(&p, &t, &wide);
        assert_eq!(s.len(), 1);
        assert!((s[0].0 - 0.5).abs() < 1e-9 && (s[0].1 - 1.8).abs() < 1e-9);
    }

    #[test]
    fn third_person_between_the_fighters() {
        let a = [0.0, 0.0, 100.0, 200.0];
        let b = [400.0, 0.0, 100.0, 200.0];
        let referee = [200.0, 0.0, 100.0, 200.0];
        let far = [5000.0, 0.0, 100.0, 200.0];
        let v = third_person([Some(a), Some(b)], &[far, referee]);
        assert_eq!(v[0], 1.0);
        assert!((v[1] - 0.5).abs() < 1e-6);
        assert!(v[2].abs() < 1e-6 && (v[3] - 1.0).abs() < 1e-6 && v[4].abs() < 1e-6);
        assert!((v[5] - 1.0 / 3.0).abs() < 1e-6);
        assert_eq!(third_person([Some(a), None], &[referee]), [0.0; N_THIRD]);
        assert_eq!(third_person([Some(a), Some(b)], &[far]), [0.0; N_THIRD]);
    }
}
