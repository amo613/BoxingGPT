//! `rounds` (first slice): per second state from the fighters, rounds built
//! by the domain rule; `corners` from the colour shares of the groups.

use domain::keypoints::kp;
use domain::pose::dist;
use domain::rounds::{RoundSeg, SecondObs, SecondState, build_rounds, classify_seconds};
use serde::{Deserialize, Serialize};

use crate::config::AnalysisConfig;
use crate::data::{DetectData, FramesData, PoseData, TrackData};
use crate::groups_stage::GroupsResult;

fn median(mut v: Vec<f32>) -> Option<f32> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f32::total_cmp);
    Some(v[v.len() / 2])
}

/// Observations and states per second, plus the rounds.
pub struct RoundsResult {
    pub t0: f64,
    pub obs: Vec<SecondObs>,
    pub states: Vec<SecondState>,
    pub rounds: Vec<RoundSeg>,
}

/// Run the stage.
#[allow(clippy::too_many_arguments)]
pub fn run(
    frames: &FramesData,
    det: &DetectData,
    pose: &PoseData,
    tr: &TrackData,
    gr: &GroupsResult,
    live: &[bool],
    cfg: &AnalysisConfig,
    gongs: &[f64],
    round_length_s: Option<f64>,
) -> RoundsResult {
    let pr = cfg.pose.rules();
    let n = frames.index.len();
    let t0 = frames.t.first().copied().unwrap_or(0.0).floor();
    let secs = frames.t.last().map_or(0, |t| (t - t0).floor() as usize + 1);
    let (cx, cy) = (frames.width as f32 / 2.0, frames.height as f32 / 2.0);
    let pose_of = pose.of_det(det.bbox.len());
    let mut both = vec![0usize; secs];
    let mut total = vec![0usize; secs];
    let mut off = vec![0usize; secs];
    let mut dists: Vec<Vec<f32>> = vec![Vec::new(); secs];
    let mut speeds: Vec<[Vec<f32>; 2]> = vec![[Vec::new(), Vec::new()]; secs];
    let mut sitting: Vec<Vec<bool>> = vec![Vec::new(); secs];
    let mut extra: Vec<Vec<f32>> = vec![Vec::new(); secs];
    for f in 0..n {
        let s = ((frames.t[f] - t0).floor() as usize).min(secs - 1);
        total[s] += 1;
        if !live[f] {
            off[s] += 1;
        }
        let fp = gr.fighter_pose[f];
        let poses: Vec<Option<&domain::pose::Pose>> = fp
            .iter()
            .map(|p| (*p >= 0).then(|| &tr.smooth[*p as usize]))
            .collect();
        if let (Some(a), Some(b)) = (poses[0], poses[1]) {
            both[s] += 1;
            if let (Some(ca), Some(cb)) = (pr.centre(a), pr.centre(b)) {
                let torso = [pr.torso_length(a), pr.torso_length(b)];
                let tl: Vec<f32> = torso.iter().flatten().copied().collect();
                if !tl.is_empty() {
                    dists[s].push(dist(ca, cb) / (tl.iter().sum::<f32>() / tl.len() as f32));
                }
            }
        }
        for g in 0..2 {
            let Some(p) = poses[g] else { continue };
            let Some(t) = pr.torso_length(p) else {
                continue;
            };
            if let (Some(hip), Some(lk), Some(rk)) = (
                pr.hip_mid(p),
                pr.point(p, kp::L_KNEE),
                pr.point(p, kp::R_KNEE),
            ) {
                let knee_y = (lk.1 + rk.1) / 2.0;
                sitting[s].push(hip.1 >= knee_y - cfg.rounds.sitting_margin_torso * t);
            }
            if f > 0 && gr.fighter_pose[f - 1][g] >= 0 {
                let prev = &tr.smooth[gr.fighter_pose[f - 1][g] as usize];
                if let (Some(c1), Some(c0)) = (pr.centre(p), pr.centre(prev)) {
                    let cam = pose.cam[f];
                    let pred = (
                        cx + cam.scale * (c0.0 - cx) + cam.dx,
                        cy + cam.scale * (c0.1 - cy) + cam.dy,
                    );
                    let dt = (frames.t[f] - frames.t[f - 1]) as f32;
                    if dt > 0.0 {
                        speeds[s][g].push(dist(c1, pred) / dt / t);
                    }
                }
            }
        }
        // Additional people at fighter size near the fighters.
        let fh: Vec<f32> = gr.fighter_det[f]
            .iter()
            .filter(|d| **d >= 0)
            .map(|d| det.bbox[*d as usize][3])
            .collect();
        if !fh.is_empty() {
            let mean_h = fh.iter().sum::<f32>() / fh.len() as f32;
            let xs: Vec<f32> = gr.fighter_det[f]
                .iter()
                .filter(|d| **d >= 0)
                .map(|d| det.bbox[*d as usize][0] + det.bbox[*d as usize][2] / 2.0)
                .collect();
            let (x0, x1) = (
                xs.iter().copied().fold(f32::MAX, f32::min) - mean_h,
                xs.iter().copied().fold(f32::MIN, f32::max) + mean_h,
            );
            let count = det
                .frame(f)
                .filter(|&d| {
                    gr.role[d] == 0
                        && pose_of[d] >= 0
                        && tr.usable[pose_of[d] as usize]
                        && det.bbox[d][3] >= 0.7 * mean_h
                        && (x0..=x1).contains(&(det.bbox[d][0] + det.bbox[d][2] / 2.0))
                })
                .count();
            extra[s].push(count as f32);
        }
    }
    let obs: Vec<SecondObs> = (0..secs)
        .map(|s| SecondObs {
            both_visible: total[s] > 0 && both[s] * 2 >= total[s],
            distance_torso: median(dists[s].clone()),
            max_speed_torso: [median(speeds[s][0].clone()), median(speeds[s][1].clone())]
                .into_iter()
                .flatten()
                .reduce(f32::max),
            sitting: !sitting[s].is_empty()
                && sitting[s].iter().filter(|b| **b).count() * 2 > sitting[s].len(),
            extra_persons: median(extra[s].clone()).unwrap_or(0.0).round() as usize,
            off_ring_share: if total[s] > 0 {
                off[s] as f32 / total[s] as f32
            } else {
                1.0
            },
        })
        .collect();
    let states = classify_seconds(&obs, &cfg.rounds);
    let rounds = build_rounds(&states, t0, gongs, round_length_s, &cfg.rounds);
    RoundsResult {
        t0,
        obs,
        states,
        rounds,
    }
}

/// Corner assignment of the groups.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Corners {
    pub method: String,
    pub confidence: f64,
    /// Corner of group A (`red`, `blue`), `None` when unknown.
    pub a_corner: Option<String>,
    pub r: [f64; 2],
    pub corners_confirmed: bool,
    pub needs_corner_confirmation: bool,
}

/// `gear_color`: red minus blue share per group; different signs decide.
pub fn corners(gr: &GroupsResult, override_a: Option<String>) -> Corners {
    let r = [
        gr.colour[0][0] - gr.colour[0][1],
        gr.colour[1][0] - gr.colour[1][1],
    ];
    if let Some(a) = override_a {
        return Corners {
            method: "override".into(),
            confidence: 1.0,
            a_corner: Some(a),
            r,
            corners_confirmed: true,
            needs_corner_confirmation: false,
        };
    }
    if r[0] * r[1] < 0.0 {
        let a_red = r[0] > r[1];
        Corners {
            method: "gear_color".into(),
            confidence: ((r[0] - r[1]).abs() / 0.5).min(1.0),
            a_corner: Some(if a_red { "red" } else { "blue" }.into()),
            r,
            corners_confirmed: false,
            needs_corner_confirmation: true,
        }
    } else {
        Corners {
            method: "lineup".into(),
            confidence: 0.0,
            a_corner: None,
            r,
            corners_confirmed: false,
            needs_corner_confirmation: true,
        }
    }
}
