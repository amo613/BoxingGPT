//! `events`: clinch, referee break and knockdown by rules (Spec 0004d), and per
//! strike technique, target (`rules_v1`) and the parts of `impact_formula_v1`
//! (Spec 0004c).

use std::path::Path;

use anyhow::Result;
use domain::bout_events::{
    BoxXywh, EventRules, FrameView, Knockdown, Span, StandingCount, clinches, knockdowns,
    referee_breaks, standing_counts,
};
use domain::events::{Group, Strike};
use domain::pose::PoseRules;
use domain::strike_attributes::{
    ImpactParts, Loudness, StrikeRules, StrikeShape, audio_part, impact_parts, peak_wrist_speed,
    reaction_parts, shape, speed_part,
};
use ndarray::Array1;
use ndarray_npy::NpzReader;

use crate::data::{DetectData, FramesData, TrackData};
use crate::groups_stage::GroupsResult;

/// Role of a referee detection in `GroupsResult::role`.
const ROLE_REFEREE: i8 = 2;
/// Window after the start in which the peak hand speed of a strike is taken.
const SPEED_WINDOW_S: f64 = 0.3;

/// What the rules add to one strike.
pub struct StrikeExtras {
    pub shape: Option<StrikeShape>,
    pub impact: Option<ImpactParts>,
    pub in_clinch: bool,
}

/// Rule events of the run plus the additions per strike (same order as the input strikes).
pub struct EventsResult {
    pub clinches: Vec<Span>,
    pub breaks: Vec<f64>,
    pub knockdowns: Vec<Knockdown>,
    pub counts: Vec<StandingCount>,
    pub strikes: Vec<StrikeExtras>,
}

/// Loudness of the soundtrack from the `audio` stage (`rms_db` on the hop of `[audio]`).
pub fn loudness(audio_npz: &Path, hop_s: f64) -> Result<Option<Loudness>> {
    if !audio_npz.exists() {
        return Ok(None);
    }
    let mut r = NpzReader::new(std::fs::File::open(audio_npz)?)?;
    let db: Array1<f32> = r.by_name("rms_db")?;
    let t0: Array1<f64> = r.by_name("t0")?;
    Ok(Some(Loudness {
        t0: t0.first().copied().unwrap_or(0.0),
        hop_s,
        db: db.to_vec(),
    }))
}

/// One view per analysis frame: poses and boxes of A and B, the referee's box.
fn views(
    frames: &FramesData,
    det: &DetectData,
    tr: &TrackData,
    gr: &GroupsResult,
    live: &[bool],
    in_round: &[bool],
) -> Vec<FrameView> {
    (0..frames.index.len())
        .map(|f| {
            let pose = gr.fighter_pose[f].map(|p| (p >= 0).then(|| tr.smooth[p as usize]));
            let bbox = gr.fighter_det[f].map(|d| (d >= 0).then(|| det.bbox[d as usize]));
            let referee: Option<BoxXywh> = det
                .frame(f)
                .filter(|&d| gr.role[d] == ROLE_REFEREE)
                .map(|d| det.bbox[d])
                .max_by(|a, b| (a[2] * a[3]).total_cmp(&(b[2] * b[3])));
            FrameView {
                t: frames.t[f],
                pose,
                bbox,
                referee,
                live: live[f],
                in_round: in_round[f],
                height: frames.height as f32,
            }
        })
        .collect()
}

/// Run the stage.
#[allow(clippy::too_many_arguments)]
pub fn run(
    frames: &FramesData,
    det: &DetectData,
    tr: &TrackData,
    gr: &GroupsResult,
    live: &[bool],
    in_round: &[bool],
    strikes: &[Strike],
    audio: Option<&Loudness>,
    pose_rules: &PoseRules,
    ev: &EventRules,
    sr: &StrikeRules,
) -> EventsResult {
    let v = views(frames, det, tr, gr, live, in_round);
    let clinch = clinches(pose_rules, ev, &v);
    let breaks = referee_breaks(pose_rules, ev, &v, &clinch);
    let thrown: Vec<(f64, Group)> = strikes.iter().map(|s| (s.t_video_s, s.group)).collect();
    let kd = knockdowns(pose_rules, ev, &v, &thrown);
    let counts = standing_counts(pose_rules, ev, &v, &kd);
    // Peak speeds of each fighter's earlier strikes (running median and deviation).
    let mut history: [Vec<f32>; 2] = [Vec::new(), Vec::new()];
    let mut order: Vec<usize> = (0..strikes.len()).collect();
    order.sort_by(|&a, &b| strikes[a].t_video_s.total_cmp(&strikes[b].t_video_s));
    let mut extras: Vec<Option<StrikeExtras>> = (0..strikes.len()).map(|_| None).collect();
    for i in order {
        let s = &strikes[i];
        let g = s.group.index();
        let sh = shape(pose_rules, sr, &v, s.t_video_s, g, s.hand, s.limb);
        let impact = sh.map(|sh| {
            let speed = peak_wrist_speed(pose_rules, &v, s.t_video_s, g, s.hand, SPEED_WINDOW_S)
                .map_or(0.5, |peak| {
                    let part = speed_part(&history[g], peak);
                    history[g].push(peak);
                    part
                });
            let (head, body, stagger) =
                reaction_parts(pose_rules, &v, sh.contact_s, g, ev.floor_torso);
            impact_parts(speed, head, body, stagger, audio_part(audio, sh.contact_s))
        });
        let in_clinch = clinch
            .iter()
            .any(|c| s.t_video_s >= c.start_s && s.t_video_s <= c.end_s);
        extras[i] = Some(StrikeExtras {
            shape: sh,
            impact,
            in_clinch,
        });
    }
    EventsResult {
        clinches: clinch,
        breaks,
        knockdowns: kd,
        counts,
        strikes: extras
            .into_iter()
            .map(|e| {
                e.unwrap_or(StrikeExtras {
                    shape: None,
                    impact: None,
                    in_clinch: false,
                })
            })
            .collect(),
    }
}
