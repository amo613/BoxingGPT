//! Control video overlay: a detailed skeleton per person (26 points, bones
//! coloured by body side), group or corner colours, wrist trails, strike
//! flashes and a status panel.

use ab_glyph::{FontVec, PxScale};
use domain::events::Hand;
use domain::keypoints::{BodyPart, NUM_KEYPOINTS, SKELETON, kp, part_of};
use domain::pose::Pose;
use image::{Rgb, RgbImage};
use imageproc::drawing::{draw_text_mut, text_size};

use crate::MediaError;

/// Colour family of a person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    GroupA,
    GroupB,
    Red,
    Blue,
    Referee,
    Other,
}

impl Tint {
    /// Base colour of the family.
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::GroupA => [255, 150, 30],
            Self::GroupB => [40, 200, 255],
            Self::Red => [235, 45, 45],
            Self::Blue => [45, 110, 255],
            Self::Referee => [200, 200, 200],
            Self::Other => [140, 140, 140],
        }
    }

    fn is_fighter(self) -> bool {
        !matches!(self, Self::Referee | Self::Other)
    }
}

const LEFT_SIDE: [u8; 3] = [60, 230, 120];
const RIGHT_SIDE: [u8; 3] = [255, 70, 180];
const HEAD: [u8; 3] = [255, 255, 255];

/// A strike highlight on a wrist.
#[derive(Clone, Debug)]
pub struct Flash {
    pub hand: Hand,
    /// Seconds since the strike started.
    pub age_s: f32,
    pub text: String,
}

/// One person to draw.
#[derive(Clone, Debug)]
pub struct OverlayPerson {
    pub pose: Option<Pose>,
    /// x, y, w, h in pixels.
    pub bbox: [f32; 4],
    pub tint: Tint,
    pub label: String,
    /// Recent positions of the left and right wrist, oldest first.
    pub trails: [Vec<(f32, f32)>; 2],
    pub flashes: Vec<Flash>,
}

/// Everything drawn on one frame.
#[derive(Clone, Debug, Default)]
pub struct OverlayFrame {
    pub persons: Vec<OverlayPerson>,
    /// Lines of the status panel (top left).
    pub hud: Vec<String>,
    /// Strike tally (top right), one line per group.
    pub tally: Vec<(Tint, String)>,
    /// Large centred banner (cut, round start).
    pub banner: Option<String>,
}

/// Draws overlays with one loaded font.
pub struct Painter {
    font: FontVec,
    min_score: f32,
}

fn blend(img: &mut RgbImage, x: i32, y: i32, c: [u8; 3], a: f32) {
    if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 || a <= 0.0 {
        return;
    }
    let p = img.get_pixel_mut(x as u32, y as u32);
    let a = a.min(1.0);
    for (v, c) in p.0.iter_mut().zip(c) {
        *v = (*v as f32 * (1.0 - a) + c as f32 * a).round() as u8;
    }
}

/// Anti aliased capsule (thick line with round caps) from `a` to `b`.
fn capsule(img: &mut RgbImage, a: (f32, f32), b: (f32, f32), r: f32, c: [u8; 3], alpha: f32) {
    let (x0, x1) = (a.0.min(b.0) - r - 1.0, a.0.max(b.0) + r + 1.0);
    let (y0, y1) = (a.1.min(b.1) - r - 1.0, a.1.max(b.1) + r + 1.0);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let (w, h) = (img.width() as f32, img.height() as f32);
    let mut y = y0.max(0.0).floor();
    while y <= y1.min(h - 1.0) {
        let mut x = x0.max(0.0).floor();
        while x <= x1.min(w - 1.0) {
            let (px, py) = (x + 0.5, y + 0.5);
            let t = if len2 > 0.0 {
                (((px - a.0) * dx + (py - a.1) * dy) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (qx, qy) = (a.0 + t * dx - px, a.1 + t * dy - py);
            let d = (qx * qx + qy * qy).sqrt();
            let cov = (r + 0.5 - d).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend(img, x as i32, y as i32, c, cov * alpha);
            }
            x += 1.0;
        }
        y += 1.0;
    }
}

fn ring(img: &mut RgbImage, c: (f32, f32), radius: f32, width: f32, col: [u8; 3], alpha: f32) {
    let r_out = radius + width / 2.0;
    let r_in = (radius - width / 2.0).max(0.0);
    let (w, h) = (img.width() as i32, img.height() as i32);
    for y in ((c.1 - r_out - 1.0) as i32).max(0)..=((c.1 + r_out + 1.0) as i32).min(h - 1) {
        for x in ((c.0 - r_out - 1.0) as i32).max(0)..=((c.0 + r_out + 1.0) as i32).min(w - 1) {
            let d = ((x as f32 + 0.5 - c.0).powi(2) + (y as f32 + 0.5 - c.1).powi(2)).sqrt();
            let cov = (r_out + 0.5 - d).clamp(0.0, 1.0) * (d - r_in + 0.5).clamp(0.0, 1.0);
            if cov > 0.0 {
                blend(img, x, y, col, cov * alpha);
            }
        }
    }
}

fn panel(img: &mut RgbImage, x: i32, y: i32, w: i32, h: i32, c: [u8; 3], a: f32) {
    for yy in y.max(0)..(y + h).min(img.height() as i32) {
        for xx in x.max(0)..(x + w).min(img.width() as i32) {
            blend(img, xx, yy, c, a);
        }
    }
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [0, 1, 2].map(|i| (a[i] as f32 * (1.0 - t) + b[i] as f32 * t).round() as u8)
}

impl Painter {
    /// Load the font used for labels.
    pub fn load(font_path: &std::path::Path, min_score: f32) -> Result<Self, MediaError> {
        let bytes = std::fs::read(font_path)?;
        let font = FontVec::try_from_vec(bytes).map_err(|e| MediaError::Font(e.to_string()))?;
        Ok(Self { font, min_score })
    }

    fn text(&self, img: &mut RgbImage, x: i32, y: i32, size: f32, c: [u8; 3], s: &str) {
        draw_text_mut(img, Rgb(c), x, y, PxScale::from(size), &self.font, s);
    }

    #[allow(clippy::too_many_arguments)]
    fn text_box(
        &self,
        img: &mut RgbImage,
        x: i32,
        y: i32,
        size: f32,
        fg: [u8; 3],
        bg: [u8; 3],
        s: &str,
    ) {
        let (tw, th) = text_size(PxScale::from(size), &self.font, s);
        let pad = (size * 0.3) as i32;
        panel(
            img,
            x - pad,
            y - pad,
            tw as i32 + 2 * pad,
            th as i32 + 2 * pad,
            bg,
            0.75,
        );
        self.text(img, x, y, size, fg, s);
    }

    fn side_colour(&self, part: BodyPart, tint: Tint) -> [u8; 3] {
        if !tint.is_fighter() {
            return tint.rgb();
        }
        match part {
            BodyPart::Head => HEAD,
            BodyPart::Torso => tint.rgb(),
            BodyPart::LeftArm | BodyPart::LeftLeg => LEFT_SIDE,
            BodyPart::RightArm | BodyPart::RightLeg => RIGHT_SIDE,
        }
    }

    fn person(&self, img: &mut RgbImage, p: &OverlayPerson, unit: f32) {
        let tint = p.tint;
        let base = tint.rgb();
        let [bx, by, bw, bh] = p.bbox;
        let scale = (bh / 30.0).clamp(unit * 0.2, unit * 0.8);
        let fighter = tint.is_fighter();
        let bone_r = if fighter { scale * 0.38 } else { scale * 0.22 };
        let joint_r = if fighter { scale * 0.48 } else { scale * 0.3 };
        // Corner brackets of the box.
        let l = bw.min(bh) * 0.18;
        let br = (unit * 0.12).max(1.0);
        for (cx, cy, sx, sy) in [
            (bx, by, 1.0, 1.0),
            (bx + bw, by, -1.0, 1.0),
            (bx, by + bh, 1.0, -1.0),
            (bx + bw, by + bh, -1.0, -1.0),
        ] {
            capsule(img, (cx, cy), (cx + sx * l, cy), br, base, 0.9);
            capsule(img, (cx, cy), (cx, cy + sy * l), br, base, 0.9);
        }
        if let Some(pose) = &p.pose {
            let present = |i: usize| pose[i].score >= self.min_score;
            // Torso fill for fighters.
            if fighter {
                for (a, b) in [(kp::L_SHOULDER, kp::R_HIP), (kp::R_SHOULDER, kp::L_HIP)] {
                    if present(a) && present(b) {
                        capsule(
                            img,
                            (pose[a].x, pose[a].y),
                            (pose[b].x, pose[b].y),
                            scale * 1.6,
                            base,
                            0.16,
                        );
                    }
                }
            }
            for (a, b, part) in SKELETON {
                if present(a) && present(b) {
                    let c = self.side_colour(part, tint);
                    let conf = pose[a].score.min(pose[b].score);
                    let alpha = if conf >= 0.5 { 0.95 } else { 0.6 };
                    capsule(
                        img,
                        (pose[a].x, pose[a].y),
                        (pose[b].x, pose[b].y),
                        bone_r + 1.2,
                        [15, 15, 15],
                        alpha * 0.6,
                    );
                    capsule(
                        img,
                        (pose[a].x, pose[a].y),
                        (pose[b].x, pose[b].y),
                        bone_r,
                        c,
                        alpha,
                    );
                }
            }
            for (i, k) in pose.iter().enumerate().take(NUM_KEYPOINTS) {
                if present(i) {
                    let c = self.side_colour(part_of(i), tint);
                    let r = if matches!(i, kp::L_WRIST | kp::R_WRIST) && fighter {
                        joint_r * 1.5
                    } else {
                        joint_r
                    };
                    capsule(img, (k.x, k.y), (k.x, k.y), r + 1.2, [10, 10, 10], 0.85);
                    capsule(img, (k.x, k.y), (k.x, k.y), r, c, 1.0);
                }
            }
            // Wrist trails (fading).
            for (side, trail) in p.trails.iter().enumerate() {
                let c = if side == 0 { LEFT_SIDE } else { RIGHT_SIDE };
                let n = trail.len().max(1) as f32;
                for (k, w) in trail.windows(2).enumerate() {
                    let a = (k as f32 + 1.0) / n;
                    capsule(img, w[0], w[1], bone_r * 0.7 * a + 0.5, c, 0.85 * a);
                }
            }
            for f in &p.flashes {
                let i = if f.hand == Hand::Left {
                    kp::L_WRIST
                } else {
                    kp::R_WRIST
                };
                if present(i) {
                    let t = (f.age_s / 0.5).clamp(0.0, 1.0);
                    let c = mix([255, 255, 80], [255, 120, 0], t);
                    ring(
                        img,
                        (pose[i].x, pose[i].y),
                        scale * (1.5 + 3.0 * t),
                        scale * 0.5,
                        c,
                        1.0 - t * 0.7,
                    );
                    self.text_box(
                        img,
                        (pose[i].x + scale * 3.0) as i32,
                        (pose[i].y - scale * 4.0) as i32,
                        unit * 0.9,
                        [20, 20, 20],
                        [255, 230, 80],
                        &f.text,
                    );
                }
            }
        }
        if !p.label.is_empty() {
            let size = if fighter { unit * 0.9 } else { unit * 0.7 };
            let fg = if fighter {
                [10, 10, 10]
            } else {
                [240, 240, 240]
            };
            let bg = if fighter { base } else { [40, 40, 40] };
            self.text_box(
                img,
                bx as i32,
                (by - size * 1.6) as i32,
                size,
                fg,
                bg,
                &p.label,
            );
        }
    }

    /// Draw `f` onto `img`.
    pub fn draw(&self, img: &mut RgbImage, f: &OverlayFrame) {
        let unit = (img.height() as f32 / 40.0).max(10.0);
        // Others and referee first, fighters on top.
        let mut order: Vec<&OverlayPerson> = f.persons.iter().collect();
        order.sort_by_key(|p| p.tint.is_fighter());
        for p in order {
            self.person(img, p, unit);
        }
        if !f.hud.is_empty() {
            let size = unit * 1.0;
            let line_h = (size * 1.35) as i32;
            let width = f
                .hud
                .iter()
                .map(|s| text_size(PxScale::from(size), &self.font, s).0 as i32)
                .max()
                .unwrap_or(0);
            let pad = (unit * 0.6) as i32;
            panel(
                img,
                pad,
                pad,
                width + 2 * pad,
                line_h * f.hud.len() as i32 + pad,
                [0, 0, 0],
                0.6,
            );
            for (i, s) in f.hud.iter().enumerate() {
                self.text(
                    img,
                    2 * pad,
                    pad + pad / 2 + i as i32 * line_h,
                    size,
                    [240, 240, 240],
                    s,
                );
            }
        }
        if !f.tally.is_empty() {
            let size = unit * 1.2;
            let line_h = (size * 1.4) as i32;
            let pad = (unit * 0.6) as i32;
            let width = f
                .tally
                .iter()
                .map(|(_, s)| text_size(PxScale::from(size), &self.font, s).0 as i32)
                .max()
                .unwrap_or(0);
            let x = img.width() as i32 - width - 3 * pad;
            panel(
                img,
                x - pad,
                pad,
                width + 3 * pad,
                line_h * f.tally.len() as i32 + pad,
                [0, 0, 0],
                0.6,
            );
            for (i, (t, s)) in f.tally.iter().enumerate() {
                let y = pad + pad / 2 + i as i32 * line_h;
                panel(img, x - pad / 2, y, pad / 2, line_h - pad / 2, t.rgb(), 1.0);
                self.text(img, x + pad / 2, y, size, [245, 245, 245], s);
            }
        }
        if let Some(b) = &f.banner {
            let size = unit * 2.0;
            let (tw, _) = text_size(PxScale::from(size), &self.font, b);
            let x = (img.width() as i32 - tw as i32) / 2;
            self.text_box(
                img,
                x,
                (img.height() as f32 * 0.82) as i32,
                size,
                [255, 255, 255],
                [0, 0, 0],
                b,
            );
        }
    }
}
