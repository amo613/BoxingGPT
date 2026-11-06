//! Rule based round finding of the first slice: a state per second, rounds
//! as runs of fighting, snapped to gongs and pulled to the scheduled length.

use serde::{Deserialize, Serialize};

/// State of one second.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecondState {
    Fighting,
    Break,
    Unclear,
}

/// Observations of one second, computed by the worker from groups and pose.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SecondObs {
    /// Both fighters were in the picture (most of the second).
    pub both_visible: bool,
    /// Median distance of the fighters in torso lengths.
    pub distance_torso: Option<f32>,
    /// Faster fighter's speed in torso lengths per second (camera compensated).
    pub max_speed_torso: Option<f32>,
    /// A fighter sat (hip below knee height plus margin).
    pub sitting: bool,
    /// Additional people in the ring besides fighters and referee.
    pub extra_persons: usize,
    /// Share of the second in segments other than the ring view.
    pub off_ring_share: f32,
}

/// Thresholds of the round rules (section `[rounds]` of `analysis.toml`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RoundRules {
    pub fight_distance_max_torso: f32,
    pub move_speed_min_torso: f32,
    pub break_distance_min_torso: f32,
    pub break_distance_hold_s: usize,
    pub sitting_margin_torso: f32,
    pub extra_persons_min: usize,
    pub off_ring_share_min: f32,
    /// Round length when neither the bout nor the rule set gives one.
    pub default_round_length_s: f64,
    /// An end within this many seconds of start plus length is pulled onto it.
    pub length_pull_s: f64,
    /// Boundaries snap to gong candidates within this many seconds.
    pub gong_snap_s: f64,
    /// Stretches without fighting (break or unclear) shorter than this stay inside
    /// the round (clinches, counts, cuts); longer ones end it.
    pub min_break_s: usize,
    /// Rounds shorter than this are dropped.
    pub min_round_s: usize,
}

impl Default for RoundRules {
    fn default() -> Self {
        Self {
            fight_distance_max_torso: 6.0,
            move_speed_min_torso: 0.3,
            break_distance_min_torso: 8.0,
            break_distance_hold_s: 20,
            sitting_margin_torso: 0.2,
            extra_persons_min: 2,
            off_ring_share_min: 0.5,
            default_round_length_s: 180.0,
            length_pull_s: 15.0,
            gong_snap_s: 3.0,
            min_break_s: 30,
            min_round_s: 30,
        }
    }
}

/// State per second from the observations.
pub fn classify_seconds(obs: &[SecondObs], rules: &RoundRules) -> Vec<SecondState> {
    let far: Vec<bool> = obs
        .iter()
        .map(|o| {
            o.distance_torso
                .is_some_and(|d| d > rules.break_distance_min_torso)
        })
        .collect();
    // Seconds inside a run of at least `break_distance_hold_s` far seconds count as break.
    let mut far_break = vec![false; obs.len()];
    let mut i = 0;
    while i < far.len() {
        if !far[i] {
            i += 1;
            continue;
        }
        let start = i;
        while i < far.len() && far[i] {
            i += 1;
        }
        if i - start >= rules.break_distance_hold_s {
            far_break[start..i].iter_mut().for_each(|b| *b = true);
        }
    }
    obs.iter()
        .zip(far_break)
        .map(|(o, far_break)| {
            if far_break
                || o.sitting
                || o.extra_persons >= rules.extra_persons_min
                || o.off_ring_share > rules.off_ring_share_min
            {
                SecondState::Break
            } else if o.both_visible
                && o.distance_torso
                    .is_some_and(|d| d < rules.fight_distance_max_torso)
                && o.max_speed_torso
                    .is_some_and(|s| s >= rules.move_speed_min_torso)
            {
                SecondState::Fighting
            } else {
                SecondState::Unclear
            }
        })
        .collect()
}

/// A found round in video seconds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RoundSeg {
    pub round: u32,
    pub start_s: f64,
    pub end_s: f64,
    /// Start snapped to a gong.
    pub start_gong: bool,
    /// End snapped to a gong.
    pub end_gong: bool,
}

fn snap(t: f64, gongs: &[f64], within: f64) -> Option<f64> {
    gongs
        .iter()
        .copied()
        .filter(|g| (g - t).abs() <= within)
        .min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()))
}

/// Rounds from the per second states (second `i` covers `t0 + i` to `t0 + i + 1`).
pub fn build_rounds(
    states: &[SecondState],
    t0: f64,
    gongs: &[f64],
    round_length_s: Option<f64>,
    rules: &RoundRules,
) -> Vec<RoundSeg> {
    // Runs between breaks of at least `min_break_s` seconds.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut start: Option<usize> = None;
    let mut last_fight: Option<usize> = None;
    let mut break_len = 0usize;
    for (i, s) in states.iter().enumerate() {
        match s {
            SecondState::Fighting => {
                if start.is_none() {
                    start = Some(i);
                }
                last_fight = Some(i);
                break_len = 0;
            }
            SecondState::Break | SecondState::Unclear => {
                break_len += 1;
                if break_len >= rules.min_break_s
                    && let (Some(s0), Some(lf)) = (start.take(), last_fight.take())
                {
                    runs.push((s0, lf + 1));
                }
            }
        }
    }
    if let (Some(s0), Some(lf)) = (start, last_fight) {
        runs.push((s0, lf + 1));
    }
    let length = round_length_s.unwrap_or(rules.default_round_length_s);
    let mut out = Vec::new();
    for (s0, s1) in runs {
        if s1 - s0 < rules.min_round_s {
            continue;
        }
        let mut start_s = t0 + s0 as f64;
        let mut end_s = t0 + s1 as f64;
        let start_gong = snap(start_s, gongs, rules.gong_snap_s);
        if let Some(g) = start_gong {
            start_s = g;
        }
        let end_gong = snap(end_s, gongs, rules.gong_snap_s);
        if let Some(g) = end_gong {
            end_s = g;
        } else if ((start_s + length) - end_s).abs() <= rules.length_pull_s {
            end_s = start_s + length;
        }
        out.push(RoundSeg {
            round: out.len() as u32 + 1,
            start_s,
            end_s,
            start_gong: start_gong.is_some(),
            end_gong: end_gong.is_some(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use SecondState::*;

    fn seq(parts: &[(SecondState, usize)]) -> Vec<SecondState> {
        parts
            .iter()
            .flat_map(|(s, n)| std::iter::repeat_n(*s, *n))
            .collect()
    }

    #[test]
    fn three_rounds_with_breaks() {
        let st = seq(&[
            (Unclear, 20),
            (Fighting, 175),
            (Break, 60),
            (Fighting, 178),
            (Break, 60),
            (Fighting, 170),
            (Break, 40),
        ]);
        let r = build_rounds(&st, 0.0, &[], Some(180.0), &RoundRules::default());
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].start_s, 20.0);
        assert_eq!(r[0].end_s, 200.0);
    }

    #[test]
    fn long_unclear_stretch_ends_round() {
        let st = seq(&[
            (Fighting, 100),
            (Unclear, 45),
            (Fighting, 110),
            (Unclear, 10),
        ]);
        let r = build_rounds(&st, 0.0, &[], None, &RoundRules::default());
        assert_eq!(r.len(), 2);
    }

    #[test]
    fn short_pause_stays_in_round() {
        let st = seq(&[(Fighting, 90), (Break, 12), (Fighting, 80), (Break, 60)]);
        let r = build_rounds(&st, 0.0, &[], None, &RoundRules::default());
        assert_eq!(r.len(), 1);
    }

    #[test]
    fn gong_snaps_boundaries() {
        let st = seq(&[(Fighting, 100), (Break, 60)]);
        let r = build_rounds(
            &st,
            10.0,
            &[8.5, 111.0],
            Some(120.0),
            &RoundRules::default(),
        );
        assert_eq!(r[0].start_s, 8.5);
        assert_eq!(r[0].end_s, 111.0);
        assert!(r[0].start_gong && r[0].end_gong);
    }

    #[test]
    fn far_apart_for_twenty_seconds_is_break() {
        let far = SecondObs {
            both_visible: true,
            distance_torso: Some(10.0),
            ..Default::default()
        };
        let obs = vec![far; 25];
        assert!(
            classify_seconds(&obs, &RoundRules::default())
                .iter()
                .all(|s| *s == Break)
        );
        let obs = vec![far; 10];
        assert!(
            classify_seconds(&obs, &RoundRules::default())
                .iter()
                .all(|s| *s == Unclear)
        );
    }
}
