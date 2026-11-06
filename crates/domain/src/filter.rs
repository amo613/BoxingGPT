//! Causal One Euro filter (Casiez et al. 2012) for keypoint smoothing.

use serde::{Deserialize, Serialize};

/// Settings of the One Euro filter; coordinates are in frame heights.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct OneEuroParams {
    /// Cutoff frequency in Hz when the point stands still.
    pub min_cutoff: f32,
    /// How fast the cutoff rises with speed (per frame height per second).
    pub beta: f32,
    /// Cutoff frequency in Hz of the speed estimate.
    pub d_cutoff: f32,
}

impl Default for OneEuroParams {
    fn default() -> Self {
        Self {
            min_cutoff: 2.5,
            beta: 1.0,
            d_cutoff: 1.0,
        }
    }
}

/// One Euro filter for one scalar signal.
#[derive(Clone, Debug)]
pub struct OneEuro {
    params: OneEuroParams,
    prev: Option<(f64, f32, f32)>,
}

fn alpha(cutoff: f32, dt: f32) -> f32 {
    let tau = 1.0 / (2.0 * std::f32::consts::PI * cutoff);
    1.0 / (1.0 + tau / dt)
}

impl OneEuro {
    /// New filter without history.
    pub fn new(params: OneEuroParams) -> Self {
        Self { params, prev: None }
    }

    /// Forget the history (after a gap or a cut).
    pub fn reset(&mut self) {
        self.prev = None;
    }

    /// Time of the last filtered sample.
    pub fn last_time(&self) -> Option<f64> {
        self.prev.map(|p| p.0)
    }

    /// Filter sample `x` taken at time `t` (seconds, increasing).
    pub fn filter(&mut self, t: f64, x: f32) -> f32 {
        let Some((t_prev, x_prev, dx_prev)) = self.prev else {
            self.prev = Some((t, x, 0.0));
            return x;
        };
        let dt = (t - t_prev) as f32;
        if dt <= 0.0 {
            return x_prev;
        }
        let dx = (x - x_prev) / dt;
        let a_d = alpha(self.params.d_cutoff, dt);
        let edx = dx_prev + a_d * (dx - dx_prev);
        let cutoff = self.params.min_cutoff + self.params.beta * edx.abs();
        let a = alpha(cutoff, dt);
        let xf = x_prev + a * (x - x_prev);
        self.prev = Some((t, xf, edx));
        xf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_signal_stays_constant() {
        let mut f = OneEuro::new(OneEuroParams::default());
        for i in 0..30 {
            assert!((f.filter(i as f64 / 30.0, 0.5) - 0.5).abs() < 1e-6);
        }
    }

    #[test]
    fn filter_is_causal_and_lags_a_step() {
        let mut f = OneEuro::new(OneEuroParams::default());
        f.filter(0.0, 0.0);
        let y = f.filter(1.0 / 30.0, 1.0);
        assert!(y > 0.0 && y < 1.0);
    }
}
