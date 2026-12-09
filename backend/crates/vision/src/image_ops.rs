//! Small image helpers: bilinear sampling into normalised tensors and area
//! downscaling.

use image::RgbImage;

/// Bilinear sample of `img` at continuous pixel coordinates (`(x, y)` is the
/// centre of pixel `(x, y)`); outside the image the value is `fill`.
#[inline]
pub fn bilinear(img: &RgbImage, x: f32, y: f32, fill: [f32; 3]) -> [f32; 3] {
    let (w, h) = (img.width() as i32, img.height() as i32);
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let raw = img.as_raw();
    let get = |xi: i32, yi: i32| -> [f32; 3] {
        if xi < 0 || yi < 0 || xi >= w || yi >= h {
            fill
        } else {
            let o = (yi as usize * w as usize + xi as usize) * 3;
            [raw[o] as f32, raw[o + 1] as f32, raw[o + 2] as f32]
        }
    };
    let (a, b, c, d) = (
        get(x0, y0),
        get(x0 + 1, y0),
        get(x0, y0 + 1),
        get(x0 + 1, y0 + 1),
    );
    let mut out = [0.0; 3];
    for i in 0..3 {
        let top = a[i] + (b[i] - a[i]) * fx;
        let bot = c[i] + (d[i] - c[i]) * fx;
        out[i] = top + (bot - top) * fy;
    }
    out
}

/// Fill an NCHW slot (`out` has `3 * oh * ow` values) with the source rectangle
/// `(x0, y0, w, h)` of `img` resampled to `ow × oh`, normalised as `(p - mean) / std`.
/// Uses 2 × 2 supersampling when shrinking by more than half.
#[allow(clippy::too_many_arguments)]
pub fn sample_rect(
    img: &RgbImage,
    rect: (f32, f32, f32, f32),
    ow: usize,
    oh: usize,
    mean: [f32; 3],
    std: [f32; 3],
    fill: [f32; 3],
    out: &mut [f32],
) {
    let (x0, y0, w, h) = rect;
    let sx = w / ow as f32;
    let sy = h / oh as f32;
    let ss = sx > 2.0 || sy > 2.0;
    let plane = ow * oh;
    for v in 0..oh {
        for u in 0..ow {
            let px = if ss {
                let mut acc = [0.0; 3];
                for (du, dv) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let p = bilinear(
                        img,
                        x0 + (u as f32 + du) * sx - 0.5,
                        y0 + (v as f32 + dv) * sy - 0.5,
                        fill,
                    );
                    for i in 0..3 {
                        acc[i] += p[i] * 0.25;
                    }
                }
                acc
            } else {
                bilinear(
                    img,
                    x0 + (u as f32 + 0.5) * sx - 0.5,
                    y0 + (v as f32 + 0.5) * sy - 0.5,
                    fill,
                )
            };
            let o = v * ow + u;
            for c in 0..3 {
                out[c * plane + o] = (px[c] - mean[c]) / std[c];
            }
        }
    }
}

/// Area average downscale to `ow × oh` (interleaved RGB bytes).
pub fn area_downscale(img: &RgbImage, ow: usize, oh: usize) -> Vec<u8> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let raw = img.as_raw();
    let mut out = vec![0u8; ow * oh * 3];
    for v in 0..oh {
        let ya = v * h / oh;
        let yb = ((v + 1) * h / oh).max(ya + 1).min(h);
        for u in 0..ow {
            let xa = u * w / ow;
            let xb = ((u + 1) * w / ow).max(xa + 1).min(w);
            let mut acc = [0u32; 3];
            // Sample every second row and column of the block: plenty for thumbnails.
            let mut n = 0u32;
            for y in (ya..yb).step_by(2) {
                for x in (xa..xb).step_by(2) {
                    let o = (y * w + x) * 3;
                    acc[0] += raw[o] as u32;
                    acc[1] += raw[o + 1] as u32;
                    acc[2] += raw[o + 2] as u32;
                    n += 1;
                }
            }
            let o = (v * ow + u) * 3;
            for c in 0..3 {
                out[o + c] = (acc[c] / n.max(1)) as u8;
            }
        }
    }
    out
}
