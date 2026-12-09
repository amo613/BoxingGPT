//! Colour appearance of a person: normalised colour histograms of shorts,
//! gloves and upper body, compared with the Bhattacharyya distance.

/// Hue (or value) columns per saturation row.
pub const HUE_BINS: usize = 18;
/// Saturation rows.
pub const SAT_BINS: usize = 4;
/// Length of one histogram.
pub const HIST_LEN: usize = HUE_BINS * SAT_BINS;

/// A colour histogram (18 × 4 bins).
pub type Hist = [f32; HIST_LEN];

/// Histogram bin of one HSV pixel (`h` in degrees, `s` and `v` in 0..1).
///
/// The lowest saturation row is achromatic: hue means nothing there, so its
/// 18 columns hold the brightness instead. This keeps black and white gear
/// apart while staying at 18 × 4 bins.
pub fn bin(h: f32, s: f32, v: f32) -> usize {
    let achromatic = s < 0.25 || v < 0.2;
    if achromatic {
        ((v * HUE_BINS as f32) as usize).min(HUE_BINS - 1)
    } else {
        let row = ((s * SAT_BINS as f32) as usize).clamp(1, SAT_BINS - 1);
        let col = ((h.rem_euclid(360.0) / (360.0 / HUE_BINS as f32)) as usize).min(HUE_BINS - 1);
        row * HUE_BINS + col
    }
}

/// HSV of an RGB pixel: hue in degrees, saturation and value in 0..1.
pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d <= f32::EPSILON {
        0.0
    } else if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let s = if max <= f32::EPSILON { 0.0 } else { d / max };
    (h, s, max)
}

/// Normalise a histogram to sum 1; `None` when empty.
pub fn normalised(mut h: Hist) -> Option<Hist> {
    let sum: f32 = h.iter().sum();
    if sum <= 0.0 {
        return None;
    }
    for v in h.iter_mut() {
        *v /= sum;
    }
    Some(h)
}

/// Bhattacharyya distance of two normalised histograms (0 equal, 1 disjoint).
pub fn bhattacharyya(a: &Hist, b: &Hist) -> f32 {
    let bc: f32 = a.iter().zip(b.iter()).map(|(x, y)| (x * y).sqrt()).sum();
    (1.0 - bc.min(1.0)).max(0.0).sqrt()
}

/// Appearance of a person in one frame; regions can be missing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Appearance {
    pub shorts: Option<Hist>,
    pub gloves: Option<Hist>,
    pub torso: Option<Hist>,
}

impl Appearance {
    /// Regions in fixed order.
    pub fn regions(&self) -> [Option<&Hist>; 3] {
        [
            self.shorts.as_ref(),
            self.gloves.as_ref(),
            self.torso.as_ref(),
        ]
    }

    /// Whether at least one region is present.
    pub fn is_empty(&self) -> bool {
        self.regions().iter().all(Option::is_none)
    }
}

/// Mean Bhattacharyya distance over the regions present in both; `None` if none is shared.
pub fn distance(a: &Appearance, b: &Appearance) -> Option<f32> {
    let mut sum = 0.0;
    let mut n = 0;
    for (x, y) in a.regions().iter().zip(b.regions().iter()) {
        if let (Some(x), Some(y)) = (x, y) {
            sum += bhattacharyya(x, y);
            n += 1;
        }
    }
    (n > 0).then(|| sum / n as f32)
}

/// Running mean of appearances (one per group); an exponential mean whose
/// time constant is the centroid window.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Centroid {
    pub appearance: Appearance,
}

fn blend(slot: &mut Option<Hist>, new: Option<&Hist>, w: f32) {
    let Some(new) = new else { return };
    match slot {
        None => *slot = Some(*new),
        Some(old) => {
            for (o, n) in old.iter_mut().zip(new.iter()) {
                *o = (1.0 - w) * *o + w * n;
            }
        }
    }
}

impl Centroid {
    /// Centroid as the mean of several appearances.
    pub fn mean_of<'a>(items: impl IntoIterator<Item = &'a Appearance>) -> Self {
        let mut sums: [Hist; 3] = [[0.0; HIST_LEN]; 3];
        let mut counts = [0usize; 3];
        for a in items {
            for (r, h) in a.regions().iter().enumerate() {
                if let Some(h) = h {
                    for (s, v) in sums[r].iter_mut().zip(h.iter()) {
                        *s += v;
                    }
                    counts[r] += 1;
                }
            }
        }
        let pick = |r: usize| {
            if counts[r] > 0 {
                normalised(sums[r])
            } else {
                None
            }
        };
        Self {
            appearance: Appearance {
                shorts: pick(0),
                gloves: pick(1),
                torso: pick(2),
            },
        }
    }

    /// Blend in an assigned appearance with weight `w` (0..1).
    pub fn update(&mut self, a: &Appearance, w: f32) {
        let w = w.clamp(0.0, 1.0);
        blend(&mut self.appearance.shorts, a.shorts.as_ref(), w);
        blend(&mut self.appearance.gloves, a.gloves.as_ref(), w);
        blend(&mut self.appearance.torso, a.torso.as_ref(), w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one_hot(i: usize) -> Hist {
        let mut h = [0.0; HIST_LEN];
        h[i] = 1.0;
        h
    }

    #[test]
    fn distance_bounds() {
        assert!(bhattacharyya(&one_hot(3), &one_hot(3)) < 1e-6);
        assert!((bhattacharyya(&one_hot(3), &one_hot(4)) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn black_and_white_fall_in_different_bins() {
        let (h1, s1, v1) = rgb_to_hsv(10, 10, 10);
        let (h2, s2, v2) = rgb_to_hsv(245, 245, 245);
        assert_ne!(bin(h1, s1, v1), bin(h2, s2, v2));
    }

    #[test]
    fn red_and_blue_fall_in_different_bins() {
        let (h1, s1, v1) = rgb_to_hsv(200, 20, 20);
        let (h2, s2, v2) = rgb_to_hsv(20, 20, 200);
        assert_ne!(bin(h1, s1, v1), bin(h2, s2, v2));
    }

    #[test]
    fn appearance_distance_uses_shared_regions() {
        let a = Appearance {
            shorts: Some(one_hot(1)),
            gloves: None,
            torso: Some(one_hot(2)),
        };
        let b = Appearance {
            shorts: Some(one_hot(1)),
            gloves: Some(one_hot(5)),
            torso: None,
        };
        assert_eq!(distance(&a, &b), Some(0.0));
        assert_eq!(distance(&a, &Appearance::default()), None);
    }
}
