//! Technique, target and the impact formula of a strike, from keypoints (Spec 0004c, 0002a).
//!
//! Technique and target here are rules (`rules_v1`), the first version before
//! `strike-spotter` version 2 learns them. The impact formula `impact_formula_v1`
//! gives its parts for every strike; the impact value itself needs the outcome
//! probabilities (only landed strikes have an impact).

use serde::{Deserialize, Serialize};

use crate::bout_events::FrameView;
use crate::events::{Hand, Limb};
use crate::keypoints::kp;
use crate::pose::{Pose, PoseRules, dist};

/// Technique of a strike (taxonomy version 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Technique {
    Jab,
    Cross,
    Hook,
    Uppercut,
    Overhand,
}

/// Target of a strike.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Head,
    Body,
}

/// Classes of the `technique` output of `strike-attributes`, in model order.
pub const TECHNIQUES: [Technique; 5] = [
    Technique::Jab,
    Technique::Cross,
    Technique::Hook,
    Technique::Uppercut,
    Technique::Overhand,
];

/// Classes of the `target` output, in model order.
pub const TARGETS: [Target; 2] = [Target::Head, Target::Body];

/// Outcome of a strike (taxonomy version 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    LandedClean,
    LandedPartial,
    Blocked,
    Parried,
    Missed,
    Unknown,
}

/// Classes of the `outcome` output, in model order.
pub const OUTCOMES: [Outcome; 6] = [
    Outcome::LandedClean,
    Outcome::LandedPartial,
    Outcome::Blocked,
    Outcome::Parried,
    Outcome::Missed,
    Outcome::Unknown,
];

/// Display level of an impact value (Spec 0002a AC-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImpactLevel {
    Low,
    Medium,
    High,
}

/// Classes of the learned `impact` output (comparison only until it replaces the formula).
pub const IMPACT_LEVELS: [ImpactLevel; 3] =
    [ImpactLevel::Low, ImpactLevel::Medium, ImpactLevel::High];

/// Level of an impact value: `low` below 0.33, `medium` below 0.66, else `high`.
pub fn impact_level(value: f32) -> ImpactLevel {
    if value < 0.33 {
        ImpactLevel::Low
    } else if value < 0.66 {
        ImpactLevel::Medium
    } else {
        ImpactLevel::High
    }
}

/// Class probabilities of one strike from `strike-attributes`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeProbs {
    pub technique: [f32; 5],
    pub target: [f32; 2],
    pub outcome: [f32; 6],
    pub impact: [f32; 3],
}

fn argmax(v: &[f32]) -> usize {
    v.iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map_or(0, |(i, _)| i)
}

impl AttributeProbs {
    /// Most likely technique.
    pub fn technique(&self) -> Technique {
        TECHNIQUES[argmax(&self.technique)]
    }

    /// Most likely target.
    pub fn target(&self) -> Target {
        TARGETS[argmax(&self.target)]
    }

    /// Most likely outcome.
    pub fn outcome(&self) -> Outcome {
        OUTCOMES[argmax(&self.outcome)]
    }

    /// Probability that the strike landed (clean or partial).
    pub fn p_landed(&self) -> f32 {
        self.outcome[0] + self.outcome[1]
    }

    /// Most likely level of the learned impact head.
    pub fn impact_level(&self) -> ImpactLevel {
        IMPACT_LEVELS[argmax(&self.impact)]
    }

    /// Impact 0 to 1 by `impact_formula_v1` with the learned technique, target and
    /// outcome; only when `landed_clean` or `landed_partial` is the most likely
    /// outcome (Spec 0004c AC-7), else `None`.
    pub fn impact(&self, parts: &ImpactParts) -> Option<f32> {
        if !matches!(
            self.outcome(),
            Outcome::LandedClean | Outcome::LandedPartial
        ) {
            return None;
        }
        impact_value(
            parts,
            Some(self.technique()),
            Some(self.target()),
            self.outcome[0],
            self.outcome[1],
        )
    }
}

/// Thresholds of the strike rules (section `[strike_rules]` of `analysis.toml`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StrikeRules {
    /// Contact is searched from the start to this long after it.
    pub contact_window_s: f64,
    /// An elbow at least this open (degrees) at contact makes a straight punch.
    pub straight_elbow_deg: f32,
    /// A forearm within this angle of vertical, hand above the elbow, makes an uppercut.
    pub uppercut_max_deg: f32,
    /// A rear hand that rose above its shoulder and came down at least this many
    /// torso lengths to the contact makes an overhand.
    pub overhand_drop_torso: f32,
    /// A hand above the opponent's shoulder line plus this many torso lengths hits the head.
    pub head_below_shoulder_torso: f32,
}

impl Default for StrikeRules {
    fn default() -> Self {
        Self {
            contact_window_s: 0.6,
            straight_elbow_deg: 145.0,
            uppercut_max_deg: 30.0,
            overhand_drop_torso: 0.15,
            head_below_shoulder_torso: 0.4,
        }
    }
}

/// Contact time, technique and target of one strike.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrikeShape {
    pub contact_s: f64,
    pub technique: Option<Technique>,
    pub target: Option<Target>,
}

fn arm(hand: Hand) -> (usize, usize, usize) {
    match hand {
        Hand::Left => (kp::L_SHOULDER, kp::L_ELBOW, kp::L_WRIST),
        Hand::Right => (kp::R_SHOULDER, kp::R_ELBOW, kp::R_WRIST),
    }
}

/// Torso centre: midpoint of shoulder and hip centres.
fn torso_centre(r: &PoseRules, p: &Pose) -> Option<(f32, f32)> {
    let s = r.shoulder_mid(p)?;
    let h = r.hip_mid(p)?;
    Some(((s.0 + h.0) / 2.0, (s.1 + h.1) / 2.0))
}

/// Frames from `t0` to `t1` (inclusive) with the striker's and the opponent's pose.
fn window(
    frames: &[FrameView],
    t0: f64,
    t1: f64,
    g: usize,
) -> impl Iterator<Item = (f64, &Pose, &Pose)> {
    let a = frames.partition_point(|f| f.t < t0);
    frames[a..]
        .iter()
        .take_while(move |f| f.t <= t1)
        .filter_map(move |f| Some((f.t, f.pose[g].as_ref()?, f.pose[1 - g].as_ref()?)))
}

/// Contact: the moment in the contact window where the striking wrist is closest
/// to the opponent's head or torso centre.
pub fn contact(
    r: &PoseRules,
    rules: &StrikeRules,
    frames: &[FrameView],
    onset: f64,
    g: usize,
    hand: Hand,
) -> Option<f64> {
    let (_, _, w) = arm(hand);
    window(frames, onset, onset + rules.contact_window_s, g)
        .filter_map(|(t, own, opp)| {
            let wr = r.point(own, w)?;
            let d = [r.head(opp), torso_centre(r, opp)]
                .into_iter()
                .flatten()
                .map(|q| dist(wr, q))
                .reduce(f32::min)?;
            Some((t, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(t, _)| t)
}

fn angle_deg(a: (f32, f32), o: (f32, f32), b: (f32, f32)) -> f32 {
    let (ux, uy) = (a.0 - o.0, a.1 - o.1);
    let (vx, vy) = (b.0 - o.0, b.1 - o.1);
    let c =
        (ux * vx + uy * vy) / ((ux * ux + uy * uy).sqrt() * (vx * vx + vy * vy).sqrt()).max(1e-6);
    c.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Technique and target by rules (`rules_v1`): rear hand rising above the
/// shoulder and coming down is an overhand; an open elbow at contact is straight
/// (lead: jab, rear: cross); a forearm close to vertical, hand above the elbow, is
/// an uppercut; everything else is a hook. Head when the hand at contact is above
/// the opponent's shoulder line (plus a margin), else body.
pub fn shape(
    r: &PoseRules,
    rules: &StrikeRules,
    frames: &[FrameView],
    onset: f64,
    g: usize,
    hand: Hand,
    limb: Limb,
) -> Option<StrikeShape> {
    let contact_s = contact(r, rules, frames, onset, g, hand)?;
    let (s_i, e_i, w_i) = arm(hand);
    let (_, own, opp) = window(frames, contact_s, contact_s, g).next()?;
    let target = (|| {
        let wr = r.point(own, w_i)?;
        let sh = r.shoulder_mid(opp)?;
        let torso = r.torso_length(opp)?;
        Some(if wr.1 < sh.1 + rules.head_below_shoulder_torso * torso {
            Target::Head
        } else {
            Target::Body
        })
    })();
    let technique = (|| {
        let (s, e, w) = (r.point(own, s_i)?, r.point(own, e_i)?, r.point(own, w_i)?);
        let torso = r.torso_length(own)?;
        if limb == Limb::RearHand {
            // Height of the wrist over its shoulder along the path (negative y is up).
            let rel: Vec<f32> = window(frames, onset, contact_s, g)
                .filter_map(|(_, p, _)| Some(r.point(p, w_i)?.1 - r.point(p, s_i)?.1))
                .collect();
            let top = rel.iter().copied().reduce(f32::min)?;
            let end = w.1 - s.1;
            if top < 0.0 && end - top > rules.overhand_drop_torso * torso {
                return Some(Technique::Overhand);
            }
        }
        if angle_deg(s, e, w) >= rules.straight_elbow_deg {
            return Some(if limb == Limb::LeadHand {
                Technique::Jab
            } else {
                Technique::Cross
            });
        }
        let (fx, fy) = (w.0 - e.0, w.1 - e.1);
        if fy < 0.0 && fx.abs().atan2(-fy).to_degrees() < rules.uppercut_max_deg {
            return Some(Technique::Uppercut);
        }
        Some(Technique::Hook)
    })();
    Some(StrikeShape {
        contact_s,
        technique,
        target,
    })
}

/// Loudness of the soundtrack in dB on a fixed hop.
#[derive(Clone, Debug)]
pub struct Loudness {
    pub t0: f64,
    pub hop_s: f64,
    pub db: Vec<f32>,
}

/// The parts of `impact_formula_v1` (Spec 0004c) and the raw sums.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImpactParts {
    pub speed: f32,
    pub head: f32,
    pub body: f32,
    pub stagger: f32,
    pub audio: f32,
    /// 0.30 speed + 0.30 head + 0.15 body + 0.15 stagger + 0.10 audio.
    pub raw: f32,
    /// The same without `stagger`, the other weights scaled to sum 1.
    pub no_stagger: f32,
}

/// Name of the formula version stored with every strike.
pub const IMPACT_FORMULA: &str = "impact_formula_v1";

fn logistic(z: f32) -> f32 {
    1.0 / (1.0 + (-z).exp())
}

fn median(v: &[f32]) -> Option<f32> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_by(f32::total_cmp);
    Some(s[s.len() / 2])
}

/// Peak speed (torso lengths per second) of the striking wrist relative to the
/// own hip centre in the `within_s` after the start.
pub fn peak_wrist_speed(
    r: &PoseRules,
    frames: &[FrameView],
    onset: f64,
    g: usize,
    hand: Hand,
    within_s: f64,
) -> Option<f32> {
    let (_, _, w) = arm(hand);
    let pts: Vec<(f64, (f32, f32), f32)> = window(frames, onset - 1.0 / 30.0, onset + within_s, g)
        .filter_map(|(t, p, _)| {
            let wr = r.point(p, w)?;
            let h = r.hip_mid(p)?;
            Some((t, (wr.0 - h.0, wr.1 - h.1), r.torso_length(p)?))
        })
        .collect();
    pts.windows(2)
        .filter(|a| a[1].0 > a[0].0)
        .map(|a| dist(a[0].1, a[1].1) / a[1].2 / (a[1].0 - a[0].0) as f32)
        .reduce(f32::max)
}

/// Speed part: logistic of (peak minus the fighter's running median) over his
/// running mean absolute deviation; `history` are his earlier peaks.
pub fn speed_part(history: &[f32], peak: f32) -> f32 {
    let Some(m) = median(history) else {
        return 0.5;
    };
    let mad = history.iter().map(|v| (v - m).abs()).sum::<f32>() / history.len() as f32;
    logistic((peak - m) / mad.max(1e-3))
}

/// Audio part: logistic of the loudness peak at contact (within 0.1 s) above the
/// running median of the last 60 s, in standard deviations; 0 without sound.
pub fn audio_part(audio: Option<&Loudness>, contact_s: f64) -> f32 {
    let Some(a) = audio else { return 0.0 };
    let idx = |t: f64| ((t - a.t0) / a.hop_s).round().clamp(0.0, a.db.len() as f64) as usize;
    let (p0, p1) = (idx(contact_s - 0.1), idx(contact_s + 0.1));
    let (h0, h1) = (idx(contact_s - 60.0), idx(contact_s));
    if p1 <= p0 || h1 <= h0 + 10 {
        return 0.0;
    }
    let Some(peak) = a.db[p0..p1].iter().copied().reduce(f32::max) else {
        return 0.0;
    };
    let hist = &a.db[h0..h1];
    let Some(m) = median(hist) else { return 0.0 };
    let mean = hist.iter().sum::<f32>() / hist.len() as f32;
    let sd = (hist.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / hist.len() as f32).sqrt();
    logistic((peak - m) / sd.max(1e-3))
}

/// The movement parts of the struck fighter after contact: head snap (0 to
/// 0.3 s), body pushed away (0 to 0.6 s) and stagger (0 to 1.0 s), in his torso
/// lengths. `floor_torso` is the floor contact rule of the knockdown.
pub fn reaction_parts(
    r: &PoseRules,
    frames: &[FrameView],
    contact_s: f64,
    g: usize,
    floor_torso: f32,
) -> (f32, f32, f32) {
    let o = 1 - g;
    let Some((_, at_own, at_opp)) = window(frames, contact_s, contact_s, g).next() else {
        return (0.0, 0.0, 0.0);
    };
    let Some(torso) = r.torso_length(at_opp) else {
        return (0.0, 0.0, 0.0);
    };
    let head_rel = |p: &Pose| {
        let h = r.head(p)?;
        let s = r.shoulder_mid(p)?;
        Some((h.0 - s.0, h.1 - s.1))
    };
    let head = head_rel(at_opp)
        .map(|h0| {
            window(frames, contact_s, contact_s + 0.3, g)
                .filter_map(|(_, _, p)| head_rel(p).map(|h| dist(h, h0)))
                .fold(0.0f32, f32::max)
        })
        .map_or(0.0, |d| (d / torso / 0.35).min(1.0));
    let gap = |own: &Pose, opp: &Pose| Some(dist(r.hip_mid(own)?, r.hip_mid(opp)?));
    let body = gap(at_own, at_opp)
        .map(|d0| {
            window(frames, contact_s, contact_s + 0.6, g)
                .filter_map(|(_, own, opp)| gap(own, opp).map(|d| d - d0))
                .fold(0.0f32, f32::max)
        })
        .map_or(0.0, |d| (d / torso / 0.5).clamp(0.0, 1.0));
    let ankle = |p: &Pose| {
        [kp::L_ANKLE, kp::R_ANKLE]
            .into_iter()
            .filter_map(|i| r.point(p, i))
            .map(|q| q.1)
            .reduce(f32::max)
    };
    let hip_height = |p: &Pose| Some(ankle(p)? - r.hip_mid(p)?.1);
    let h0 = hip_height(at_opp);
    let stagger = frames
        .iter()
        .filter(|f| f.t >= contact_s && f.t <= contact_s + 1.0)
        .filter_map(|f| f.pose[o].as_ref())
        .any(|p| {
            let sank = matches!((h0, hip_height(p)), (Some(a), Some(b)) if a - b > 0.25 * torso);
            let floor = ankle(p).is_some_and(|fy| {
                [kp::L_KNEE, kp::R_KNEE, kp::L_WRIST, kp::R_WRIST]
                    .into_iter()
                    .filter_map(|i| r.point(p, i))
                    .any(|q| q.1 >= fy - floor_torso * torso)
            });
            sank || floor
        });
    (head, body, if stagger { 1.0 } else { 0.0 })
}

/// Combine the parts into the raw sums.
pub fn impact_parts(speed: f32, head: f32, body: f32, stagger: f32, audio: f32) -> ImpactParts {
    let raw = 0.30 * speed + 0.30 * head + 0.15 * body + 0.15 * stagger + 0.10 * audio;
    let no_stagger = (0.30 * speed + 0.30 * head + 0.15 * body + 0.10 * audio) / 0.85;
    ImpactParts {
        speed,
        head,
        body,
        stagger,
        audio,
        raw,
        no_stagger,
    }
}

/// Impact 0 to 1 of a landed strike: raw times the weights of technique (jab 0.7),
/// target (body 0.85) and outcome (clean 1.0, partial 0.6). `None` when the strike
/// did not land (no landed probability).
pub fn impact_value(
    parts: &ImpactParts,
    technique: Option<Technique>,
    target: Option<Target>,
    p_clean: f32,
    p_partial: f32,
) -> Option<f32> {
    let landed = p_clean + p_partial;
    if landed <= 0.0 {
        return None;
    }
    let w_tech = if technique == Some(Technique::Jab) {
        0.7
    } else {
        1.0
    };
    let w_target = if target == Some(Target::Body) {
        0.85
    } else {
        1.0
    };
    let w_outcome = (p_clean + 0.6 * p_partial) / landed;
    Some((parts.raw * w_tech * w_target * w_outcome).min(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probs(outcome: [f32; 6]) -> AttributeProbs {
        AttributeProbs {
            technique: [0.1, 0.6, 0.1, 0.1, 0.1],
            target: [0.3, 0.7],
            outcome,
            impact: [0.2, 0.7, 0.1],
        }
    }

    #[test]
    fn impact_levels_follow_the_fixed_bounds() {
        assert_eq!(impact_level(0.329), ImpactLevel::Low);
        assert_eq!(impact_level(0.33), ImpactLevel::Medium);
        assert_eq!(impact_level(0.659), ImpactLevel::Medium);
        assert_eq!(impact_level(0.66), ImpactLevel::High);
    }

    #[test]
    fn learned_attributes_pick_the_most_likely_class() {
        let p = probs([0.5, 0.2, 0.1, 0.0, 0.1, 0.1]);
        assert_eq!(p.technique(), Technique::Cross);
        assert_eq!(p.target(), Target::Body);
        assert_eq!(p.outcome(), Outcome::LandedClean);
        assert_eq!(p.impact_level(), ImpactLevel::Medium);
        assert!((p.p_landed() - 0.7).abs() < 1e-6);
    }

    #[test]
    fn impact_only_when_landing_is_most_likely() {
        let parts = impact_parts(1.0, 1.0, 1.0, 0.0, 1.0);
        // Cross to the body, clean 0.5 and partial 0.2: raw 0.85 x 0.85 x (0.5 + 0.12) / 0.7.
        let v = probs([0.5, 0.2, 0.1, 0.0, 0.1, 0.1])
            .impact(&parts)
            .unwrap();
        assert!((v - 0.85 * 0.85 * 0.62 / 0.7).abs() < 1e-5);
        assert_eq!(probs([0.2, 0.1, 0.1, 0.0, 0.5, 0.1]).impact(&parts), None);
        assert_eq!(probs([0.2, 0.1, 0.1, 0.0, 0.1, 0.5]).impact(&parts), None);
    }
    use crate::keypoints::NUM_KEYPOINTS;
    use crate::pose::Keypoint;

    fn kpt(x: f32, y: f32) -> Keypoint {
        Keypoint { x, y, score: 0.9 }
    }

    /// Fighter at x facing right: shoulders y 100, hips 200, ankles 400, guard up.
    fn base(x: f32) -> Pose {
        let mut p = [Keypoint::default(); NUM_KEYPOINTS];
        p[kp::NOSE] = kpt(x, 60.0);
        p[kp::L_SHOULDER] = kpt(x - 20.0, 100.0);
        p[kp::R_SHOULDER] = kpt(x + 20.0, 100.0);
        p[kp::L_ELBOW] = kpt(x - 10.0, 140.0);
        p[kp::R_ELBOW] = kpt(x + 30.0, 140.0);
        p[kp::L_WRIST] = kpt(x, 90.0);
        p[kp::R_WRIST] = kpt(x + 35.0, 90.0);
        p[kp::L_HIP] = kpt(x - 15.0, 200.0);
        p[kp::R_HIP] = kpt(x + 15.0, 200.0);
        p[kp::L_ANKLE] = kpt(x - 15.0, 400.0);
        p[kp::R_ANKLE] = kpt(x + 15.0, 400.0);
        p
    }

    /// 0.6 s of frames: the right arm of A (at 100) moves through `path`
    /// (elbow, wrist per frame, the last pair held); B stands at 220.
    /// Elbow and wrist of the striking arm in one frame.
    type ArmStep = ((f32, f32), (f32, f32));

    fn frames_with(path: &[ArmStep]) -> Vec<FrameView> {
        (0..20)
            .map(|i| {
                let mut a = base(100.0);
                let (e, w) = path[i.min(path.len() - 1)];
                a[kp::R_ELBOW] = kpt(e.0, e.1);
                a[kp::R_WRIST] = kpt(w.0, w.1);
                FrameView {
                    t: i as f64 / 30.0,
                    pose: [Some(a), Some(base(220.0))],
                    bbox: [None, None],
                    referee: None,
                    live: true,
                    in_round: true,
                    height: 0.0,
                }
            })
            .collect()
    }

    fn classify(path: &[ArmStep], limb: Limb) -> StrikeShape {
        let r = PoseRules::default();
        shape(
            &r,
            &StrikeRules::default(),
            &frames_with(path),
            0.0,
            0,
            Hand::Right,
            limb,
        )
        .expect("shape")
    }

    #[test]
    fn extended_arm_to_the_head_is_a_cross_or_jab() {
        let path = [
            ((130.0, 140.0), (135.0, 90.0)),
            ((160.0, 85.0), (200.0, 65.0)),
        ];
        let s = classify(&path, Limb::RearHand);
        assert_eq!(s.technique, Some(Technique::Cross));
        assert_eq!(s.target, Some(Target::Head));
        assert_eq!(
            classify(&path, Limb::LeadHand).technique,
            Some(Technique::Jab)
        );
    }

    #[test]
    fn bent_arm_sideways_is_a_hook_and_low_hand_hits_the_body() {
        let hook = [
            ((130.0, 140.0), (135.0, 90.0)),
            ((170.0, 70.0), (195.0, 110.0)),
        ];
        assert_eq!(
            classify(&hook, Limb::LeadHand).technique,
            Some(Technique::Hook)
        );
        let body = [
            ((130.0, 140.0), (135.0, 90.0)),
            ((170.0, 160.0), (205.0, 160.0)),
        ];
        assert_eq!(classify(&body, Limb::LeadHand).target, Some(Target::Body));
    }

    #[test]
    fn vertical_forearm_from_below_is_an_uppercut() {
        let path = [
            ((130.0, 140.0), (135.0, 160.0)),
            ((195.0, 120.0), (200.0, 75.0)),
        ];
        assert_eq!(
            classify(&path, Limb::LeadHand).technique,
            Some(Technique::Uppercut)
        );
    }

    #[test]
    fn rear_hand_over_the_top_is_an_overhand() {
        let path = [
            ((130.0, 140.0), (135.0, 90.0)),
            ((140.0, 70.0), (160.0, 60.0)),
            ((170.0, 60.0), (205.0, 80.0)),
        ];
        assert_eq!(
            classify(&path, Limb::RearHand).technique,
            Some(Technique::Overhand)
        );
    }

    #[test]
    fn speed_part_is_half_at_the_median_and_grows_with_speed() {
        let hist = [4.0, 5.0, 6.0, 5.0, 4.5];
        assert!((speed_part(&hist, 5.0) - 0.5).abs() < 1e-6);
        assert!(speed_part(&hist, 8.0) > 0.9);
        assert!((speed_part(&[], 8.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn audio_part_rises_with_a_loud_contact() {
        let mut db = vec![-30.0f32; 7000];
        for (i, v) in db.iter_mut().enumerate() {
            *v += (i % 7) as f32 * 0.5;
        }
        db[6500] = -5.0;
        let a = Loudness {
            t0: 0.0,
            hop_s: 0.01,
            db,
        };
        assert!(audio_part(Some(&a), 65.0) > 0.99);
        assert!(audio_part(Some(&a), 40.0) < 0.9);
        assert_eq!(audio_part(None, 65.0), 0.0);
    }

    #[test]
    fn head_snap_and_push_count_and_stagger_on_a_sinking_hip() {
        let r = PoseRules::default();
        let frames: Vec<FrameView> = (0..40)
            .map(|i| {
                let t = i as f64 / 30.0;
                let mut b = base(220.0);
                if i >= 3 {
                    // Head snaps 30 px back, hips pushed 40 px, hips sink 40 px.
                    b[kp::NOSE] = kpt(250.0, 60.0);
                    for k in [kp::L_HIP, kp::R_HIP] {
                        b[k] = kpt(b[k].x + 40.0, 240.0);
                    }
                }
                FrameView {
                    t,
                    pose: [Some(base(100.0)), Some(b)],
                    bbox: [None, None],
                    referee: None,
                    live: true,
                    in_round: true,
                    height: 0.0,
                }
            })
            .collect();
        let (head, body, stagger) = reaction_parts(&r, &frames, 0.0, 0, 0.15);
        assert!(head > 0.8, "head {head}");
        assert!(body > 0.3, "body {body}");
        assert_eq!(stagger, 1.0);
        let parts = impact_parts(0.5, head, body, stagger, 0.0);
        assert!(parts.raw > parts.no_stagger);
    }

    #[test]
    fn impact_needs_a_landed_strike_and_weights_jab_and_body() {
        let parts = impact_parts(1.0, 1.0, 1.0, 1.0, 1.0);
        assert_eq!(parts.raw, 1.0);
        assert_eq!(
            impact_value(&parts, Some(Technique::Hook), Some(Target::Head), 0.0, 0.0),
            None
        );
        let jab_body = impact_value(&parts, Some(Technique::Jab), Some(Target::Body), 1.0, 0.0)
            .expect("landed");
        assert!((jab_body - 0.7 * 0.85).abs() < 1e-6);
        let partial = impact_value(&parts, Some(Technique::Hook), Some(Target::Head), 0.0, 1.0)
            .expect("landed");
        assert!((partial - 0.6).abs() < 1e-6);
    }
}
