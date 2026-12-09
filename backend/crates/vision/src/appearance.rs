//! Colour histograms of shorts, gloves and upper body from the pose.

use domain::appearance::{Appearance, HIST_LEN, Hist, bin, normalised, rgb_to_hsv};
use domain::keypoints::kp;
use domain::pose::{Pose, PoseRules};
use image::RgbImage;

const MIN_PIXELS: f32 = 20.0;
const MAX_SAMPLES: f32 = 600.0;

fn hist_rect(
    img: &RgbImage,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    keep: impl Fn(f32, f32) -> bool,
) -> Option<Hist> {
    let (w, h) = (img.width() as f32, img.height() as f32);
    let (x0, y0, x1, y1) = (x0.max(0.0), y0.max(0.0), x1.min(w - 1.0), y1.min(h - 1.0));
    if x1 - x0 < 2.0 || y1 - y0 < 2.0 {
        return None;
    }
    let area = (x1 - x0) * (y1 - y0);
    let step = (area / MAX_SAMPLES).sqrt().max(1.0);
    let mut hist: Hist = [0.0; HIST_LEN];
    let mut n = 0.0;
    let mut y = y0;
    while y <= y1 {
        let mut x = x0;
        while x <= x1 {
            if keep(x, y) {
                let p = img.get_pixel(x as u32, y as u32).0;
                let (hh, s, v) = rgb_to_hsv(p[0], p[1], p[2]);
                hist[bin(hh, s, v)] += 1.0;
                n += 1.0;
            }
            x += step;
        }
        y += step;
    }
    if n < MIN_PIXELS.min(area / (step * step) * 0.5) {
        None
    } else {
        normalised(hist)
    }
}

/// Appearance of a person from the frame and its pose.
pub fn extract(img: &RgbImage, pose: &Pose, pr: &PoseRules) -> Appearance {
    let torso_len = pr.torso_length(pose);
    let p = |i| pr.point(pose, i);
    // Shorts: from the hips down to the knees (or half a torso below the hips), inner 70 % wide.
    let shorts = (|| {
        let (lh, rh) = (p(kp::L_HIP)?, p(kp::R_HIP)?);
        let t = torso_len?;
        let bottom = match (p(kp::L_KNEE), p(kp::R_KNEE)) {
            (Some(a), Some(b)) => (a.1 + b.1) / 2.0,
            _ => (lh.1 + rh.1) / 2.0 + 0.5 * t,
        };
        let top = (lh.1 + rh.1) / 2.0;
        let (xa, xb) = (lh.0.min(rh.0), lh.0.max(rh.0));
        let pad = ((xb - xa) * 0.15).max(t * 0.05);
        let (y0, y1) = (top.min(bottom), top.max(bottom));
        hist_rect(img, xa - pad, y0, xb + pad, y0 + (y1 - y0) * 0.6, |_, _| {
            true
        })
    })();
    // Gloves: circles of 0.25 torso lengths around both wrists.
    let gloves = (|| {
        let t = torso_len?;
        let r = 0.25 * t;
        let mut acc: Hist = [0.0; HIST_LEN];
        let mut any = false;
        for i in [kp::L_WRIST, kp::R_WRIST] {
            if let Some((cx, cy)) = p(i)
                && let Some(h) = hist_rect(img, cx - r, cy - r, cx + r, cy + r, |x, y| {
                    (x - cx).powi(2) + (y - cy).powi(2) <= r * r
                })
            {
                for (a, v) in acc.iter_mut().zip(h.iter()) {
                    *a += v;
                }
                any = true;
            }
        }
        if any { normalised(acc) } else { None }
    })();
    // Upper body: between shoulders and hips, inner part.
    let torso = (|| {
        let (ls, rs) = (p(kp::L_SHOULDER)?, p(kp::R_SHOULDER)?);
        let (lh, rh) = (p(kp::L_HIP)?, p(kp::R_HIP)?);
        let xs = [ls.0, rs.0, lh.0, rh.0];
        let ys = [ls.1, rs.1, lh.1, rh.1];
        let (xa, xb) = (
            xs.iter().copied().fold(f32::MAX, f32::min),
            xs.iter().copied().fold(f32::MIN, f32::max),
        );
        let (ya, yb) = (
            ys.iter().copied().fold(f32::MAX, f32::min),
            ys.iter().copied().fold(f32::MIN, f32::max),
        );
        let (mx, my) = ((xb - xa) * 0.2, (yb - ya) * 0.15);
        hist_rect(img, xa + mx, ya + my, xb - mx, yb - my, |_, _| true)
    })();
    Appearance {
        shorts,
        gloves,
        torso,
    }
}
