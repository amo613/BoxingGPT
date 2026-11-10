//! Rule based fight events on keypoints (Spec 0004d): clinch, referee break, knockdown.
//!
//! All rules work on one view per analysis frame (both fighters, the referee's
//! box) and only on live frames (no replays, close ups or graphics). Lengths are
//! in torso lengths, so the rules do not depend on zoom or resolution.

use serde::{Deserialize, Serialize};

use crate::events::Group;
use crate::keypoints::kp;
use crate::pose::{Pose, PoseRules};

/// Box as x, y, width, height in analysis pixels.
pub type BoxXywh = [f32; 4];

/// What the rules see of one analysis frame.
#[derive(Clone, Debug, Default)]
pub struct FrameView {
    pub t: f64,
    /// Pose of A and B.
    pub pose: [Option<Pose>; 2],
    /// Box of A and B.
    pub bbox: [Option<BoxXywh>; 2],
    /// Box of the referee, when one is seen.
    pub referee: Option<BoxXywh>,
    /// Live ring picture (not a replay, close up or graphic).
    pub live: bool,
}

/// Thresholds of the event rules (section `[events]` of `analysis.toml`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EventRules {
    /// Both boxes overlap at least this much (intersection over union).
    pub clinch_iou: f32,
    /// The clinch condition must hold this long.
    pub clinch_min_s: f64,
    /// A clinch ends when its condition fails this long.
    pub clinch_end_s: f64,
    /// A referee break counts up to this long after the clinch ends.
    pub break_after_s: f64,
    /// A body point lower than this many torso lengths above the floor touches it.
    pub floor_torso: f32,
    /// A knockdown needs floor contact this long.
    pub knockdown_min_s: f64,
    /// Floor contact gaps shorter than this do not end it.
    pub knockdown_gap_s: f64,
    /// The opponent must have thrown a strike this long before the floor contact
    /// (no counting model yet: without a strike it is a slip).
    pub knockdown_strike_s: f64,
    /// Reference torso length from standing frames this long before.
    pub floor_window_s: f64,
}

impl Default for EventRules {
    fn default() -> Self {
        Self {
            clinch_iou: 0.3,
            clinch_min_s: 1.0,
            clinch_end_s: 0.5,
            break_after_s: 1.0,
            floor_torso: 0.15,
            knockdown_min_s: 1.0,
            knockdown_gap_s: 0.3,
            knockdown_strike_s: 2.0,
            floor_window_s: 5.0,
        }
    }
}

/// A time span of an event.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Span {
    pub start_s: f64,
    pub end_s: f64,
    /// Mean score of the keypoints the rule used.
    pub confidence: f32,
}

/// A knockdown: `target` went down, `actor` threw the last strike before.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Knockdown {
    pub t_video_s: f64,
    pub target: Group,
    pub actor: Option<Group>,
    /// Time of the last floor contact of the span.
    pub end_s: f64,
    pub confidence: f32,
}

/// Intersection over union of two boxes.
pub fn iou(a: &BoxXywh, b: &BoxXywh) -> f32 {
    let x0 = a[0].max(b[0]);
    let y0 = a[1].max(b[1]);
    let x1 = (a[0] + a[2]).min(b[0] + b[2]);
    let y1 = (a[1] + a[3]).min(b[1] + b[3]);
    let inter = (x1 - x0).max(0.0) * (y1 - y0).max(0.0);
    let union = a[2] * a[3] + b[2] * b[3] - inter;
    if union > 0.0 { inter / union } else { 0.0 }
}

/// A wrist of `own` lies behind the torso of `opp`: past the centre line of the
/// opponent's torso (seen from `own`) and between his shoulders and hips.
/// Returns the mean score of the points used.
fn wrist_behind(r: &PoseRules, own: &Pose, opp: &Pose) -> Option<f32> {
    let own_c = r.shoulder_mid(own)?;
    let sh = r.shoulder_mid(opp)?;
    let hip = r.hip_mid(opp)?;
    let torso = r.torso_length(opp)?;
    let cx = (sh.0 + hip.0) / 2.0;
    let side = (cx - own_c.0).signum();
    let (top, bottom) = (sh.1.min(hip.1) - 0.2 * torso, sh.1.max(hip.1) + 0.1 * torso);
    let base = (opp[kp::L_SHOULDER].score
        + opp[kp::R_SHOULDER].score
        + opp[kp::L_HIP].score
        + opp[kp::R_HIP].score)
        / 4.0;
    [kp::L_WRIST, kp::R_WRIST].into_iter().find_map(|w| {
        let (x, y) = r.point(own, w)?;
        ((x - cx) * side > 0.0 && y >= top && y <= bottom).then(|| (base + own[w].score) / 2.0)
    })
}

/// Clinch condition of one frame with the confidence of its points.
fn clinch_at(r: &PoseRules, rules: &EventRules, f: &FrameView) -> Option<f32> {
    if !f.live {
        return None;
    }
    let (Some(ba), Some(bb)) = (f.bbox[0], f.bbox[1]) else {
        return None;
    };
    if iou(&ba, &bb) < rules.clinch_iou {
        return None;
    }
    let (Some(pa), Some(pb)) = (f.pose[0].as_ref(), f.pose[1].as_ref()) else {
        return None;
    };
    wrist_behind(r, pa, pb).or_else(|| wrist_behind(r, pb, pa))
}

/// Frames where `hit` holds, merged across gaps shorter than `gap_s`, kept when
/// at least `min_s` long; the confidence is the mean over the frames that hold.
fn spans(frames: &[FrameView], hit: &[Option<f32>], gap_s: f64, min_s: f64) -> Vec<Span> {
    let mut out = Vec::new();
    let mut cur: Option<(f64, f64, f32, usize)> = None;
    for (f, h) in frames.iter().zip(hit) {
        let Some(c) = h else { continue };
        cur = match cur {
            Some((s, e, sum, n)) if f.t - e < gap_s => Some((s, f.t, sum + c, n + 1)),
            Some((s, e, sum, n)) => {
                if e - s >= min_s {
                    out.push(Span {
                        start_s: s,
                        end_s: e,
                        confidence: sum / n as f32,
                    });
                }
                Some((f.t, f.t, *c, 1))
            }
            None => Some((f.t, f.t, *c, 1)),
        };
    }
    if let Some((s, e, sum, n)) = cur
        && e - s >= min_s
    {
        out.push(Span {
            start_s: s,
            end_s: e,
            confidence: sum / n as f32,
        });
    }
    out
}

/// Clinch spans: boxes overlap and a wrist lies behind the opponent's torso for
/// at least `clinch_min_s`; a clinch ends once that fails for `clinch_end_s`.
pub fn clinches(r: &PoseRules, rules: &EventRules, frames: &[FrameView]) -> Vec<Span> {
    let hit: Vec<Option<f32>> = frames.iter().map(|f| clinch_at(r, rules, f)).collect();
    spans(frames, &hit, rules.clinch_end_s, rules.clinch_min_s)
}

/// Body centre x of a fighter: hip centre, else box centre.
fn centre_x(r: &PoseRules, f: &FrameView, g: usize) -> Option<f32> {
    f.pose[g]
        .as_ref()
        .and_then(|p| r.hip_mid(p))
        .map(|c| c.0)
        .or_else(|| f.bbox[g].map(|b| b[0] + b[2] / 2.0))
}

/// Referee breaks: during a clinch (or up to `break_after_s` after it) the
/// referee's box centre lies between the hips of both fighters and his box
/// touches theirs. One break per clinch, at the first such frame.
pub fn referee_breaks(
    r: &PoseRules,
    rules: &EventRules,
    frames: &[FrameView],
    clinch: &[Span],
) -> Vec<f64> {
    let mut out = Vec::new();
    for c in clinch {
        let hit = frames.iter().find(|f| {
            if !f.live || f.t < c.start_s || f.t > c.end_s + rules.break_after_s {
                return false;
            }
            let (Some(rb), Some(xa), Some(xb)) = (f.referee, centre_x(r, f, 0), centre_x(r, f, 1))
            else {
                return false;
            };
            let rx = rb[0] + rb[2] / 2.0;
            let touches = [f.bbox[0], f.bbox[1]]
                .iter()
                .flatten()
                .any(|b| iou(&rb, b) > 0.0);
            rx > xa.min(xb) && rx < xa.max(xb) && touches
        });
        if let Some(f) = hit {
            out.push(f.t);
        }
    }
    out
}

/// Lowest ankle (largest y) of a pose.
fn ankle_y(r: &PoseRules, p: &Pose) -> Option<f32> {
    [kp::L_ANKLE, kp::R_ANKLE]
        .into_iter()
        .filter_map(|i| r.point(p, i))
        .map(|q| q.1)
        .reduce(f32::max)
}

/// Torso length of a standing pose: hips at least one torso length above the lowest ankle.
fn standing(r: &PoseRules, p: &Pose) -> Option<f32> {
    let torso = r.torso_length(p)?;
    let hip = r.hip_mid(p)?;
    let ankle = ankle_y(r, p)?;
    (ankle - hip.1 > torso).then_some(torso)
}

fn median(v: &mut [f32]) -> Option<f32> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f32::total_cmp);
    Some(v[v.len() / 2])
}

/// Knockdowns: knee, wrist, hip or shoulder of a fighter within `floor_torso`
/// torso lengths above the floor for at least `knockdown_min_s`. The floor is the
/// fighter's own lowest ankle in the same frame, so camera pans and zooms do not
/// move it; when his ankles are not seen (cut off by a close up) the frame is not
/// judged. The torso length is the median of his standing frames in the last
/// `floor_window_s`. Without a counting model, a knockdown needs a strike of the
/// opponent in the `knockdown_strike_s` before (otherwise it is a slip).
/// `strikes` are (time, group) of thrown strikes.
pub fn knockdowns(
    r: &PoseRules,
    rules: &EventRules,
    frames: &[FrameView],
    strikes: &[(f64, Group)],
) -> Vec<Knockdown> {
    let mut out = Vec::new();
    for g in 0..2 {
        // Standing reference frames: (t, torso length).
        let stand: Vec<(f64, f32)> = frames
            .iter()
            .filter_map(|f| {
                let p = f.pose[g].as_ref()?;
                standing(r, p).map(|t| (f.t, t))
            })
            .collect();
        let hit: Vec<Option<f32>> = frames
            .iter()
            .map(|f| {
                if !f.live {
                    return None;
                }
                let p = f.pose[g].as_ref()?;
                let a = stand.partition_point(|s| s.0 < f.t - rules.floor_window_s);
                let b = stand.partition_point(|s| s.0 < f.t);
                let recent = &stand[a..b];
                let torso = median(&mut recent.iter().map(|s| s.1).collect::<Vec<_>>())?;
                let floor = ankle_y(r, p)?;
                let limit = floor - rules.floor_torso * torso;
                [
                    kp::L_KNEE,
                    kp::R_KNEE,
                    kp::L_WRIST,
                    kp::R_WRIST,
                    kp::L_HIP,
                    kp::R_HIP,
                    kp::L_SHOULDER,
                    kp::R_SHOULDER,
                ]
                .into_iter()
                .filter(|&i| r.point(p, i).is_some_and(|q| q.1 >= limit))
                .map(|i| p[i].score)
                .reduce(f32::max)
            })
            .collect();
        let group = if g == 0 { Group::A } else { Group::B };
        for s in spans(frames, &hit, rules.knockdown_gap_s, rules.knockdown_min_s) {
            let actor = group.other();
            let hit_before = strikes.iter().any(|&(t, sg)| {
                sg == actor && t <= s.start_s && t >= s.start_s - rules.knockdown_strike_s
            });
            if hit_before {
                out.push(Knockdown {
                    t_video_s: s.start_s,
                    target: group,
                    actor: Some(actor),
                    end_s: s.end_s,
                    confidence: s.confidence,
                });
            }
        }
    }
    out.sort_by(|a, b| a.t_video_s.total_cmp(&b.t_video_s));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keypoints::NUM_KEYPOINTS;
    use crate::pose::Keypoint;

    /// Upright fighter facing right at x with shoulders at y 100, hips 200, ankles 400.
    fn upright(x: f32) -> Pose {
        let mut p = [Keypoint::default(); NUM_KEYPOINTS];
        let mut set = |i: usize, px: f32, py: f32| {
            p[i] = Keypoint {
                x: px,
                y: py,
                score: 0.9,
            }
        };
        set(kp::NOSE, x, 60.0);
        set(kp::L_SHOULDER, x - 20.0, 100.0);
        set(kp::R_SHOULDER, x + 20.0, 100.0);
        set(kp::L_ELBOW, x - 25.0, 150.0);
        set(kp::R_ELBOW, x + 25.0, 150.0);
        set(kp::L_WRIST, x + 10.0, 90.0);
        set(kp::R_WRIST, x + 15.0, 95.0);
        set(kp::L_HIP, x - 15.0, 200.0);
        set(kp::R_HIP, x + 15.0, 200.0);
        set(kp::L_KNEE, x - 15.0, 300.0);
        set(kp::R_KNEE, x + 15.0, 300.0);
        set(kp::L_ANKLE, x - 15.0, 400.0);
        set(kp::R_ANKLE, x + 15.0, 400.0);
        p
    }

    fn view(t: f64, a: Pose, b: Pose, ba: BoxXywh, bb: BoxXywh) -> FrameView {
        FrameView {
            t,
            pose: [Some(a), Some(b)],
            bbox: [Some(ba), Some(bb)],
            referee: None,
            live: true,
        }
    }

    fn clinch_frame(t: f64) -> FrameView {
        let a = upright(100.0);
        let mut b = upright(140.0);
        // B wraps his left arm around A's back: wrist left of A's centre line.
        b[kp::L_WRIST] = Keypoint {
            x: 85.0,
            y: 150.0,
            score: 0.8,
        };
        view(
            t,
            a,
            b,
            [70.0, 40.0, 70.0, 370.0],
            [105.0, 40.0, 70.0, 370.0],
        )
    }

    fn apart_frame(t: f64) -> FrameView {
        view(
            t,
            upright(100.0),
            upright(300.0),
            [70.0, 40.0, 70.0, 370.0],
            [265.0, 40.0, 70.0, 370.0],
        )
    }

    fn at(t0: f64, t1: f64, f: impl Fn(f64) -> FrameView) -> Vec<FrameView> {
        (0..)
            .map(|i| t0 + i as f64 / 30.0)
            .take_while(|t| *t < t1)
            .map(f)
            .collect()
    }

    #[test]
    fn iou_of_identical_and_disjoint_boxes() {
        assert!((iou(&[0.0, 0.0, 10.0, 10.0], &[0.0, 0.0, 10.0, 10.0]) - 1.0).abs() < 1e-6);
        assert_eq!(iou(&[0.0, 0.0, 10.0, 10.0], &[20.0, 0.0, 10.0, 10.0]), 0.0);
    }

    #[test]
    fn a_long_hold_is_a_clinch_a_short_one_is_not() {
        let r = PoseRules::default();
        let rules = EventRules::default();
        let mut frames = at(0.0, 2.0, apart_frame);
        frames.extend(at(2.0, 3.5, clinch_frame));
        frames.extend(at(3.5, 5.0, apart_frame));
        frames.extend(at(5.0, 5.6, clinch_frame));
        frames.extend(at(5.6, 7.0, apart_frame));
        let c = clinches(&r, &rules, &frames);
        assert_eq!(c.len(), 1);
        assert!((c[0].start_s - 2.0).abs() < 0.05 && (c[0].end_s - 3.5).abs() < 0.05);
    }

    #[test]
    fn overlapping_boxes_without_a_wrist_behind_are_no_clinch() {
        let r = PoseRules::default();
        let frames = at(0.0, 2.0, |t| {
            view(
                t,
                upright(100.0),
                upright(140.0),
                [70.0, 40.0, 70.0, 370.0],
                [105.0, 40.0, 70.0, 370.0],
            )
        });
        assert!(clinches(&r, &EventRules::default(), &frames).is_empty());
    }

    #[test]
    fn referee_between_the_hips_breaks_the_clinch() {
        let r = PoseRules::default();
        let rules = EventRules::default();
        let mut frames = at(0.0, 1.5, clinch_frame);
        frames.extend(at(1.5, 2.5, |t| {
            let mut f = clinch_frame(t);
            f.referee = Some([100.0, 30.0, 40.0, 380.0]);
            f
        }));
        let c = clinches(&r, &rules, &frames);
        let b = referee_breaks(&r, &rules, &frames, &c);
        assert_eq!(b.len(), 1);
        assert!((b[0] - 1.5).abs() < 0.05);
    }

    fn down(x: f32) -> Pose {
        // On one knee: knee at floor level, ankles at 400.
        let mut p = upright(x);
        p[kp::L_KNEE] = Keypoint {
            x: x - 15.0,
            y: 398.0,
            score: 0.9,
        };
        p[kp::L_HIP] = Keypoint {
            x: x - 15.0,
            y: 330.0,
            score: 0.9,
        };
        p[kp::R_HIP] = Keypoint {
            x: x + 15.0,
            y: 330.0,
            score: 0.9,
        };
        p
    }

    #[test]
    fn knee_on_the_floor_after_a_strike_is_a_knockdown() {
        let r = PoseRules::default();
        let rules = EventRules::default();
        let mut frames = at(0.0, 3.0, apart_frame);
        frames.extend(at(3.0, 4.5, |t| {
            let mut f = apart_frame(t);
            f.pose[1] = Some(down(300.0));
            f
        }));
        let k = knockdowns(&r, &rules, &frames, &[(2.5, Group::A)]);
        assert_eq!(k.len(), 1);
        assert_eq!(k[0].target, Group::B);
        assert_eq!(k[0].actor, Some(Group::A));
        assert!((k[0].t_video_s - 3.0).abs() < 0.05);
        // Without a strike before it is a slip.
        assert!(knockdowns(&r, &rules, &frames, &[(0.2, Group::A)]).is_empty());
        // Half a second on the floor is too short.
        let short: Vec<FrameView> = frames.iter().filter(|f| f.t < 3.5).cloned().collect();
        assert!(knockdowns(&r, &rules, &short, &[(2.5, Group::A)]).is_empty());
    }

    #[test]
    fn a_fighter_cut_off_by_a_close_up_is_not_judged() {
        let r = PoseRules::default();
        let rules = EventRules::default();
        let mut frames = at(0.0, 3.0, apart_frame);
        frames.extend(at(3.0, 5.0, |t| {
            // Close up: only the upper body, hips at the bottom edge, no knees or ankles.
            let mut f = apart_frame(t);
            let mut p = upright(300.0);
            for k in [kp::L_KNEE, kp::R_KNEE, kp::L_ANKLE, kp::R_ANKLE] {
                p[k].score = 0.0;
            }
            for k in [kp::L_HIP, kp::R_HIP] {
                p[k].y = 420.0;
            }
            f.pose[1] = Some(p);
            f
        }));
        assert!(knockdowns(&r, &rules, &frames, &[(2.5, Group::A)]).is_empty());
    }

    #[test]
    fn standing_fighters_are_never_down() {
        let r = PoseRules::default();
        let frames = at(0.0, 5.0, apart_frame);
        assert!(
            knockdowns(
                &r,
                &EventRules::default(),
                &frames,
                &[(1.0, Group::A), (1.0, Group::B)]
            )
            .is_empty()
        );
    }
}
