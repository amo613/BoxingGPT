//! Roles (fighter, referee, other), fighter groups A and B, and stance.

use std::collections::{HashMap, VecDeque};

use serde::{Deserialize, Serialize};

use crate::appearance::{Appearance, Centroid, distance};
use crate::events::{Group, Stance};
use crate::keypoints::kp;
use crate::pose::{Pose, PoseRules, dist};

/// Role of a tracked person.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Fighter,
    Referee,
    Other,
}

impl Role {
    /// Numeric code stored in NPZ files (0 other, 1 fighter, 2 referee).
    pub fn code(self) -> i8 {
        match self {
            Self::Other => 0,
            Self::Fighter => 1,
            Self::Referee => 2,
        }
    }
}

/// Thresholds of the role rules (section `[groups]` of `analysis.toml`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RoleRules {
    /// Guard: both wrists within this many torso lengths of the own head.
    pub guard_wrist_to_head_max: f32,
    /// Facing: |cos| between shoulder line and the line to the other person at least this.
    pub facing_cos_min: f32,
    /// Near: distance to the other person below this many torso lengths.
    pub near_distance_max: f32,
    /// Box score is averaged over this window.
    pub window_s: f64,
    /// Fighters are the two tracks with the highest box score from this value.
    pub fighter_min_score: f32,
    /// A referee has a box score below this value.
    pub referee_max_score: f32,
    /// A referee moves between both fighters at least once per this many seconds.
    pub referee_between_every_s: f64,
}

impl Default for RoleRules {
    fn default() -> Self {
        Self {
            guard_wrist_to_head_max: 1.5,
            facing_cos_min: 0.5,
            near_distance_max: 6.0,
            window_s: 1.0,
            fighter_min_score: 1.5,
            referee_max_score: 1.0,
            referee_between_every_s: 60.0,
        }
    }
}

/// The three box score parts of one person in one frame: guard, facing the
/// other person, near the other person.
pub fn box_parts(own: &Pose, other: Option<&Pose>, rules: &RoleRules, pr: &PoseRules) -> [bool; 3] {
    let torso = pr.torso_length(own);
    let guard = (|| {
        let torso = torso?;
        let (_, hip_y) = pr.hip_mid(own)?;
        let head = pr.head(own)?;
        let lw = pr.point(own, kp::L_WRIST)?;
        let rw = pr.point(own, kp::R_WRIST)?;
        Some(
            lw.1 < hip_y
                && rw.1 < hip_y
                && dist(lw, head) <= rules.guard_wrist_to_head_max * torso
                && dist(rw, head) <= rules.guard_wrist_to_head_max * torso,
        )
    })()
    .unwrap_or(false);
    let (facing, near) = (|| {
        let other = other?;
        let c_own = pr.centre(own)?;
        let c_other = pr.centre(other)?;
        let (lx, ly) = pr.point(own, kp::L_SHOULDER)?;
        let (rx, ry) = pr.point(own, kp::R_SHOULDER)?;
        let (sx, sy) = (rx - lx, ry - ly);
        let (cx, cy) = (c_other.0 - c_own.0, c_other.1 - c_own.1);
        let ns = (sx * sx + sy * sy).sqrt();
        let nc = (cx * cx + cy * cy).sqrt();
        let facing =
            ns > 0.0 && nc > 0.0 && ((sx * cx + sy * cy) / (ns * nc)).abs() >= rules.facing_cos_min;
        let near = torso.is_some_and(|t| nc < rules.near_distance_max * t);
        Some((facing, near))
    })()
    .unwrap_or((false, false));
    [guard, facing, near]
}

/// Rules of the identity assignment (section `[groups.assign]` of `analysis.toml`).
///
/// Every candidate gets a cost per group: weighted colour distance (HSV
/// histograms) plus re identification distance (`1 - cos` to the group's
/// prototype) plus a penalty for a low box score. Costs are smoothed per track,
/// a group stays empty when no candidate is cheap enough, and prototypes learn
/// only from clear frames, so a swap never teaches the wrong appearance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupRules {
    pub hsv_weight: f32,
    pub reid_weight: f32,
    /// Weight of `(4 - box score) / 4`.
    pub score_weight: f32,
    /// Weight of `1 - boxer probability` (re identification model with a boxer head).
    pub role_weight: f32,
    /// Below this boxer probability a person is never a fighter.
    pub role_min: f32,
    /// A group takes a candidate only below this cost.
    pub accept: f32,
    /// A person whose re identification distance to both prototypes exceeds
    /// this is never a fighter (referee, coach, crowd).
    pub reid_reject: f32,
    /// Time constant of the per track cost smoothing.
    pub smooth_s: f64,
    /// Cost bonus for staying in the group of the previous frame.
    pub stay_bonus: f32,
    /// Prototypes learn from a fighter whose own cost is below this…
    pub update_max: f32,
    /// …and whose cost for the other group is higher by at least this.
    pub update_margin: f32,
    /// Time constant of the prototype update.
    pub centroid_window_s: f64,
    /// Colour centroids closer than this make the groups ambiguous.
    pub ambiguous_below: f32,
    /// A boxing person rejected for this long suggests several bouts in one video.
    pub foreign_hold_s: f64,
    /// Both fighters must be visible together this long in the first chunk.
    pub init_both_visible_s: f64,
}

impl Default for GroupRules {
    fn default() -> Self {
        Self {
            hsv_weight: 1.0,
            reid_weight: 1.0,
            score_weight: 0.3,
            role_weight: 0.5,
            role_min: 0.2,
            accept: 1.0,
            reid_reject: 0.6,
            smooth_s: 0.4,
            stay_bonus: 0.05,
            update_max: 0.6,
            update_margin: 0.15,
            centroid_window_s: 60.0,
            ambiguous_below: 0.2,
            foreign_hold_s: 30.0,
            init_both_visible_s: 1.0,
        }
    }
}

/// One person that may be a fighter in a frame.
#[derive(Clone, Debug)]
pub struct Candidate<'a> {
    pub track: u64,
    pub appearance: &'a Appearance,
    /// L2 normalised re identification embedding of the track, if sampled recently.
    pub reid: Option<&'a [f32]>,
    /// Box score 0 to 4.
    pub score: f32,
    /// Probability that the person is a boxer (smoothed per track), if known.
    pub boxer: Option<f32>,
}

/// Cosine distance of two L2 normalised vectors.
pub fn cos_distance(a: &[f32], b: &[f32]) -> f32 {
    1.0 - a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>()
}

fn normalise(v: &mut [f32]) {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
    for x in v.iter_mut() {
        *x /= n;
    }
}

/// Mean of L2 normalised vectors, normalised again (`None` without any).
pub fn mean_embedding<'a>(items: impl IntoIterator<Item = &'a [f32]>) -> Option<Vec<f32>> {
    let mut sum: Option<Vec<f32>> = None;
    for v in items {
        match sum.as_mut() {
            None => sum = Some(v.to_vec()),
            Some(s) => {
                for (a, b) in s.iter_mut().zip(v) {
                    *a += b;
                }
            }
        }
    }
    sum.map(|mut s| {
        normalise(&mut s);
        s
    })
}

#[derive(Clone, Debug)]
struct Smoothed {
    t: f64,
    cost: [Option<f32>; 2],
}

/// Assigns at most one candidate to each group per frame.
#[derive(Clone, Debug)]
pub struct IdentityTracker {
    rules: GroupRules,
    hsv: [Centroid; 2],
    reid: [Option<Vec<f32>>; 2],
    smooth: HashMap<u64, Smoothed>,
    last: [Option<u64>; 2],
    last_t: Option<f64>,
    foreign_since: Option<f64>,
    /// Set once a boxing person stayed foreign for `foreign_hold_s`.
    pub multiple_bouts_suspected: bool,
}

impl IdentityTracker {
    /// Start from the colour centroids and re identification prototypes of A and B.
    pub fn new(rules: GroupRules, hsv: [Centroid; 2], reid: [Option<Vec<f32>>; 2]) -> Self {
        Self {
            rules,
            hsv,
            reid,
            smooth: HashMap::new(),
            last: [None, None],
            last_t: None,
            foreign_since: None,
            multiple_bouts_suspected: false,
        }
    }

    /// Whether the two colour centroids are too close to tell the groups apart.
    pub fn ambiguous(&self) -> bool {
        distance(&self.hsv[0].appearance, &self.hsv[1].appearance)
            .is_some_and(|d| d < self.rules.ambiguous_below)
    }

    /// Re identification distance of a candidate to the nearer prototype.
    fn reid_near(&self, c: &Candidate<'_>) -> Option<f32> {
        let e = c.reid?;
        self.reid
            .iter()
            .flatten()
            .map(|p| cos_distance(e, p))
            .reduce(f32::min)
    }

    /// Unsmoothed cost of a candidate for group `g`; `None` when it can never be a fighter.
    pub fn cost(&self, c: &Candidate<'_>, g: Group) -> Option<f32> {
        let r = &self.rules;
        if self.reid_near(c).is_some_and(|d| d > r.reid_reject)
            || c.boxer.is_some_and(|b| b < r.role_min)
        {
            return None;
        }
        let d_hsv = distance(c.appearance, &self.hsv[g.index()].appearance);
        let d_reid = match (c.reid, &self.reid[g.index()]) {
            (Some(e), Some(p)) => Some(cos_distance(e, p)),
            _ => None,
        };
        let app = match (d_hsv, d_reid) {
            (Some(h), Some(e)) => r.hsv_weight * h + r.reid_weight * e,
            (Some(h), None) => (r.hsv_weight + r.reid_weight) * h,
            (None, Some(e)) => (r.hsv_weight + r.reid_weight) * e,
            (None, None) => return None,
        };
        let role = c.boxer.map_or(0.0, |b| r.role_weight * (1.0 - b));
        Some(app + role + r.score_weight * (4.0 - c.score.clamp(0.0, 4.0)) / 4.0)
    }

    /// Assign the candidates of time `t` (seconds, increasing): per group the
    /// index of its candidate, if any.
    pub fn assign(&mut self, t: f64, cands: &[Candidate<'_>]) -> [Option<usize>; 2] {
        let dt = self.last_t.map_or(0.0, |l| (t - l).max(0.0));
        self.last_t = Some(t);
        let r = self.rules.clone();
        // Per track smoothed costs.
        let costs: Vec<[Option<f32>; 2]> = cands
            .iter()
            .map(|c| {
                let raw = [self.cost(c, Group::A), self.cost(c, Group::B)];
                let s = self
                    .smooth
                    .entry(c.track)
                    .or_insert(Smoothed { t, cost: raw });
                let a = if t - s.t > 2.0 * r.smooth_s {
                    1.0
                } else {
                    (1.0 - (-(t - s.t) / r.smooth_s).exp()) as f32
                };
                for (c, n) in s.cost.iter_mut().zip(raw) {
                    *c = match (*c, n) {
                        (Some(o), Some(n)) => Some(o + a * (n - o)),
                        (_, n) => n,
                    };
                }
                s.t = t;
                let mut out = s.cost;
                for (k, g) in out.iter_mut().enumerate() {
                    if self.last[k] == Some(c.track) {
                        *g = g.map(|v| v - r.stay_bonus);
                    }
                }
                out
            })
            .collect();
        // Best assignment: each group one candidate or empty (at the cost `accept`).
        let n = cands.len();
        let mut best = (2.0 * r.accept, [None, None]);
        for i in 0..=n {
            for j in 0..=n {
                if i < n && i == j {
                    continue;
                }
                let ca = if i < n { costs[i][0] } else { Some(r.accept) };
                let cb = if j < n { costs[j][1] } else { Some(r.accept) };
                let (Some(ca), Some(cb)) = (ca, cb) else {
                    continue;
                };
                if (i < n && ca > r.accept) || (j < n && cb > r.accept) {
                    continue;
                }
                if ca + cb < best.0 {
                    best = (ca + cb, [(i < n).then_some(i), (j < n).then_some(j)]);
                }
            }
        }
        let pick = best.1;
        self.last = [
            pick[0].map(|i| cands[i].track),
            pick[1].map(|j| cands[j].track),
        ];
        // Prototypes learn only from clear frames with both fighters.
        let w = (dt / r.centroid_window_s) as f32;
        if let [Some(i), Some(j)] = pick {
            for (g, k) in [(0usize, i), (1usize, j)] {
                let own = self.cost(&cands[k], if g == 0 { Group::A } else { Group::B });
                let other = self.cost(&cands[k], if g == 0 { Group::B } else { Group::A });
                if let (Some(o), Some(x)) = (own, other)
                    && o < r.update_max
                    && x - o > r.update_margin
                {
                    self.hsv[g].update(cands[k].appearance, w);
                    if let (Some(e), Some(p)) = (cands[k].reid, self.reid[g].as_mut()) {
                        for (a, b) in p.iter_mut().zip(e) {
                            *a = (1.0 - w) * *a + w * b;
                        }
                        normalise(p);
                    }
                }
            }
        }
        // A boxing person that is rejected for long suggests another bout.
        let foreign = cands
            .iter()
            .any(|c| c.score >= 3.0 && self.reid_near(c).is_some_and(|d| d > r.reid_reject));
        if foreign {
            let since = *self.foreign_since.get_or_insert(t);
            if t - since >= r.foreign_hold_s {
                self.multiple_bouts_suspected = true;
            }
        } else {
            self.foreign_since = None;
        }
        pick
    }
}

/// Thresholds of the stance rule (section `[groups.stance]` of `analysis.toml`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StanceRules {
    /// Majority window of the per frame votes.
    pub window_s: f64,
    /// A new stance holds only after the majority differed this long.
    pub switch_hold_s: f64,
    /// Votes needed before the first stance is set.
    pub min_votes: usize,
    /// The feet must differ by this many torso lengths along the line to the opponent.
    pub min_margin: f32,
    /// The fighters must stand at least this many torso lengths apart…
    pub min_distance: f32,
    /// …and the line between them must be at least this horizontal (|cos| to the x axis).
    pub min_side_view: f32,
}

impl Default for StanceRules {
    fn default() -> Self {
        Self {
            window_s: 4.0,
            switch_hold_s: 3.0,
            min_votes: 10,
            min_margin: 0.15,
            min_distance: 1.0,
            min_side_view: 0.6,
        }
    }
}

/// Per frame stance vote: orthodox when the left ankle lies farther along the
/// line from the own hip centre to the opponent's; no vote in a clinch, when
/// the camera looks along that line, or when the feet are level.
pub fn stance_vote(
    own: &Pose,
    opponent: &Pose,
    pr: &PoseRules,
    rules: &StanceRules,
) -> Option<Stance> {
    let o = pr.hip_mid(own)?;
    let c = pr.hip_mid(opponent)?;
    let tl = pr.torso_length(own)?;
    let (dx, dy) = (c.0 - o.0, c.1 - o.1);
    let d = (dx * dx + dy * dy).sqrt();
    if d < rules.min_distance * tl || (dx.abs() / d.max(1e-6)) < rules.min_side_view {
        return None;
    }
    let (ux, uy) = (dx / d, dy / d);
    let l = pr.point(own, kp::L_ANKLE)?;
    let r = pr.point(own, kp::R_ANKLE)?;
    let along = |p: (f32, f32)| ((p.0 - o.0) * ux + (p.1 - o.1) * uy) / tl;
    let diff = along(l) - along(r);
    if diff.abs() < rules.min_margin {
        return None;
    }
    Some(if diff > 0.0 {
        Stance::Orthodox
    } else {
        Stance::Southpaw
    })
}

/// Running stance of one group.
#[derive(Clone, Debug, Default)]
pub struct StanceTracker {
    rules: StanceRules,
    votes: VecDeque<(f64, Stance)>,
    current: Option<Stance>,
    differ_since: Option<f64>,
}

impl StanceTracker {
    /// New tracker without history.
    pub fn new(rules: StanceRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// Current stance (the last known one when ankles are missing).
    pub fn current(&self) -> Option<Stance> {
        self.current
    }

    /// Add the vote of time `t` (or none when ankles are missing) and return the stance.
    pub fn update(&mut self, t: f64, vote: Option<Stance>) -> Option<Stance> {
        if let Some(v) = vote {
            self.votes.push_back((t, v));
        }
        while self
            .votes
            .front()
            .is_some_and(|(vt, _)| t - vt > self.rules.window_s)
        {
            self.votes.pop_front();
        }
        if vote.is_none() {
            return self.current;
        }
        if self.current.is_none() && self.votes.len() < self.rules.min_votes {
            return None;
        }
        let orth = self
            .votes
            .iter()
            .filter(|(_, v)| *v == Stance::Orthodox)
            .count();
        let majority = if orth * 2 >= self.votes.len() {
            Stance::Orthodox
        } else {
            Stance::Southpaw
        };
        match self.current {
            None => self.current = Some(majority),
            Some(c) if c == majority => self.differ_since = None,
            Some(_) => {
                let since = *self.differ_since.get_or_insert(t);
                if t - since >= self.rules.switch_hold_s {
                    self.current = Some(majority);
                    self.differ_since = None;
                }
            }
        }
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::{HIST_LEN, Hist};

    fn app(i: usize) -> Appearance {
        let mut h: Hist = [0.0; HIST_LEN];
        h[i] = 1.0;
        Appearance {
            shorts: Some(h),
            gloves: None,
            torso: None,
        }
    }

    fn tracker() -> IdentityTracker {
        IdentityTracker::new(
            GroupRules::default(),
            [
                Centroid { appearance: app(0) },
                Centroid {
                    appearance: app(10),
                },
            ],
            [Some(vec![1.0, 0.0, 0.0]), Some(vec![0.0, 1.0, 0.0])],
        )
    }

    fn cand<'a>(track: u64, a: &'a Appearance, e: &'a [f32]) -> Candidate<'a> {
        Candidate {
            track,
            appearance: a,
            reid: Some(e),
            score: 4.0,
            boxer: None,
        }
    }

    #[test]
    fn assigns_by_appearance() {
        let mut t = tracker();
        let (a, b) = (app(0), app(10));
        let (ea, eb) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let r = t.assign(0.0, &[cand(7, &b, &eb), cand(8, &a, &ea)]);
        assert_eq!(r, [Some(1), Some(0)]);
    }

    #[test]
    fn rejects_a_stranger() {
        let mut t = tracker();
        let (a, x) = (app(0), app(20));
        let (ea, ex) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let r = t.assign(0.0, &[cand(1, &a, &ea), cand(2, &x, &ex)]);
        assert_eq!(r, [Some(0), None]);
    }

    #[test]
    fn swap_needs_time() {
        let mut t = tracker();
        let (a, b) = (app(0), app(10));
        let (ea, eb) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        t.assign(0.0, &[cand(1, &a, &ea), cand(2, &b, &eb)]);
        // The tracks swap appearance: one frame later the smoothed costs still hold…
        let r = t.assign(0.04, &[cand(1, &b, &eb), cand(2, &a, &ea)]);
        assert_eq!(r, [Some(0), Some(1)]);
        // …after a second the assignment follows the appearance.
        let mut r = r;
        let mut time = 0.04;
        while time < 1.0 {
            time += 0.04;
            r = t.assign(time, &[cand(1, &b, &eb), cand(2, &a, &ea)]);
        }
        assert_eq!(r, [Some(1), Some(0)]);
    }

    #[test]
    fn two_groups_never_share_a_candidate() {
        let mut t = tracker();
        let a = app(0);
        let ea = [1.0, 0.0, 0.0];
        let r = t.assign(0.0, &[cand(1, &a, &ea)]);
        assert!(r[0] != r[1] || r[0].is_none());
    }

    #[test]
    fn first_stance_needs_votes() {
        let mut s = StanceTracker::new(StanceRules::default());
        for i in 0..5 {
            s.update(i as f64 / 10.0, Some(Stance::Southpaw));
        }
        assert_eq!(s.current(), None);
    }

    #[test]
    fn stance_switch_waits() {
        let mut s = StanceTracker::new(StanceRules::default());
        for i in 0..30 {
            s.update(i as f64 / 10.0, Some(Stance::Orthodox));
        }
        assert_eq!(s.current(), Some(Stance::Orthodox));
        let mut t = 3.0;
        while t < 6.5 {
            s.update(t, Some(Stance::Southpaw));
            t += 0.1;
        }
        // The 4 s majority flips after ~2 s, the switch needs 3 s more.
        assert_eq!(s.current(), Some(Stance::Orthodox));
        while t < 9.0 {
            s.update(t, Some(Stance::Southpaw));
            t += 0.1;
        }
        assert_eq!(s.current(), Some(Stance::Southpaw));
    }
}
