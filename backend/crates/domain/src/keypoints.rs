//! Keypoint layout of the `pose` model (Halpe 26: the 17 COCO points first,
//! then head top, neck, hip centre and six foot points) and the skeleton
//! drawn in the control video.

/// Number of keypoints the `pose` model returns per person.
pub const NUM_KEYPOINTS: usize = 26;
/// The first 17 keypoints follow the COCO order; temporal models use only these.
pub const NUM_COCO: usize = 17;

/// Keypoint indices.
pub mod kp {
    pub const NOSE: usize = 0;
    pub const L_EYE: usize = 1;
    pub const R_EYE: usize = 2;
    pub const L_EAR: usize = 3;
    pub const R_EAR: usize = 4;
    pub const L_SHOULDER: usize = 5;
    pub const R_SHOULDER: usize = 6;
    pub const L_ELBOW: usize = 7;
    pub const R_ELBOW: usize = 8;
    pub const L_WRIST: usize = 9;
    pub const R_WRIST: usize = 10;
    pub const L_HIP: usize = 11;
    pub const R_HIP: usize = 12;
    pub const L_KNEE: usize = 13;
    pub const R_KNEE: usize = 14;
    pub const L_ANKLE: usize = 15;
    pub const R_ANKLE: usize = 16;
    pub const HEAD: usize = 17;
    pub const NECK: usize = 18;
    pub const HIP: usize = 19;
    pub const L_BIG_TOE: usize = 20;
    pub const R_BIG_TOE: usize = 21;
    pub const L_SMALL_TOE: usize = 22;
    pub const R_SMALL_TOE: usize = 23;
    pub const L_HEEL: usize = 24;
    pub const R_HEEL: usize = 25;
}

/// Keypoint names in model order.
pub const NAMES: [&str; NUM_KEYPOINTS] = [
    "nose",
    "left_eye",
    "right_eye",
    "left_ear",
    "right_ear",
    "left_shoulder",
    "right_shoulder",
    "left_elbow",
    "right_elbow",
    "left_wrist",
    "right_wrist",
    "left_hip",
    "right_hip",
    "left_knee",
    "right_knee",
    "left_ankle",
    "right_ankle",
    "head",
    "neck",
    "hip",
    "left_big_toe",
    "right_big_toe",
    "left_small_toe",
    "right_small_toe",
    "left_heel",
    "right_heel",
];

/// Body part a bone belongs to; the control video colours bones by part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyPart {
    Head,
    Torso,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

/// Bones of the skeleton (from, to, part).
pub const SKELETON: [(usize, usize, BodyPart); 31] = {
    use BodyPart::*;
    use kp::*;
    [
        (L_EYE, R_EYE, Head),
        (NOSE, L_EYE, Head),
        (NOSE, R_EYE, Head),
        (L_EYE, L_EAR, Head),
        (R_EYE, R_EAR, Head),
        (HEAD, NECK, Head),
        (L_EAR, L_SHOULDER, Head),
        (R_EAR, R_SHOULDER, Head),
        (NECK, HIP, Torso),
        (NECK, L_SHOULDER, Torso),
        (NECK, R_SHOULDER, Torso),
        (L_SHOULDER, R_SHOULDER, Torso),
        (L_SHOULDER, L_HIP, Torso),
        (R_SHOULDER, R_HIP, Torso),
        (L_HIP, R_HIP, Torso),
        (L_HIP, HIP, Torso),
        (R_HIP, HIP, Torso),
        (L_SHOULDER, L_ELBOW, LeftArm),
        (L_ELBOW, L_WRIST, LeftArm),
        (R_SHOULDER, R_ELBOW, RightArm),
        (R_ELBOW, R_WRIST, RightArm),
        (L_HIP, L_KNEE, LeftLeg),
        (L_KNEE, L_ANKLE, LeftLeg),
        (L_ANKLE, L_BIG_TOE, LeftLeg),
        (L_ANKLE, L_SMALL_TOE, LeftLeg),
        (L_ANKLE, L_HEEL, LeftLeg),
        (R_HIP, R_KNEE, RightLeg),
        (R_KNEE, R_ANKLE, RightLeg),
        (R_ANKLE, R_BIG_TOE, RightLeg),
        (R_ANKLE, R_SMALL_TOE, RightLeg),
        (R_ANKLE, R_HEEL, RightLeg),
    ]
};

/// Body part of a single keypoint (used for joint colours).
pub fn part_of(index: usize) -> BodyPart {
    use kp::*;
    match index {
        NOSE | L_EYE | R_EYE | L_EAR | R_EAR | HEAD => BodyPart::Head,
        L_SHOULDER | R_SHOULDER | NECK | HIP | L_HIP | R_HIP => BodyPart::Torso,
        L_ELBOW | L_WRIST => BodyPart::LeftArm,
        R_ELBOW | R_WRIST => BodyPart::RightArm,
        L_KNEE | L_ANKLE | L_BIG_TOE | L_SMALL_TOE | L_HEEL => BodyPart::LeftLeg,
        _ => BodyPart::RightLeg,
    }
}

/// Index of the mirrored keypoint (left and right swapped), for flip augmentation.
pub fn mirrored(index: usize) -> usize {
    use kp::*;
    match index {
        L_EYE => R_EYE,
        R_EYE => L_EYE,
        L_EAR => R_EAR,
        R_EAR => L_EAR,
        L_SHOULDER => R_SHOULDER,
        R_SHOULDER => L_SHOULDER,
        L_ELBOW => R_ELBOW,
        R_ELBOW => L_ELBOW,
        L_WRIST => R_WRIST,
        R_WRIST => L_WRIST,
        L_HIP => R_HIP,
        R_HIP => L_HIP,
        L_KNEE => R_KNEE,
        R_KNEE => L_KNEE,
        L_ANKLE => R_ANKLE,
        R_ANKLE => L_ANKLE,
        L_BIG_TOE => R_BIG_TOE,
        R_BIG_TOE => L_BIG_TOE,
        L_SMALL_TOE => R_SMALL_TOE,
        R_SMALL_TOE => L_SMALL_TOE,
        L_HEEL => R_HEEL,
        R_HEEL => L_HEEL,
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_is_an_involution() {
        for i in 0..NUM_KEYPOINTS {
            assert_eq!(mirrored(mirrored(i)), i);
        }
    }

    #[test]
    fn skeleton_indices_are_valid() {
        for (a, b, _) in SKELETON {
            assert!(a < NUM_KEYPOINTS && b < NUM_KEYPOINTS && a != b);
        }
    }
}
