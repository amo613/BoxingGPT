//! A person's pose and the geometry rules built on it.

use serde::{Deserialize, Serialize};

use crate::keypoints::{NUM_COCO, NUM_KEYPOINTS, kp};

/// One keypoint in pixels of the analysis frame with the model's score.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Keypoint {
    pub x: f32,
    pub y: f32,
    pub score: f32,
}

/// All keypoints of one person in one frame.
pub type Pose = [Keypoint; NUM_KEYPOINTS];

/// Thresholds of the pose rules (section `[pose]` of `analysis.toml`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PoseRules {
    /// Keypoints scoring below this are missing (masked), never guessed.
    pub min_keypoint_score: f32,
    /// A pose is usable with at least this many of the 17 COCO points, both shoulders included.
    pub min_usable_points: usize,
}

impl Default for PoseRules {
    fn default() -> Self {
        Self {
            min_keypoint_score: 0.3,
            min_usable_points: 10,
        }
    }
}

impl PoseRules {
    /// Whether keypoint `i` of `pose` is present.
    pub fn present(&self, pose: &Pose, i: usize) -> bool {
        pose[i].score >= self.min_keypoint_score
    }

    /// Point `i` when present.
    pub fn point(&self, pose: &Pose, i: usize) -> Option<(f32, f32)> {
        self.present(pose, i).then(|| (pose[i].x, pose[i].y))
    }

    /// Usable pose: enough COCO points present, both shoulders included.
    pub fn usable(&self, pose: &Pose) -> bool {
        let count = (0..NUM_COCO).filter(|&i| self.present(pose, i)).count();
        count >= self.min_usable_points
            && self.present(pose, kp::L_SHOULDER)
            && self.present(pose, kp::R_SHOULDER)
    }

    /// Midpoint of two present keypoints.
    pub fn mid(&self, pose: &Pose, a: usize, b: usize) -> Option<(f32, f32)> {
        let (ax, ay) = self.point(pose, a)?;
        let (bx, by) = self.point(pose, b)?;
        Some(((ax + bx) / 2.0, (ay + by) / 2.0))
    }

    /// Hip centre from both hips.
    pub fn hip_mid(&self, pose: &Pose) -> Option<(f32, f32)> {
        self.mid(pose, kp::L_HIP, kp::R_HIP)
    }

    /// Shoulder centre from both shoulders.
    pub fn shoulder_mid(&self, pose: &Pose) -> Option<(f32, f32)> {
        self.mid(pose, kp::L_SHOULDER, kp::R_SHOULDER)
    }

    /// Torso length: distance from shoulder centre to hip centre.
    pub fn torso_length(&self, pose: &Pose) -> Option<f32> {
        let (sx, sy) = self.shoulder_mid(pose)?;
        let (hx, hy) = self.hip_mid(pose)?;
        let d = ((sx - hx).powi(2) + (sy - hy).powi(2)).sqrt();
        (d > 1.0).then_some(d)
    }

    /// Body centre used for distances between people: hip centre, else shoulder centre.
    pub fn centre(&self, pose: &Pose) -> Option<(f32, f32)> {
        self.hip_mid(pose).or_else(|| self.shoulder_mid(pose))
    }

    /// Head point: nose, else midpoint of the eyes, else head top.
    pub fn head(&self, pose: &Pose) -> Option<(f32, f32)> {
        self.point(pose, kp::NOSE)
            .or_else(|| self.mid(pose, kp::L_EYE, kp::R_EYE))
            .or_else(|| self.point(pose, kp::HEAD))
    }
}

/// Euclidean distance of two points.
pub fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose_with(points: &[(usize, f32, f32)]) -> Pose {
        let mut p = [Keypoint::default(); NUM_KEYPOINTS];
        for &(i, x, y) in points {
            p[i] = Keypoint { x, y, score: 0.9 };
        }
        p
    }

    #[test]
    fn usable_needs_both_shoulders() {
        let rules = PoseRules::default();
        let mut pts: Vec<(usize, f32, f32)> = (0..NUM_COCO).map(|i| (i, i as f32, 0.0)).collect();
        assert!(rules.usable(&pose_with(&pts)));
        pts.retain(|p| p.0 != kp::L_SHOULDER);
        assert!(!rules.usable(&pose_with(&pts)));
    }

    #[test]
    fn usable_needs_ten_points() {
        let rules = PoseRules::default();
        let pts: Vec<(usize, f32, f32)> = (0..9).map(|i| (i, i as f32, 0.0)).collect();
        assert!(!rules.usable(&pose_with(&pts)));
    }

    #[test]
    fn torso_length_from_mids() {
        let rules = PoseRules::default();
        let p = pose_with(&[
            (kp::L_SHOULDER, 0.0, 0.0),
            (kp::R_SHOULDER, 10.0, 0.0),
            (kp::L_HIP, 0.0, 40.0),
            (kp::R_HIP, 10.0, 40.0),
        ]);
        assert_eq!(rules.torso_length(&p), Some(40.0));
    }
}
