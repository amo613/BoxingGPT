//! `groups`: roles (fighter, referee, other), fighter groups A and B per
//! frame, stance per group, checks, and the fighter export for the workbench.

use std::collections::{HashMap, VecDeque};
use std::path::Path;

use anyhow::{Result, bail};
use domain::appearance::{Appearance, Centroid, HUE_BINS, SAT_BINS, distance};
use domain::events::{Group, Stance};
use domain::groups::{FighterObs, GroupTracker, StanceTracker, box_parts, stance_vote};
use domain::keypoints::kp;
use domain::pose::{Pose, dist};
use ndarray::{Array1, Array2, Array4};
use serde_json::{Value, json};

use crate::config::AnalysisConfig;
use crate::data::{DetectData, FramesData, PoseData, TrackData, npz_create};

/// Result of the stage.
pub struct GroupsResult {
    /// Per detection: -1 unknown, 0 other, 1 fighter, 2 referee.
    pub role: Vec<i8>,
    /// Per detection: -1 none, 0 A, 1 B.
    pub group: Vec<i8>,
    /// Per frame: pose index of A and B (-1 none).
    pub fighter_pose: Vec<[i32; 2]>,
    /// Per frame: detection index of A and B (-1 none).
    pub fighter_det: Vec<[i32; 2]>,
    /// Per frame: -1 unknown, 0 orthodox, 1 southpaw.
    pub stance: Vec<[i8; 2]>,
    pub warnings: Vec<String>,
    /// Red and blue colour shares of gloves and upper body per group.
    pub colour: [[f64; 2]; 2],
    pub info: Value,
}

struct Person {
    det: usize,
    pose: usize,
    track: i64,
    centre: (f32, f32),
}

fn hue_share(h: &[f32], bins: &[usize]) -> f64 {
    let mut s = 0.0;
    for row in 1..SAT_BINS {
        for b in bins {
            s += h[row * HUE_BINS + b] as f64;
        }
    }
    s
}

/// Run the stage.
pub fn run(
    frames: &FramesData,
    det: &DetectData,
    pose: &PoseData,
    tr: &TrackData,
    live: &[bool],
    cfg: &AnalysisConfig,
) -> Result<GroupsResult> {
    let pr = cfg.pose.rules();
    let n = frames.index.len();
    let pose_of = pose.of_det(det.bbox.len());
    let rr = &cfg.groups.roles;
    let mut role = vec![-1i8; det.bbox.len()];
    let mut persons: Vec<Vec<Person>> = Vec::with_capacity(n);
    for f in 0..n {
        let mut v = Vec::new();
        if live[f] {
            for d in det.frame(f) {
                let p = pose_of[d];
                if p < 0 || tr.det_track[d] < 0 || !tr.usable[p as usize] {
                    continue;
                }
                let Some(c) = pr.centre(&tr.smooth[p as usize]) else {
                    continue;
                };
                v.push(Person {
                    det: d,
                    pose: p as usize,
                    track: tr.det_track[d],
                    centre: c,
                });
            }
        }
        persons.push(v);
    }
    // Box score per person: the three spec parts (guard, facing, near) averaged
    // over `roles.window_s` plus the share of frames with fast arm movement
    // relative to the own body over `activity_window_s` (0 to 4).
    let gc = &cfg.groups;
    let mut windows: HashMap<i64, VecDeque<(f64, f32)>> = HashMap::new();
    let mut act_windows: HashMap<i64, VecDeque<(f64, f32)>> = HashMap::new();
    let mut last_rel: HashMap<i64, (f64, [(f32, f32); 2])> = HashMap::new();
    let mut score_sum: HashMap<i64, (f64, usize)> = HashMap::new();
    let mut scores: Vec<Vec<(f32, f32)>> = Vec::with_capacity(n);
    for f in 0..n {
        let t = frames.t[f];
        let ps = &persons[f];
        let mut sc = Vec::with_capacity(ps.len());
        for (i, a) in ps.iter().enumerate() {
            let own = &tr.smooth[a.pose];
            let other = ps
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .min_by(|(_, x), (_, y)| {
                    dist(a.centre, x.centre).total_cmp(&dist(a.centre, y.centre))
                })
                .map(|(_, o)| &tr.smooth[o.pose]);
            let parts = box_parts(own, other, rr, &pr);
            let s = parts.iter().filter(|b| **b).count() as f32;
            let w = windows.entry(a.track).or_default();
            w.push_back((t, s));
            while w.front().is_some_and(|(wt, _)| t - wt > rr.window_s) {
                w.pop_front();
            }
            let base = w.iter().map(|(_, s)| s).sum::<f32>() / w.len() as f32;
            // Arm activity relative to the own body.
            let rel = pr.hip_mid(own).zip(pr.torso_length(own)).map(|(h, tl)| {
                [kp::L_WRIST, kp::R_WRIST].map(|k| {
                    pr.point(own, k).map_or((f32::NAN, f32::NAN), |p| {
                        ((p.0 - h.0) / tl, (p.1 - h.1) / tl)
                    })
                })
            });
            let mut active = 0.0;
            if let Some(rel) = rel {
                if let Some((lt, prev)) = last_rel.get(&a.track) {
                    let dt = (t - lt) as f32;
                    if dt > 0.0 && dt < 0.2 {
                        let v = (0..2)
                            .map(|k| dist(rel[k], prev[k]) / dt)
                            .filter(|v| v.is_finite())
                            .fold(0.0, f32::max);
                        active = if v > gc.active_speed_torso { 1.0 } else { 0.0 };
                    }
                }
                last_rel.insert(a.track, (t, rel));
            }
            let aw = act_windows.entry(a.track).or_default();
            aw.push_back((t, active));
            while aw
                .front()
                .is_some_and(|(wt, _)| t - wt > gc.activity_window_s)
            {
                aw.pop_front();
            }
            let act = aw.iter().map(|(_, s)| s).sum::<f32>() / aw.len() as f32;
            let total = base + act;
            let e = score_sum.entry(a.track).or_insert((0.0, 0));
            e.0 += total as f64;
            e.1 += 1;
            sc.push((total, act));
        }
        scores.push(sc);
    }
    // Before the groups exist: the two persons with the highest box score.
    let top2 = |f: usize| -> Vec<usize> {
        let mut idx: Vec<usize> = (0..persons[f].len()).collect();
        idx.sort_by(|a, b| scores[f][*b].0.total_cmp(&scores[f][*a].0));
        idx.into_iter()
            .filter(|i| scores[f][*i].0 >= rr.fighter_min_score)
            .take(2)
            .collect()
    };
    // Initial centroids: the first 2 s chunk in which the two best persons box
    // each other (both active and near) for long enough, confirmed by the same
    // condition in at least `init_confirm_share` of the following `init_confirm_s`.
    let fps = frames.fps;
    let pair_ok = |g: usize| -> bool {
        let t2 = top2(g);
        if t2.len() != 2 || !t2.iter().all(|&i| scores[g][i].1 >= gc.init_min_activity) {
            return false;
        }
        let (a, b) = (&persons[g][t2[0]], &persons[g][t2[1]]);
        let (pa, pb) = (&tr.smooth[a.pose], &tr.smooth[b.pose]);
        pr.torso_length(pa)
            .zip(pr.torso_length(pb))
            .is_some_and(|(x, y)| dist(a.centre, b.centre) < rr.near_distance_max * (x + y) / 2.0)
    };
    let ok: Vec<bool> = (0..n).map(pair_ok).collect();
    let need = (cfg.groups.assign.init_both_visible_s * fps)
        .round()
        .max(1.0) as usize;
    let confirm = (gc.init_confirm_s * fps).round() as usize;
    let mut init: Option<(usize, usize)> = None;
    let mut chunk_start = 0usize;
    while chunk_start < n {
        let chunk_end = (chunk_start..n)
            .find(|&g| frames.t[g] - frames.t[chunk_start] >= 2.0)
            .unwrap_or(n);
        let both = ok[chunk_start..chunk_end].iter().filter(|b| **b).count();
        let after = &ok[chunk_end..(chunk_end + confirm).min(n)];
        let confirmed = after.is_empty()
            || after.iter().filter(|b| **b).count() as f64
                >= gc.init_confirm_share * after.len() as f64;
        if both >= need && confirmed {
            init = Some((chunk_start, chunk_end));
            break;
        }
        chunk_start = chunk_end;
    }
    let Some((c0, c1)) = init else {
        bail!("no_fighters_found: no 1 s with both fighters in the ring view")
    };
    // Per track: appearances, sum of centre x, frame count.
    type Seen<'a> = (Vec<&'a Appearance>, f64, usize);
    let mut per_track: HashMap<i64, Seen> = HashMap::new();
    for g in c0..c1 {
        let t2 = top2(g);
        if ok[g] {
            for &i in &t2 {
                let p = &persons[g][i];
                let e = per_track.entry(p.track).or_insert((Vec::new(), 0.0, 0));
                e.0.push(&pose.app[p.pose]);
                e.1 += p.centre.0 as f64;
                e.2 += 1;
            }
        }
    }
    let mut tracks: Vec<(i64, &Seen)> = per_track.iter().map(|(k, v)| (*k, v)).collect();
    tracks.sort_by(|a, b| b.1.2.cmp(&a.1.2));
    if tracks.len() < 2 {
        bail!("no_fighters_found: fighters not separable in the first chunk");
    }
    let (ta, tb) = (tracks[0], tracks[1]);
    let (left, right) = if ta.1.1 / ta.1.2 as f64 <= tb.1.1 / tb.1.2 as f64 {
        (ta, tb)
    } else {
        (tb, ta)
    };
    let ca = Centroid::mean_of(left.1.0.iter().copied());
    let cb = Centroid::mean_of(right.1.0.iter().copied());
    let mut gt = GroupTracker::new(cfg.groups.assign.clone(), ca, cb);
    let mut warnings = Vec::new();
    let init_ambiguous = gt.ambiguous();
    if init_ambiguous {
        warnings.push("ambiguous_groups".to_string());
    }
    let mut group = vec![-1i8; det.bbox.len()];
    let mut fighter_pose = vec![[-1i32; 2]; n];
    let mut fighter_det = vec![[-1i32; 2]; n];
    let mut stance = vec![[-1i8; 2]; n];
    let mut st = [
        StanceTracker::new(cfg.groups.stance.clone()),
        StanceTracker::new(cfg.groups.stance.clone()),
    ];
    let mut colour = [[0.0f64; 2]; 2];
    let mut colour_n = [0usize; 2];
    let mut heights = Vec::new();
    let mut fighters: Vec<Vec<usize>> = Vec::with_capacity(n);
    for f in 0..n {
        let t = frames.t[f];
        // Fighters of this frame: the best pair (or single person) by distance to
        // the group centroids, preferring high box scores.
        let ps = &persons[f];
        let cost = |i: usize, g: Group| -> Option<f32> {
            let (score, _) = scores[f][i];
            if score < gc.candidate_min_score {
                return None;
            }
            let d = distance(&pose.app[ps[i].pose], &gt.centroids()[g.index()].appearance)?;
            (d <= gc.accept_distance).then_some(d + gc.score_weight * (4.0 - score) / 4.0)
        };
        let mut best: (f32, Vec<usize>) = (f32::MAX, Vec::new());
        for i in 0..ps.len() {
            for j in 0..ps.len() {
                if i == j {
                    continue;
                }
                if let (Some(a), Some(b)) = (cost(i, Group::A), cost(j, Group::B))
                    && a + b < best.0
                {
                    best = (a + b, vec![i, j]);
                }
            }
        }
        if best.1.is_empty() {
            // One fighter: the best single match, at the cost of a missing partner.
            for i in 0..ps.len() {
                for g in [Group::A, Group::B] {
                    if let Some(c) = cost(i, g)
                        && c + gc.accept_distance < best.0
                    {
                        best = (c + gc.accept_distance, vec![i]);
                    }
                }
            }
        }
        fighters.push(best.1);
        let obs: Vec<FighterObs> = fighters[f]
            .iter()
            .map(|&i| FighterObs {
                track: persons[f][i].track as u64,
                appearance: &pose.app[persons[f][i].pose],
            })
            .collect();
        let assigned = gt.assign(t, &obs);
        for (a, &i) in assigned.iter().zip(fighters[f].iter()) {
            let p = &persons[f][i];
            group[p.det] = a.group.index() as i8;
            fighter_pose[f][a.group.index()] = p.pose as i32;
            fighter_det[f][a.group.index()] = p.det as i32;
            heights.push(det.bbox[p.det][3]);
            let app = &pose.app[p.pose];
            for h in [app.gloves.as_ref(), app.torso.as_ref()]
                .into_iter()
                .flatten()
            {
                colour[a.group.index()][0] += hue_share(h, &cfg.corners.red_hue_bins);
                colour[a.group.index()][1] += hue_share(h, &cfg.corners.blue_hue_bins);
                colour_n[a.group.index()] += 1;
            }
        }
        for g in [Group::A, Group::B] {
            let own = fighter_pose[f][g.index()];
            let opp = fighter_pose[f][g.other().index()];
            let vote = if own >= 0 && opp >= 0 {
                stance_vote(&tr.smooth[own as usize], &tr.smooth[opp as usize], &pr)
            } else {
                None
            };
            stance[f][g.index()] = match st[g.index()].update(t, vote) {
                Some(Stance::Orthodox) => 0,
                Some(Stance::Southpaw) => 1,
                None => -1,
            };
        }
    }
    // Referee: low box score and between both fighters at least once per minute of its life.
    let mut between: HashMap<i64, Vec<f64>> = HashMap::new();
    let mut life: HashMap<i64, (f64, f64)> = HashMap::new();
    for f in 0..n {
        let t = frames.t[f];
        let ps = &persons[f];
        for p in ps {
            let e = life.entry(p.track).or_insert((t, t));
            e.1 = t;
        }
        if let [a, b] = fighters[f][..] {
            let (x0, x1) = (
                ps[a].centre.0.min(ps[b].centre.0),
                ps[a].centre.0.max(ps[b].centre.0),
            );
            for (i, p) in ps.iter().enumerate() {
                if i != a && i != b && p.centre.0 > x0 && p.centre.0 < x1 {
                    between.entry(p.track).or_default().push(t);
                }
            }
        }
    }
    let referee = |track: i64| -> bool {
        let Some((sum, cnt)) = score_sum.get(&track) else {
            return false;
        };
        if (*sum / *cnt as f64) as f32 >= rr.referee_max_score {
            return false;
        }
        let Some((t0, t1)) = life.get(&track) else {
            return false;
        };
        let needed = (((t1 - t0) / rr.referee_between_every_s).floor() as usize).max(1);
        let mut windows: Vec<i64> = between
            .get(&track)
            .map(|v| {
                v.iter()
                    .map(|t| ((t - t0) / rr.referee_between_every_s).floor() as i64)
                    .collect()
            })
            .unwrap_or_default();
        windows.dedup();
        windows.len() >= needed
    };
    for f in 0..n {
        for (i, p) in persons[f].iter().enumerate() {
            role[p.det] = if fighters[f].contains(&i) {
                1
            } else if referee(p.track) {
                2
            } else {
                0
            };
        }
    }
    for f in 0..n {
        for (i, p) in persons[f].iter().enumerate() {
            role[p.det] = if fighters[f].contains(&i) {
                1
            } else if referee(p.track) {
                2
            } else {
                0
            };
        }
    }
    for g in 0..2 {
        if colour_n[g] > 0 {
            colour[g][0] /= colour_n[g] as f64;
            colour[g][1] /= colour_n[g] as f64;
        }
    }
    if !init_ambiguous && gt.ambiguous() {
        warnings.push("ambiguous_groups".to_string());
    }
    if gt.multiple_bouts_suspected {
        warnings.push("multiple_bouts_suspected".to_string());
    }
    heights.sort_by(f32::total_cmp);
    let median_h = heights.get(heights.len() / 2).copied().unwrap_or(0.0);
    if median_h < cfg.groups.fighters_small_px {
        warnings.push("fighters_small".to_string());
    }
    let info = json!({
        "init_frames": [c0, c1],
        "init_t": [frames.t[c0], frames.t[c1.min(n - 1)]],
        "init_tracks": {"A": left.0, "B": right.0},
        "median_fighter_height_px": median_h,
        "frames_with_both": fighter_pose.iter().filter(|p| p[0] >= 0 && p[1] >= 0).count(),
        "frames": n,
    });
    Ok(GroupsResult {
        role,
        group,
        fighter_pose,
        fighter_det,
        stance,
        warnings,
        colour,
        info,
    })
}

/// Fighter export for the ML workbench (`fighters.npz`): per frame and group
/// smoothed keypoints (NaN when missing), box, track, stance, ring view flag, camera motion.
pub fn write_fighters(
    path: &Path,
    frames: &FramesData,
    det: &DetectData,
    pose: &PoseData,
    tr: &TrackData,
    gr: &GroupsResult,
    live: &[bool],
) -> Result<()> {
    let n = frames.index.len();
    let mut kpt = Array4::<f32>::from_elem((n, 2, domain::keypoints::NUM_KEYPOINTS, 3), f32::NAN);
    let mut bbox = ndarray::Array3::<f32>::from_elem((n, 2, 4), f32::NAN);
    let mut track = Array2::<i64>::from_elem((n, 2), -1);
    let mut stance = Array2::<i8>::from_elem((n, 2), -1);
    let mut cam = Array2::<f32>::zeros((n, 4));
    for f in 0..n {
        for g in 0..2 {
            let p = gr.fighter_pose[f][g];
            if p >= 0 {
                let pose_v: &Pose = &tr.smooth[p as usize];
                for (k, kp) in pose_v.iter().enumerate() {
                    kpt[[f, g, k, 0]] = kp.x;
                    kpt[[f, g, k, 1]] = kp.y;
                    kpt[[f, g, k, 2]] = kp.score;
                }
                let d = gr.fighter_det[f][g] as usize;
                for j in 0..4 {
                    bbox[[f, g, j]] = det.bbox[d][j];
                }
                track[[f, g]] = tr.det_track[d];
            }
            stance[[f, g]] = gr.stance[f][g];
        }
        let c = pose.cam[f];
        cam[[f, 0]] = c.dx;
        cam[[f, 1]] = c.dy;
        cam[[f, 2]] = c.scale;
        cam[[f, 3]] = c.response;
    }
    let mut w = npz_create(path)?;
    w.add_array("kpt", &kpt)?;
    w.add_array("bbox", &bbox)?;
    w.add_array("track", &track)?;
    w.add_array("stance", &stance)?;
    w.add_array("live", &Array1::from(live.to_vec()))?;
    w.add_array("cam", &cam)?;
    w.add_array("t", &Array1::from(frames.t.clone()))?;
    w.add_array("frame_index", &Array1::from(frames.index.clone()))?;
    w.add_array(
        "size",
        &Array1::from(vec![frames.width as i64, frames.height as i64]),
    )?;
    w.add_array("fps", &Array1::from(vec![frames.fps]))?;
    w.finish()?;
    Ok(())
}
