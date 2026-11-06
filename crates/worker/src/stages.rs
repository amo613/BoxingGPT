//! CPU stages after the frame pass: `shots` (cuts), `track` (ids and
//! smoothing), `segments` (rule until segment-classifier v1).

use std::collections::HashMap;

use domain::appearance::{Hist, bhattacharyya};
use domain::filter::OneEuro;
use domain::keypoints::NUM_KEYPOINTS;
use domain::pose::Pose;
use serde::{Deserialize, Serialize};
use vision::detect::Detection;
use vision::track::Tracker;

use crate::config::AnalysisConfig;
use crate::data::{DetectData, FramesData, PoseData, ShotsData, TrackData};

/// Cuts from the per frame probabilities: a rising edge over the threshold,
/// unless the colours before and 0.3 s after barely differ (a flash).
pub fn cuts(prob: &[f32], hist: &[Hist], fps: f64, cfg: &AnalysisConfig) -> ShotsData {
    let n = prob.len();
    let ahead = (cfg.shots.flash_check_s * fps).round().max(1.0) as usize;
    let mut cut = vec![false; n];
    for f in 1..n {
        if prob[f] >= cfg.shots.threshold && prob[f - 1] < cfg.shots.threshold {
            let after = (f + ahead).min(n - 1);
            let flash = bhattacharyya(&hist[f - 1], &hist[after]) < cfg.shots.flash_max_distance;
            cut[f] = !flash;
        }
    }
    ShotsData {
        prob: prob.to_vec(),
        cut,
    }
}

/// Track ids per detection (reset at cuts, split on appearance changes) and
/// smoothed poses per track.
pub fn track(
    frames: &FramesData,
    det: &DetectData,
    pose: &PoseData,
    shots: &ShotsData,
    cfg: &AnalysisConfig,
) -> TrackData {
    let mut tracker = Tracker::new(cfg.track.clone(), frames.fps);
    let pose_of = pose.of_det(det.bbox.len());
    let mut det_track = vec![-1i64; det.bbox.len()];
    for f in 0..det.frames() {
        if shots.cut[f] {
            tracker.reset();
        }
        let r = det.frame(f);
        let dets: Vec<Detection> = r
            .clone()
            .map(|i| Detection {
                bbox: det.bbox[i],
                score: det.score[i],
            })
            .collect();
        let ids = tracker.update(&dets);
        for (k, id) in ids.into_iter().enumerate() {
            let d = r.start + k;
            let Some(mut id) = id else { continue };
            if pose_of[d] >= 0 {
                id = tracker.observe(id, &pose.app[pose_of[d] as usize]);
            }
            det_track[d] = id as i64;
        }
    }
    // Smoothing per track and keypoint, coordinates in frame heights.
    let pr = cfg.pose.rules();
    let h = frames.height as f32;
    let mut filters: HashMap<i64, Vec<[OneEuro; 2]>> = HashMap::new();
    let mut smooth: Vec<Pose> = pose.kpt.clone();
    let mut usable = vec![false; pose.kpt.len()];
    let mut frame_of_det = vec![0usize; det.bbox.len()];
    for f in 0..det.frames() {
        for d in det.frame(f) {
            frame_of_det[d] = f;
        }
    }
    for (p, d) in pose.det.iter().enumerate() {
        let tid = det_track[*d as usize];
        let t = frames.t[frame_of_det[*d as usize]];
        usable[p] = pr.usable(&pose.kpt[p]);
        if tid < 0 {
            continue;
        }
        let fl = filters.entry(tid).or_insert_with(|| {
            (0..NUM_KEYPOINTS)
                .map(|_| {
                    [
                        OneEuro::new(cfg.pose.one_euro),
                        OneEuro::new(cfg.pose.one_euro),
                    ]
                })
                .collect()
        });
        for k in 0..NUM_KEYPOINTS {
            let kp = pose.kpt[p][k];
            if kp.score < pr.min_keypoint_score {
                continue;
            }
            let [fx, fy] = &mut fl[k];
            if fx
                .last_time()
                .is_some_and(|lt| t - lt > cfg.pose.gap_reset_s)
            {
                fx.reset();
                fy.reset();
            }
            smooth[p][k].x = fx.filter(t, kp.x / h) * h;
            smooth[p][k].y = fy.filter(t, kp.y / h) * h;
        }
    }
    TrackData {
        det_track,
        smooth,
        usable,
    }
}

/// A segment of the video with its kind.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Segment {
    pub start_frame: usize,
    /// Exclusive.
    pub end_frame: usize,
    pub start_s: f64,
    pub end_s: f64,
    pub kind: String,
    pub confidence: f32,
    pub source: String,
}

/// Segments per shot: `live_ring` when most frames show two usable poses at fighter size.
pub fn segments(
    frames: &FramesData,
    det: &DetectData,
    pose: &PoseData,
    tr: &TrackData,
    shots: &ShotsData,
    cfg: &AnalysisConfig,
) -> Vec<Segment> {
    let n = frames.index.len();
    let pose_of = pose.of_det(det.bbox.len());
    let h = frames.height as f32;
    let mut out = Vec::new();
    let mut start = 0usize;
    let dt = 1.0 / frames.fps;
    for f in 1..=n {
        if f < n && !shots.cut[f] {
            continue;
        }
        let mut good = 0usize;
        for g in start..f {
            let count = det
                .frame(g)
                .filter(|&d| {
                    let bh = det.bbox[d][3] / h;
                    pose_of[d] >= 0
                        && tr.usable[pose_of[d] as usize]
                        && bh >= cfg.segments.min_box_height
                        && bh <= cfg.segments.max_box_height
                })
                .count();
            if count >= 2 {
                good += 1;
            }
        }
        let share = good as f32 / (f - start).max(1) as f32;
        let long = (f - start) as f64 * dt >= cfg.segments.min_shot_s;
        let live = long && share >= cfg.segments.min_live_share;
        out.push(Segment {
            start_frame: start,
            end_frame: f,
            start_s: frames.t[start],
            end_s: if f < n {
                frames.t[f]
            } else {
                frames.t[n - 1] + dt
            },
            kind: if live {
                "live_ring".into()
            } else {
                "other".into()
            },
            confidence: if live { share } else { 1.0 - share },
            source: "rule_v0".into(),
        });
        start = f;
    }
    out
}

/// `live_ring` flag per frame.
pub fn live_mask(n: usize, segs: &[Segment]) -> Vec<bool> {
    let mut m = vec![false; n];
    for s in segs.iter().filter(|s| s.kind == "live_ring") {
        m[s.start_frame..s.end_frame]
            .iter_mut()
            .for_each(|v| *v = true);
    }
    m
}
