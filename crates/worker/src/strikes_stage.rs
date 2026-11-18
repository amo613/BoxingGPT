//! `strikes`: thrown strikes per group and hand from `strike-spotter`, and per strike
//! technique, target, outcome and learned impact level from `strike-attributes`.

use domain::events::{Evidence, Group, Hand, Stance, Strike, limb_for};
use domain::keypoints::NUM_COCO;
use domain::pose::Pose;
use domain::rounds::RoundSeg;
use domain::strike_attributes::AttributeProbs;
use domain::strike_features::{
    ATTR_WIDTH, LOOKAHEAD, N_FEAT, RATE_HZ, Seq30, WINDOW, attribute_window, features, lead_flags,
    resample, window_at, with_extra,
};
use vision::attributes::StrikeAttributes;
use vision::strikes::StrikeSpotter;

use crate::data::{DetectData, FramesData, TrackData};
use crate::groups_stage::GroupsResult;

/// Strikes plus the counts of dropped peaks.
pub struct StrikesResult {
    pub strikes: Vec<Strike>,
    /// Attribute probabilities per strike (same order), `None` without the model.
    pub attrs: Vec<Option<AttributeProbs>>,
    pub dropped_in_break: usize,
    pub dropped_unusable_pose: usize,
}

fn nearest(t: &[f64], x: f64) -> usize {
    let i = t.partition_point(|&v| v < x).min(t.len() - 1);
    if i > 0 && (t[i - 1] - x).abs() < (t[i] - x).abs() {
        i - 1
    } else {
        i
    }
}

/// Both fighters' poses on the 30 Hz grid of the whole video and their features per step.
pub fn sequence(
    frames: &FramesData,
    tr: &TrackData,
    gr: &GroupsResult,
) -> (Seq30, Vec<[[f32; N_FEAT]; 2]>) {
    let n = frames.index.len();
    let poses: Vec<[Option<Pose>; 2]> = (0..n)
        .map(|f| gr.fighter_pose[f].map(|p| (p >= 0).then(|| tr.smooth[p as usize])))
        .collect();
    let t0 = frames.t[0];
    let t1 = frames.t[n - 1] + 1.0 / frames.fps;
    let seq = resample(&frames.t, &poses, t0, t1);
    let feat = features(&seq);
    (seq, feat)
}

/// Run the stage on the output of `sequence`.
#[allow(clippy::too_many_arguments)]
pub fn run(
    frames: &FramesData,
    det: &DetectData,
    gr: &GroupsResult,
    seq: &Seq30,
    feat: &[[[f32; N_FEAT]; 2]],
    live: &[bool],
    rounds: &[RoundSeg],
    model: &mut StrikeSpotter,
    mut attributes: Option<&mut StrikeAttributes>,
    min_usable_share: f32,
) -> anyhow::Result<StrikesResult> {
    let n = frames.index.len();
    let steps = seq.t.len();
    let mut probs = vec![[[0.0f32; 2]; 2]; steps];
    for (i, p) in probs.iter_mut().enumerate() {
        *p = model.probs(&window_at(feat, i))?;
    }
    // Usable pose per step and fighter: shoulders plus 10 of 17 points.
    let usable: Vec<[bool; 2]> = seq
        .mask
        .iter()
        .map(|m| {
            [0, 1].map(|g| {
                m[g][5] && m[g][6] && m[g].iter().take(NUM_COCO).filter(|b| **b).count() >= 10
            })
        })
        .collect();
    let before = (model.peak_before_s * RATE_HZ).round() as usize;
    let after = (model.peak_after_s * RATE_HZ).round() as usize;
    let mut found: Vec<(Strike, Option<AttributeProbs>)> = Vec::new();
    let mut out = StrikesResult {
        strikes: Vec::new(),
        attrs: Vec::new(),
        dropped_in_break: 0,
        dropped_unusable_pose: 0,
    };
    let (w, h) = (frames.width as f32, frames.height as f32);
    for g in 0..2 {
        for hand in 0..2 {
            for i in 0..steps {
                let p = probs[i][g][hand];
                if p <= model.tau {
                    continue;
                }
                let a = i.saturating_sub(before);
                let b = (i + after + 1).min(steps);
                let is_peak =
                    (a..b).all(|j| probs[j][g][hand] <= p) && (a..i).all(|j| probs[j][g][hand] < p);
                if !is_peak {
                    continue;
                }
                // Window of the evaluated step: usable pose in at least 60 % of it.
                let ws = (i + LOOKAHEAD + 1).saturating_sub(WINDOW);
                let we = (i + LOOKAHEAD + 1).min(steps);
                let share = (ws..we).filter(|&j| usable[j][g]).count() as f32 / WINDOW as f32;
                if share < min_usable_share {
                    out.dropped_unusable_pose += 1;
                    continue;
                }
                let t = seq.t[i];
                let f = nearest(&frames.t, t);
                let in_round = rounds.iter().any(|r| t >= r.start_s && t < r.end_s);
                if !live[f] || !in_round {
                    out.dropped_in_break += 1;
                    continue;
                }
                let stance = match gr.stance[f][g] {
                    1 => Stance::Southpaw,
                    _ => Stance::Orthodox,
                };
                let hand_e = if hand == 0 { Hand::Left } else { Hand::Right };
                let d = gr.fighter_det[f][g];
                let bbox = if d >= 0 {
                    let b = det.bbox[d as usize];
                    [b[0] / w, b[1] / h, b[2] / w, b[3] / h]
                } else {
                    [0.0; 4]
                };
                let fa = frames.index[f.saturating_sub(3)];
                let fb = frames.index[(f + 6).min(n - 1)];
                let attrs = match attributes.as_deref_mut() {
                    Some(m) => {
                        let mut w = attribute_window(feat, i, g, hand, m.before, m.after);
                        if m.lead {
                            // Stance of the last analysis frame at or before the step (as the
                            // 30 Hz resampling of the workbench takes it).
                            let fl = frames
                                .t
                                .partition_point(|&v| v <= seq.t[i])
                                .saturating_sub(1)
                                .min(n - 1);
                            w = with_extra(&w, ATTR_WIDTH, &lead_flags(gr.stance[fl][g], hand));
                        }
                        Some(m.probs(&w)?)
                    }
                    None => None,
                };
                let strike = Strike {
                    t_video_s: t,
                    group: if g == 0 { Group::A } else { Group::B },
                    hand: hand_e,
                    limb: limb_for(hand_e, stance),
                    confidence: model.calibrate(p),
                    evidence: Evidence {
                        bbox,
                        frames: [fa, fb],
                    },
                };
                found.push((strike, attrs));
            }
        }
    }
    found.sort_by(|a, b| a.0.t_video_s.total_cmp(&b.0.t_video_s));
    (out.strikes, out.attrs) = found.into_iter().unzip();
    Ok(out)
}
