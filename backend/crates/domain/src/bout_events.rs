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
    /// Inside a found round (not the break between rounds).
    pub in_round: bool,
    /// Picture height in the pixels of the poses (0: unknown).
    pub height: f32,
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
    /// A knockdown needs floor contact this long ...
    pub knockdown_min_s: f64,
    /// ... seen in frames covering at least this long (bridged gaps do not count).
    pub knockdown_seen_s: f64,
    /// Frames that show the fighter up end floor contact after this long in a row.
    pub knockdown_gap_s: f64,
    /// Frames that cannot judge the floor (no pose, no ankles, cut, half up) end
    /// floor contact only after this long.
    pub knockdown_unseen_s: f64,
    /// Up: every judged body point at least this many torso lengths above the floor.
    pub stand_torso: f32,
    /// The opponent must have thrown a strike this long before the fighter was
    /// last seen up (no counting model yet: without a strike a short fall is a slip).
    pub knockdown_strike_s: f64,
    /// Floor contact this long inside a round is a knockdown even without a seen
    /// strike (the strike often falls into a cut).
    pub knockdown_alone_s: f64,
    /// Reference torso length: standing frames up to this long before the last one.
    pub floor_window_s: f64,
    /// Ankles this close to the bottom edge (share of the picture height) are not
    /// trusted as the floor: close ups cut the legs off and the pose model invents them.
    pub floor_edge: f32,
    /// Standing count: the referee's box centre within this many torso lengths of
    /// the standing fighter's box centre (about 1.5 m) ...
    pub count_referee_torso: f32,
    /// ... the opponent at least this far away (or not in the picture) ...
    pub count_opponent_torso: f32,
    /// ... for at least this long, not after a knockdown of the same fighter.
    pub count_min_s: f64,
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
            knockdown_seen_s: 0.5,
            knockdown_gap_s: 0.3,
            knockdown_unseen_s: 1.5,
            stand_torso: 0.5,
            knockdown_strike_s: 3.0,
            knockdown_alone_s: 3.0,
            floor_window_s: 5.0,
            floor_edge: 0.04,
            count_referee_torso: 3.0,
            count_opponent_torso: 5.0,
            count_min_s: 3.0,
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

/// Longest frame step that counts as seen floor contact (longer steps are gaps).
const MAX_STEP_S: f64 = 0.1;

/// An open floor contact of one fighter.
#[derive(Clone, Copy, Debug)]
struct Fall {
    start: f64,
    /// Last frame with floor contact.
    end: f64,
    score_sum: f32,
    n: usize,
    /// Time covered by frames that show the floor contact (bridged gaps excluded).
    seen: f64,
    /// Last time the fighter was seen up before the fall.
    up_before: Option<f64>,
}

/// Floor state of a fighter in one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Floor {
    /// A body point touches the floor (best score of the touching points).
    Down(f32),
    /// Every judged body point is well above the floor.
    Up,
    /// Not judged: no pose, no ankles, not live, or half way.
    Unseen,
}

const FLOOR_POINTS: [usize; 8] = [
    kp::L_KNEE,
    kp::R_KNEE,
    kp::L_WRIST,
    kp::R_WRIST,
    kp::L_HIP,
    kp::R_HIP,
    kp::L_SHOULDER,
    kp::R_SHOULDER,
];

/// Knockdowns: knee, wrist, hip or shoulder of a fighter within `floor_torso`
/// torso lengths above the floor for at least `knockdown_min_s`, inside a round,
/// and actually seen in frames covering `knockdown_seen_s` of it.
/// The floor is the fighter's own lowest ankle in the same frame, so camera pans
/// and zooms do not move it; when his ankles are not seen, lie at the bottom edge
/// of the picture (`floor_edge`) or below his box (both invented by close ups),
/// the frame is not judged.
/// The torso length is the larger of his current one and the median of his last
/// standing frames (`floor_window_s` up to the last one; a lying torso looks short).
/// Frames that are not judged end floor contact only after `knockdown_unseen_s`
/// (television cuts to close ups right after a knockdown), frames that show him
/// up only after `knockdown_gap_s` of them in a row (single pose glitches do not). Without a counting model, a knockdown needs a
/// strike of the opponent in the `knockdown_strike_s` before the fighter was last
/// seen up, or floor contact of at least `knockdown_alone_s` (a slip is short).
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
        let state = |f: &FrameView| -> Floor {
            if !f.in_round {
                return Floor::Up;
            }
            let Some(p) = f.pose[g].as_ref().filter(|_| f.live) else {
                return Floor::Unseen;
            };
            // His last standing frames, however long ago (a knockdown can last).
            let b = stand.partition_point(|s| s.0 < f.t);
            let reference = b.checked_sub(1).and_then(|last| {
                let a = stand.partition_point(|s| s.0 < stand[last].0 - rules.floor_window_s);
                median(&mut stand[a..b].iter().map(|s| s.1).collect::<Vec<_>>())
            });
            let torso = match (reference, r.torso_length(p)) {
                (Some(x), Some(y)) => x.max(y),
                (x, y) => match x.or(y) {
                    Some(t) => t,
                    None => return Floor::Unseen,
                },
            };
            // Invented ankles: at the bottom edge of the picture or below the person's box.
            let below_box =
                |y: f32| f.bbox[g].is_some_and(|b| y > b[1] + b[3] + rules.floor_torso * torso);
            let Some(floor) = ankle_y(r, p).filter(|&y| {
                (f.height <= 0.0 || y < f.height * (1.0 - rules.floor_edge)) && !below_box(y)
            }) else {
                return Floor::Unseen;
            };
            let heights: Vec<(f32, f32)> = FLOOR_POINTS
                .into_iter()
                .filter_map(|i| r.point(p, i).map(|q| ((floor - q.1) / torso, p[i].score)))
                .collect();
            let touch = heights
                .iter()
                .filter(|h| h.0 <= rules.floor_torso)
                .map(|h| h.1)
                .reduce(f32::max);
            match touch {
                Some(c) => Floor::Down(c),
                None if !heights.is_empty() && heights.iter().all(|h| h.0 >= rules.stand_torso) => {
                    Floor::Up
                }
                None => Floor::Unseen,
            }
        };
        let group = if g == 0 { Group::A } else { Group::B };
        let actor = group.other();
        let mut cur: Option<Fall> = None;
        let mut last_up: Option<f64> = None;
        let close = |c: Fall, out: &mut Vec<Knockdown>| {
            if c.end - c.start < rules.knockdown_min_s || c.seen < rules.knockdown_seen_s {
                return;
            }
            let from = c.up_before.unwrap_or(c.start) - rules.knockdown_strike_s;
            let struck = strikes
                .iter()
                .any(|&(t, sg)| sg == actor && t >= from && t <= c.start);
            if struck || c.end - c.start >= rules.knockdown_alone_s {
                out.push(Knockdown {
                    t_video_s: c.start,
                    target: group,
                    actor: struck.then_some(actor),
                    end_s: c.end,
                    confidence: c.score_sum / c.n as f32,
                });
            }
        };
        // Start of the current run of frames showing him up (single glitches do not end a fall).
        let mut up_since: Option<f64> = None;
        let mut prev_t: Option<f64> = None;
        for f in frames {
            let step = prev_t.map_or(0.0, |p| (f.t - p).min(MAX_STEP_S));
            prev_t = Some(f.t);
            match state(f) {
                Floor::Down(score) => {
                    up_since = None;
                    let c = cur.get_or_insert(Fall {
                        start: f.t,
                        end: f.t,
                        score_sum: 0.0,
                        n: 0,
                        seen: 0.0,
                        up_before: last_up,
                    });
                    c.end = f.t;
                    c.score_sum += score;
                    c.n += 1;
                    c.seen += step;
                }
                Floor::Up => {
                    let since = *up_since.get_or_insert(f.t);
                    if let Some(c) = cur
                        && f.t - since >= rules.knockdown_gap_s
                    {
                        close(c, &mut out);
                        cur = None;
                    }
                    last_up = Some(f.t);
                }
                Floor::Unseen => {
                    up_since = None;
                    if let Some(c) = cur
                        && f.t - c.end > rules.knockdown_unseen_s
                    {
                        close(c, &mut out);
                        cur = None;
                    }
                }
            }
        }
        if let Some(c) = cur {
            close(c, &mut out);
        }
    }
    out.sort_by(|a, b| a.t_video_s.total_cmp(&b.t_video_s));
    out
}

/// A standing count: the referee counts `target`, who stays on his feet.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StandingCount {
    pub start_s: f64,
    pub end_s: f64,
    pub target: Group,
    pub confidence: f32,
}

fn box_centre(b: &BoxXywh) -> (f32, f32) {
    (b[0] + b[2] / 2.0, b[1] + b[3] / 2.0)
}

/// Standing counts (Spec 0004d AC-3; a rule until the `event-classifier` exists,
/// without the rhythm of the referee's arm, which needs his pose): inside a round
/// the referee stands within `count_referee_torso` of a standing fighter while the
/// opponent is at least `count_opponent_torso` away or out of the picture, no
/// clinch, for at least `count_min_s`. A count within 20 s after a knockdown of the
/// same fighter belongs to that knockdown.
pub fn standing_counts(
    r: &PoseRules,
    rules: &EventRules,
    frames: &[FrameView],
    knockdowns: &[Knockdown],
) -> Vec<StandingCount> {
    let mut out = Vec::new();
    for g in 0..2 {
        let target = if g == 0 { Group::A } else { Group::B };
        let hit: Vec<Option<f32>> = frames
            .iter()
            .map(|f| {
                if !f.live || !f.in_round || clinch_at(r, rules, f).is_some() {
                    return None;
                }
                let p = f.pose[g].as_ref()?;
                let torso = standing(r, p)?;
                let own = box_centre(&f.bbox[g]?);
                let referee = box_centre(&f.referee?);
                let near = ((own.0 - referee.0).powi(2) + (own.1 - referee.1).powi(2)).sqrt();
                let opponent_far = f.bbox[1 - g].is_none_or(|b| {
                    let o = box_centre(&b);
                    ((own.0 - o.0).powi(2) + (own.1 - o.1).powi(2)).sqrt()
                        >= rules.count_opponent_torso * torso
                });
                (near <= rules.count_referee_torso * torso && opponent_far).then(|| {
                    (p[kp::L_HIP].score
                        + p[kp::R_HIP].score
                        + p[kp::L_ANKLE].score
                        + p[kp::R_ANKLE].score)
                        / 4.0
                })
            })
            .collect();
        for s in spans(frames, &hit, 0.5, rules.count_min_s) {
            let after_knockdown = knockdowns.iter().any(|k| {
                k.target == target && s.start_s >= k.t_video_s && s.start_s <= k.end_s + 20.0
            });
            if !after_knockdown {
                out.push(StandingCount {
                    start_s: s.start_s,
                    end_s: s.end_s,
                    target,
                    confidence: s.confidence,
                });
            }
        }
    }
    out.sort_by(|a, b| a.start_s.total_cmp(&b.start_s));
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
            in_round: true,
            height: 0.0,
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
        assert!(knockdowns(&r, &rules, &frames, &[(-1.0, Group::A)]).is_empty());
        // Half a second on the floor is too short.
        let short: Vec<FrameView> = frames.iter().filter(|f| f.t < 3.5).cloned().collect();
        assert!(knockdowns(&r, &rules, &short, &[(2.5, Group::A)]).is_empty());
    }

    /// Lying on the floor: hips, shoulders, knees and wrists at ankle height.
    fn lying(x: f32) -> Pose {
        let mut p = upright(x);
        for (k, y) in [
            (kp::L_SHOULDER, 395.0),
            (kp::R_SHOULDER, 395.0),
            (kp::L_HIP, 398.0),
            (kp::R_HIP, 398.0),
            (kp::L_KNEE, 399.0),
            (kp::R_KNEE, 399.0),
            (kp::L_WRIST, 390.0),
            (kp::R_WRIST, 390.0),
        ] {
            p[k].y = y;
        }
        p
    }

    #[test]
    fn a_long_knockdown_after_a_cut_counts_without_a_seen_strike() {
        let r = PoseRules::default();
        let rules = EventRules::default();
        // Standing, then a cut (no poses) in which the strike lands, then lying,
        // with a second without ankles in between.
        let mut frames = at(0.0, 3.0, apart_frame);
        frames.extend(at(3.0, 5.0, |t| {
            let mut f = apart_frame(t);
            f.pose = [None, None];
            f
        }));
        frames.extend(at(5.0, 9.0, |t| {
            let mut f = apart_frame(t);
            let mut p = lying(300.0);
            if (6.0..7.0).contains(&t) {
                for k in [kp::L_ANKLE, kp::R_ANKLE] {
                    p[k].score = 0.0;
                }
            }
            // A single pose glitch that looks upright.
            if (7.5..7.54).contains(&t) {
                p = upright(300.0);
            }
            f.pose[1] = Some(p);
            f
        }));
        let k = knockdowns(&r, &rules, &frames, &[]);
        assert_eq!(k.len(), 1);
        assert_eq!(k[0].target, Group::B);
        assert_eq!(k[0].actor, None);
        assert!((k[0].t_video_s - 5.0).abs() < 0.05);
        assert!(k[0].end_s > 8.9);
        // A strike before the cut names the actor.
        let k = knockdowns(&r, &rules, &frames, &[(2.5, Group::A)]);
        assert_eq!(k[0].actor, Some(Group::A)); // Ankles at the bottom edge of the picture (a close up invents them) are no floor.
        let edge: Vec<FrameView> = frames
            .iter()
            .cloned()
            .map(|mut f| {
                f.height = 410.0;
                f
            })
            .collect();
        assert!(knockdowns(&r, &rules, &edge, &[(2.5, Group::A)]).is_empty()); // Ankles below the person's box are invented too.
        let boxed: Vec<FrameView> = frames
            .iter()
            .cloned()
            .map(|mut f| {
                f.bbox[1] = Some([265.0, 300.0, 70.0, 60.0]);
                f
            })
            .collect();
        assert!(knockdowns(&r, &rules, &boxed, &[(2.5, Group::A)]).is_empty());
    }

    #[test]
    fn a_few_floor_frames_between_unseen_ones_are_no_knockdown() {
        let r = PoseRules::default();
        let rules = EventRules::default();
        // Legs hidden behind the apron: almost no judged frames, a knee on the floor
        // in one frame every half second.
        let mut frames = at(0.0, 3.0, apart_frame);
        frames.extend(at(3.0, 5.0, |t| {
            let mut f = apart_frame(t);
            f.pose[1] = (((t - 3.0) * 30.0).round() as i64 % 15 == 0).then(|| down(300.0));
            f
        }));
        assert!(knockdowns(&r, &rules, &frames, &[(2.5, Group::A)]).is_empty());
    }

    #[test]
    fn referee_in_front_of_a_standing_fighter_for_three_seconds_is_a_count() {
        let r = PoseRules::default();
        let rules = EventRules::default();
        // B stands at x 300 (torso 100), the referee right in front of him, A far away.
        let count = |t: f64| {
            let mut f = apart_frame(t);
            f.pose[0] = Some(upright(1000.0));
            f.bbox[0] = Some([965.0, 40.0, 70.0, 370.0]);
            f.referee = Some([340.0, 40.0, 60.0, 370.0]);
            f
        };
        let frames = at(0.0, 4.0, count);
        let c = standing_counts(&r, &rules, &frames, &[]);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].target, Group::B);
        // Two seconds are too short; right after a knockdown of B it is that knockdown's count.
        assert!(standing_counts(&r, &rules, &at(0.0, 2.0, count), &[]).is_empty());
        let kd = Knockdown {
            t_video_s: -5.0,
            target: Group::B,
            actor: Some(Group::A),
            end_s: -3.0,
            confidence: 0.9,
        };
        assert!(standing_counts(&r, &rules, &frames, &[kd]).is_empty());
        // With the opponent close by (a normal exchange next to the referee) it is no count.
        let close = |t: f64| {
            let mut f = apart_frame(t);
            f.referee = Some([340.0, 40.0, 60.0, 370.0]);
            f
        };
        assert!(standing_counts(&r, &rules, &at(0.0, 4.0, close), &[]).is_empty());
    }

    #[test]
    fn sitting_in_the_break_is_never_a_knockdown() {
        let r = PoseRules::default();
        let rules = EventRules::default();
        let frames = at(0.0, 20.0, |t| {
            let mut f = apart_frame(t);
            f.pose[1] = Some(lying(300.0));
            f.in_round = false;
            f
        });
        assert!(knockdowns(&r, &rules, &frames, &[(0.5, Group::A)]).is_empty());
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
