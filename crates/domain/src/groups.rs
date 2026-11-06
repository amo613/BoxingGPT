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

/// Thresholds of the group rules (section `[groups]` of `analysis.toml`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupRules {
    /// A fighter switches group only when the other group is closer by this much…
    pub switch_margin: f32,
    /// …for this long.
    pub switch_hold_s: f64,
    /// Time constant of the running group centroids.
    pub centroid_window_s: f64,
    /// Centroids closer than this make the groups ambiguous.
    pub ambiguous_below: f32,
    /// A fighter farther than this from both centroids is foreign…
    pub foreign_above: f32,
    /// …and a foreign fighter for this long suggests several bouts in one video.
    pub foreign_hold_s: f64,
    /// Both fighters must be visible together this long in the first chunk.
    pub init_both_visible_s: f64,
}

impl Default for GroupRules {
    fn default() -> Self {
        Self {
            switch_margin: 0.1,
            switch_hold_s: 0.5,
            centroid_window_s: 60.0,
            ambiguous_below: 0.2,
            foreign_above: 0.5,
            foreign_hold_s: 30.0,
            init_both_visible_s: 1.0,
        }
    }
}

#[derive(Clone, Debug)]
struct TrackGroup {
    group: Group,
    pending_since: Option<f64>,
    foreign_since: Option<f64>,
}

/// One fighter seen in a frame.
#[derive(Clone, Debug)]
pub struct FighterObs<'a> {
    pub track: u64,
    pub appearance: &'a Appearance,
}

/// Result of assigning one fighter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Assigned {
    pub track: u64,
    pub group: Group,
    /// Distance to the centroid of the assigned group, if comparable.
    pub distance: Option<f32>,
}

/// Assigns fighters to groups A and B frame by frame with hysteresis and
/// running centroids.
#[derive(Clone, Debug)]
pub struct GroupTracker {
    rules: GroupRules,
    centroids: [Centroid; 2],
    tracks: HashMap<u64, TrackGroup>,
    last_t: Option<f64>,
    /// Set once a fighter stayed foreign for `foreign_hold_s`.
    pub multiple_bouts_suspected: bool,
}

const UNKNOWN_DISTANCE: f32 = 0.5;

impl GroupTracker {
    /// Start from the two initial centroids (A first).
    pub fn new(rules: GroupRules, a: Centroid, b: Centroid) -> Self {
        Self {
            rules,
            centroids: [a, b],
            tracks: HashMap::new(),
            last_t: None,
            multiple_bouts_suspected: false,
        }
    }

    /// Current centroids (A, B).
    pub fn centroids(&self) -> &[Centroid; 2] {
        &self.centroids
    }

    /// Whether the two centroids are too close to tell the groups apart.
    pub fn ambiguous(&self) -> bool {
        distance(&self.centroids[0].appearance, &self.centroids[1].appearance)
            .is_some_and(|d| d < self.rules.ambiguous_below)
    }

    fn dist(&self, a: &Appearance, g: Group) -> Option<f32> {
        distance(a, &self.centroids[g.index()].appearance)
    }

    fn hold(&mut self, track: u64, t: f64, proposal: Group, margin: f32, fallback: Group) -> Group {
        let rules = self.rules.clone();
        let entry = self.tracks.entry(track).or_insert(TrackGroup {
            group: fallback,
            pending_since: None,
            foreign_since: None,
        });
        if proposal == entry.group || margin < rules.switch_margin {
            entry.pending_since = None;
            return entry.group;
        }
        let since = *entry.pending_since.get_or_insert(t);
        if t - since >= rules.switch_hold_s {
            entry.group = proposal;
            entry.pending_since = None;
        }
        entry.group
    }

    /// Assign the fighters seen at time `t` (seconds, increasing).
    pub fn assign(&mut self, t: f64, fighters: &[FighterObs<'_>]) -> Vec<Assigned> {
        let dt = self.last_t.map_or(0.0, |l| (t - l).max(0.0));
        self.last_t = Some(t);
        let d = |s: &Self, a: &Appearance, g: Group| s.dist(a, g).unwrap_or(UNKNOWN_DISTANCE);
        let mut out = Vec::with_capacity(fighters.len());
        match fighters {
            [] => {}
            [one] => {
                let (da, db) = (
                    d(self, one.appearance, Group::A),
                    d(self, one.appearance, Group::B),
                );
                let proposal = if da <= db { Group::A } else { Group::B };
                let g = self.hold(one.track, t, proposal, (da - db).abs(), proposal);
                out.push(Assigned {
                    track: one.track,
                    group: g,
                    distance: self.dist(one.appearance, g),
                });
            }
            [f0, f1, ..] => {
                let keep = d(self, f0.appearance, Group::A) + d(self, f1.appearance, Group::B);
                let swap = d(self, f0.appearance, Group::B) + d(self, f1.appearance, Group::A);
                let p0 = if keep <= swap { Group::A } else { Group::B };
                let margin = (keep - swap).abs() / 2.0;
                let known0 = self.tracks.get(&f0.track).map(|s| s.group);
                let known1 = self.tracks.get(&f1.track).map(|s| s.group);
                let g0 = match (known0, known1) {
                    (Some(a), Some(b)) if a != b => self.hold(f0.track, t, p0, margin, p0),
                    (Some(a), _) => self.hold(f0.track, t, p0, margin, a),
                    (None, Some(b)) => b.other(),
                    (None, None) => p0,
                };
                for (f, g) in [(f0, g0), (f1, g0.other())] {
                    let st = self.tracks.entry(f.track).or_insert(TrackGroup {
                        group: g,
                        pending_since: None,
                        foreign_since: None,
                    });
                    st.group = g;
                    if f.track == f0.track {
                        continue;
                    }
                    st.pending_since = None;
                }
                out.push(Assigned {
                    track: f0.track,
                    group: g0,
                    distance: self.dist(f0.appearance, g0),
                });
                out.push(Assigned {
                    track: f1.track,
                    group: g0.other(),
                    distance: self.dist(f1.appearance, g0.other()),
                });
            }
        }
        let w = (dt / self.rules.centroid_window_s) as f32;
        for (a, f) in out.iter().zip(fighters.iter()) {
            let foreign = match (
                self.dist(f.appearance, Group::A),
                self.dist(f.appearance, Group::B),
            ) {
                (Some(x), Some(y)) => x.min(y) > self.rules.foreign_above,
                _ => false,
            };
            if let Some(st) = self.tracks.get_mut(&a.track) {
                if foreign {
                    let since = *st.foreign_since.get_or_insert(t);
                    if t - since >= self.rules.foreign_hold_s {
                        self.multiple_bouts_suspected = true;
                    }
                } else {
                    st.foreign_since = None;
                }
            }
            if !foreign && !f.appearance.is_empty() {
                self.centroids[a.group.index()].update(f.appearance, w);
            }
        }
        out
    }
}

/// Thresholds of the stance rule (section `[groups]` of `analysis.toml`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StanceRules {
    /// Majority window of the per frame votes.
    pub window_s: f64,
    /// A new stance holds only after the majority differed this long.
    pub switch_hold_s: f64,
}

impl Default for StanceRules {
    fn default() -> Self {
        Self {
            window_s: 2.0,
            switch_hold_s: 1.0,
        }
    }
}

/// Per frame stance vote: orthodox when the left ankle is closer to the opponent.
pub fn stance_vote(own: &Pose, opponent: &Pose, pr: &PoseRules) -> Option<Stance> {
    let c = pr.centre(opponent)?;
    let l = pr.point(own, kp::L_ANKLE)?;
    let r = pr.point(own, kp::R_ANKLE)?;
    Some(if dist(l, c) < dist(r, c) {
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

    fn tracker() -> GroupTracker {
        GroupTracker::new(
            GroupRules::default(),
            Centroid { appearance: app(0) },
            Centroid {
                appearance: app(10),
            },
        )
    }

    #[test]
    fn assigns_by_appearance() {
        let mut t = tracker();
        let (a, b) = (app(0), app(10));
        let r = t.assign(
            0.0,
            &[
                FighterObs {
                    track: 7,
                    appearance: &b,
                },
                FighterObs {
                    track: 8,
                    appearance: &a,
                },
            ],
        );
        assert_eq!(r[0].group, Group::B);
        assert_eq!(r[1].group, Group::A);
    }

    #[test]
    fn switch_needs_hold_time() {
        let mut t = tracker();
        let (a, b) = (app(0), app(10));
        t.assign(
            0.0,
            &[FighterObs {
                track: 1,
                appearance: &a,
            }],
        );
        // Track 1 now looks like B: stays A until 0.5 s have passed.
        assert_eq!(
            t.assign(
                0.1,
                &[FighterObs {
                    track: 1,
                    appearance: &b
                }]
            )[0]
            .group,
            Group::A
        );
        assert_eq!(
            t.assign(
                0.4,
                &[FighterObs {
                    track: 1,
                    appearance: &b
                }]
            )[0]
            .group,
            Group::A
        );
        assert_eq!(
            t.assign(
                0.7,
                &[FighterObs {
                    track: 1,
                    appearance: &b
                }]
            )[0]
            .group,
            Group::B
        );
    }

    #[test]
    fn two_fighters_never_share_a_group() {
        let mut t = tracker();
        let a = app(0);
        let r = t.assign(
            0.0,
            &[
                FighterObs {
                    track: 1,
                    appearance: &a,
                },
                FighterObs {
                    track: 2,
                    appearance: &a,
                },
            ],
        );
        assert_ne!(r[0].group, r[1].group);
    }

    #[test]
    fn stance_switch_waits() {
        let mut s = StanceTracker::new(StanceRules::default());
        for i in 0..30 {
            s.update(i as f64 / 10.0, Some(Stance::Orthodox));
        }
        assert_eq!(s.current(), Some(Stance::Orthodox));
        let mut t = 3.0;
        while t < 4.0 {
            s.update(t, Some(Stance::Southpaw));
            t += 0.1;
        }
        // Majority flips after ~1 s, the switch needs one more second.
        assert_eq!(s.current(), Some(Stance::Orthodox));
        while t < 6.5 {
            s.update(t, Some(Stance::Southpaw));
            t += 0.1;
        }
        assert_eq!(s.current(), Some(Stance::Southpaw));
    }
}
