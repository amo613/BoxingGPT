//! `analysis.toml`: one section per stage; each section goes into its stage key.

use std::path::Path;

use anyhow::{Context, Result};
use domain::bout_events::EventRules;
use domain::filter::OneEuroParams;
use domain::groups::{GroupRules, RoleRules, StanceRules};
use domain::pose::PoseRules;
use domain::rounds::RoundRules;
use domain::strike_attributes::StrikeRules;
use serde::{Deserialize, Serialize};
use vision::audio::AudioConfig;
use vision::detect::DetectConfig;
use vision::track::TrackConfig;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DecodeCfg {
    pub max_height: u32,
    pub max_posed_persons: usize,
    pub top_excluded: f32,
    /// A box whose foot point lies below this share of the height is cut off by the bottom edge.
    pub bottom_cut: f32,
    /// A cut off box at least this share of the height tall is a close up (a fighter on TV), posed
    /// by size like everyone else; smaller cut off boxes (spectators in front) are posed last.
    pub close_up: f32,
    /// The person detector runs on every n-th frame; in between, the posed
    /// persons follow boxes around their keypoints of the frame before.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub detect_every: usize,
}

fn one() -> usize {
    1
}

fn is_one(v: &usize) -> bool {
    *v == 1
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PoseCfg {
    pub min_keypoint_score: f32,
    pub min_usable_points: usize,
    pub gap_reset_s: f64,
    pub one_euro: OneEuroParams,
}

impl PoseCfg {
    pub fn rules(&self) -> PoseRules {
        PoseRules {
            min_keypoint_score: self.min_keypoint_score,
            min_usable_points: self.min_usable_points,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShotsCfg {
    pub threshold: f32,
    pub flash_max_distance: f32,
    pub flash_check_s: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SegmentsCfg {
    pub min_live_share: f32,
    pub min_box_height: f32,
    pub max_box_height: f32,
    pub min_shot_s: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GroupsCfg {
    pub fighters_small_px: f32,
    /// Arm speed relative to the own body (torso lengths per second) that counts as active.
    pub active_speed_torso: f32,
    /// Window of the activity share in the box score.
    pub activity_window_s: f64,
    /// Both fighters of the first chunk need at least this activity share.
    pub init_min_activity: f32,
    /// The first pair must keep boxing in at least half of the following seconds.
    pub init_confirm_s: f64,
    pub init_confirm_share: f64,
    /// After the groups exist: candidates need this box score.
    pub candidate_min_score: f32,
    /// A track's embedding counts this long after its last sample.
    pub reid_max_age_s: f64,
    pub roles: RoleRules,
    pub assign: GroupRules,
    pub stance: StanceRules,
}

/// Section `[reid]`: sampling of the appearance embeddings.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReidCfg {
    pub rate_hz: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CornersCfg {
    pub confirmed_min_confidence: f32,
    pub red_hue_bins: Vec<usize>,
    pub blue_hue_bins: Vec<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OverlayCfg {
    pub trail_s: f64,
    pub flash_s: f64,
}

/// The whole file.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AnalysisConfig {
    pub decode: DecodeCfg,
    pub detect: DetectConfig,
    pub pose: PoseCfg,
    pub track: TrackConfig,
    pub shots: ShotsCfg,
    pub segments: SegmentsCfg,
    pub groups: GroupsCfg,
    pub reid: ReidCfg,
    pub audio: AudioConfig,
    pub rounds: RoundRules,
    pub events: EventRules,
    pub strike_rules: StrikeRules,
    pub corners: CornersCfg,
    pub overlay: OverlayCfg,
}

impl AnalysisConfig {
    /// Read and parse `analysis.toml`.
    pub fn read(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
    }
}
