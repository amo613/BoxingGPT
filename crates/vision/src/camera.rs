//! Camera motion per frame: shift and scale from phase correlation on small
//! grey images (160 pixels wide) with person boxes masked out.

use rustfft::num_complex::Complex32;
use rustfft::{Fft, FftPlanner};
use std::sync::Arc;

use image::RgbImage;

use crate::image_ops::area_downscale;

/// Camera motion between the previous and this frame: a static point at `p`
/// moves to `c + scale * (p - c) + (dx, dy)` with `c` the image centre (pixels of the analysis frame).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraStep {
    pub dx: f32,
    pub dy: f32,
    pub scale: f32,
    /// Peak of the phase correlation (0..1); low values mean an unreliable estimate.
    pub response: f32,
}

/// Estimates camera motion frame by frame.
pub struct CameraMotion {
    w: usize,
    h: usize,
    scales: Vec<f32>,
    window: Vec<f32>,
    prev: Option<Vec<f32>>,
    row: Arc<dyn Fft<f32>>,
    col: Arc<dyn Fft<f32>>,
    irow: Arc<dyn Fft<f32>>,
    icol: Arc<dyn Fft<f32>>,
}

impl CameraMotion {
    /// New estimator for frames of `frame_w × frame_h`.
    pub fn new(frame_w: u32, frame_h: u32) -> Self {
        let w = 160usize;
        let h = ((160.0 * frame_h as f32 / frame_w as f32).round() as usize).max(8);
        let mut p = FftPlanner::new();
        let hann = |n: usize, i: usize| {
            0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / (n as f32 - 1.0)).cos()
        };
        let window = (0..h)
            .flat_map(|y| (0..w).map(move |x| hann(h, y) * hann(w, x)))
            .collect();
        Self {
            w,
            h,
            scales: vec![0.96, 0.98, 1.0, 1.02, 1.04],
            window,
            prev: None,
            row: p.plan_fft_forward(w),
            col: p.plan_fft_forward(h),
            irow: p.plan_fft_inverse(w),
            icol: p.plan_fft_inverse(h),
        }
    }

    /// Forget the previous frame (after a cut).
    pub fn reset(&mut self) {
        self.prev = None;
    }

    /// Small grey image of a frame (can run on another thread).
    pub fn small_grey(&self, img: &RgbImage) -> Vec<f32> {
        let small = area_downscale(img, self.w, self.h);
        small
            .chunks_exact(3)
            .map(|p| 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32)
            .collect()
    }

    fn masked(&self, mut g: Vec<f32>, frame: (u32, u32), boxes: &[[f32; 4]]) -> Vec<f32> {
        let (fx, fy) = (
            self.w as f32 / frame.0 as f32,
            self.h as f32 / frame.1 as f32,
        );
        let mut mask = vec![false; g.len()];
        for b in boxes {
            let (x0, y0) = (
                (b[0] * fx).floor().max(0.0) as usize,
                (b[1] * fy).floor().max(0.0) as usize,
            );
            let x1 = (((b[0] + b[2]) * fx).ceil() as usize).min(self.w);
            let y1 = (((b[1] + b[3]) * fy).ceil() as usize).min(self.h);
            for y in y0..y1 {
                for x in x0..x1 {
                    mask[y * self.w + x] = true;
                }
            }
        }
        let (sum, n) = g
            .iter()
            .zip(&mask)
            .filter(|(_, m)| !**m)
            .fold((0.0, 0usize), |(s, n), (v, _)| (s + v, n + 1));
        let mean = if n > 0 { sum / n as f32 } else { 128.0 };
        for (v, m) in g.iter_mut().zip(&mask) {
            if *m {
                *v = mean;
            }
        }
        g
    }

    fn fft2(&self, data: &[f32]) -> Vec<Complex32> {
        let mut buf: Vec<Complex32> = data
            .iter()
            .zip(&self.window)
            .map(|(v, w)| Complex32::new(v * w, 0.0))
            .collect();
        for r in buf.chunks_exact_mut(self.w) {
            self.row.process(r);
        }
        let mut col = vec![Complex32::default(); self.h];
        for x in 0..self.w {
            for y in 0..self.h {
                col[y] = buf[y * self.w + x];
            }
            self.col.process(&mut col);
            for y in 0..self.h {
                buf[y * self.w + x] = col[y];
            }
        }
        buf
    }

    fn ifft2(&self, buf: &mut [Complex32]) {
        for r in buf.chunks_exact_mut(self.w) {
            self.irow.process(r);
        }
        let mut col = vec![Complex32::default(); self.h];
        for x in 0..self.w {
            for y in 0..self.h {
                col[y] = buf[y * self.w + x];
            }
            self.icol.process(&mut col);
            for y in 0..self.h {
                buf[y * self.w + x] = col[y];
            }
        }
    }

    fn scaled(&self, g: &[f32], s: f32) -> Vec<f32> {
        if (s - 1.0).abs() < 1e-6 {
            return g.to_vec();
        }
        let (cx, cy) = (self.w as f32 / 2.0, self.h as f32 / 2.0);
        let mut out = vec![0.0; g.len()];
        for y in 0..self.h {
            for x in 0..self.w {
                let sx = ((x as f32 - cx) / s + cx).clamp(0.0, self.w as f32 - 1.001);
                let sy = ((y as f32 - cy) / s + cy).clamp(0.0, self.h as f32 - 1.001);
                let (x0, y0) = (sx as usize, sy as usize);
                let (fx, fy) = (sx - x0 as f32, sy - y0 as f32);
                let at = |xx: usize, yy: usize| g[yy * self.w + xx];
                let top = at(x0, y0) * (1.0 - fx) + at(x0 + 1, y0) * fx;
                let bot = at(x0, y0 + 1) * (1.0 - fx) + at(x0 + 1, y0 + 1) * fx;
                out[y * self.w + x] = top * (1.0 - fy) + bot * fy;
            }
        }
        out
    }

    /// Motion from the previous frame to this one (zero for the first frame).
    pub fn update(&mut self, img: &RgbImage, boxes: &[[f32; 4]]) -> CameraStep {
        let small = self.small_grey(img);
        self.update_small(small, (img.width(), img.height()), boxes)
    }

    /// Like [`Self::update`] with the small grey image from [`Self::small_grey`].
    pub fn update_small(
        &mut self,
        small: Vec<f32>,
        frame: (u32, u32),
        boxes: &[[f32; 4]],
    ) -> CameraStep {
        let g = self.masked(small, frame, boxes);
        let Some(prev) = self.prev.replace(g.clone()) else {
            return CameraStep {
                dx: 0.0,
                dy: 0.0,
                scale: 1.0,
                response: 1.0,
            };
        };
        let fc = self.fft2(&g);
        let n = (self.w * self.h) as f32;
        let mut best = CameraStep {
            dx: 0.0,
            dy: 0.0,
            scale: 1.0,
            response: 0.0,
        };
        for &s in &self.scales {
            let fp = self.fft2(&self.scaled(&prev, s));
            let mut r: Vec<Complex32> = fc
                .iter()
                .zip(&fp)
                .map(|(a, b)| {
                    let c = a * b.conj();
                    let m = c.norm();
                    if m > 1e-9 {
                        c / m
                    } else {
                        Complex32::default()
                    }
                })
                .collect();
            self.ifft2(&mut r);
            let (mut bi, mut bv) = (0usize, f32::MIN);
            for (i, v) in r.iter().enumerate() {
                if v.re > bv {
                    bv = v.re;
                    bi = i;
                }
            }
            let resp = bv / n;
            if resp > best.response {
                let (px, py) = (bi % self.w, bi / self.w);
                let at = |x: usize, y: usize| r[(y % self.h) * self.w + (x % self.w)].re;
                let sub = |l: f32, c: f32, rr: f32| {
                    let den = l - 2.0 * c + rr;
                    if den.abs() > 1e-9 {
                        (0.5 * (l - rr) / den).clamp(-0.5, 0.5)
                    } else {
                        0.0
                    }
                };
                let ox = sub(at(px + self.w - 1, py), bv, at(px + 1, py));
                let oy = sub(at(px, py + self.h - 1), bv, at(px, py + 1));
                let mut dx = px as f32 + ox;
                let mut dy = py as f32 + oy;
                if dx > self.w as f32 / 2.0 {
                    dx -= self.w as f32;
                }
                if dy > self.h as f32 / 2.0 {
                    dy -= self.h as f32;
                }
                let k = frame.0 as f32 / self.w as f32;
                best = CameraStep {
                    dx: dx * k,
                    dy: dy * k,
                    scale: s,
                    response: resp,
                };
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn textured(shift: i64) -> RgbImage {
        RgbImage::from_fn(640, 360, |x, y| {
            let xs = x as i64 - shift;
            let v =
                (((xs * 7 + y as i64 * 13) % 97) * 2 + ((xs / 16 + y as i64 / 16) % 2) * 60) as u8;
            image::Rgb([v, v, v])
        })
    }

    #[test]
    fn finds_horizontal_pan() {
        let mut cm = CameraMotion::new(640, 360);
        cm.update(&textured(0), &[]);
        let step = cm.update(&textured(16), &[]);
        assert!((step.dx - 16.0).abs() < 4.5, "dx {}", step.dx);
        assert!(step.dy.abs() < 4.5);
    }
}
