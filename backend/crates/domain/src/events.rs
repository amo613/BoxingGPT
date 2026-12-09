//! Event types of the analysis chain and their commit latencies.

use serde::{Deserialize, Serialize};

/// Fighter group; corners are assigned only at the end of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Group {
    A,
    B,
}

impl Group {
    /// The other group.
    pub fn other(self) -> Self {
        match self {
            Self::A => Self::B,
            Self::B => Self::A,
        }
    }

    /// Index 0 for A, 1 for B.
    pub fn index(self) -> usize {
        match self {
            Self::A => 0,
            Self::B => 1,
        }
    }
}

/// Hand in image terms of the fighter's own body (the pose model's left and right).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hand {
    Left,
    Right,
}

/// Lead or rear hand, from the stance at strike start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Limb {
    LeadHand,
    RearHand,
}

/// Stance of a fighter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stance {
    Orthodox,
    Southpaw,
}

/// `left` is the lead hand for orthodox, the rear hand for southpaw.
pub fn limb_for(hand: Hand, stance: Stance) -> Limb {
    match (hand, stance) {
        (Hand::Left, Stance::Orthodox) | (Hand::Right, Stance::Southpaw) => Limb::LeadHand,
        _ => Limb::RearHand,
    }
}

/// Commit latency `L` per result kind in seconds: a result at time `t` is
/// final once all frames and audio up to `t + L` are processed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CommitLatencies {
    pub segment_kind: f64,
    pub strike: f64,
    pub defense: f64,
    pub knockdown: f64,
    pub round_end_with_gong: f64,
    pub round_end_without_gong: f64,
    pub bout_end: f64,
}

/// The commit latencies of Spec 0004.
pub const COMMIT_LATENCY_S: CommitLatencies = CommitLatencies {
    segment_kind: 2.0,
    strike: 2.5,
    defense: 3.0,
    knockdown: 3.0,
    round_end_with_gong: 5.0,
    round_end_without_gong: 25.0,
    bout_end: 10.0,
};

/// Evidence of a strike: box of the striker at strike start (fractions of the
/// frame) and the range of original frame indices.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    /// x, y, width, height as fractions of the frame.
    pub bbox: [f32; 4],
    /// First and last original frame index.
    pub frames: [i64; 2],
}

/// A thrown strike (version 1: no technique, target or outcome yet).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Strike {
    pub t_video_s: f64,
    pub group: Group,
    pub hand: Hand,
    pub limb: Limb,
    pub confidence: f32,
    pub evidence: Evidence,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn left_is_lead_for_orthodox() {
        assert_eq!(limb_for(Hand::Left, Stance::Orthodox), Limb::LeadHand);
        assert_eq!(limb_for(Hand::Left, Stance::Southpaw), Limb::RearHand);
        assert_eq!(limb_for(Hand::Right, Stance::Southpaw), Limb::LeadHand);
    }
}
