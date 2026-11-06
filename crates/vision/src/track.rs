//! `track`: ByteTrack (crate `trackforge`) plus an appearance check that
//! splits a track when its colours change for good.

use std::collections::HashMap;

use domain::appearance::{Appearance, Centroid, distance};
use serde::{Deserialize, Serialize};
use trackforge::trackers::byte_track::{ByteTrack, ByteTrackParams};
use trackforge::trackers::common::CommonParams;

use crate::detect::Detection;

/// Settings of the stage (section `[track]` of `analysis.toml`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackConfig {
    pub track_thresh: f32,
    pub det_thresh: f32,
    pub match_thresh: f32,
    pub second_match_thresh: f32,
    /// A lost track is kept this long.
    pub buffer_s: f64,
    /// Appearance farther than this from the track's running appearance is a mismatch…
    pub split_distance: f32,
    /// …and this many mismatches in a row split the track.
    pub split_after: u32,
    /// Weight of a new appearance in the running appearance of a track.
    pub appearance_weight: f32,
}

impl Default for TrackConfig {
    fn default() -> Self {
        Self {
            track_thresh: 0.5,
            det_thresh: 0.6,
            match_thresh: 0.8,
            second_match_thresh: 0.5,
            buffer_s: 1.0,
            split_distance: 0.45,
            split_after: 5,
            appearance_weight: 0.1,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Look {
    centroid: Option<Centroid>,
    mismatches: u32,
}

/// Frame by frame tracker with stable ids across appearance splits.
pub struct Tracker {
    bt: ByteTrack,
    cfg: TrackConfig,
    fps: f64,
    ids: HashMap<u64, u64>,
    looks: HashMap<u64, Look>,
    next_id: u64,
}

impl Tracker {
    /// New tracker for an analysis rate of `fps`.
    pub fn new(cfg: TrackConfig, fps: f64) -> Self {
        let bt = Self::byte_track(&cfg, fps);
        Self {
            bt,
            cfg,
            fps,
            ids: HashMap::new(),
            looks: HashMap::new(),
            next_id: 1,
        }
    }

    fn byte_track(cfg: &TrackConfig, fps: f64) -> ByteTrack {
        ByteTrack::from_params(ByteTrackParams {
            common: CommonParams {
                max_age: (cfg.buffer_s * fps).round().max(1.0) as usize,
                min_hits: 1,
            },
            track_thresh: cfg.track_thresh,
            match_thresh: cfg.match_thresh,
            det_thresh: cfg.det_thresh,
            second_match_thresh: cfg.second_match_thresh,
        })
    }

    /// Forget all tracks (after a cut); ids keep increasing.
    pub fn reset(&mut self) {
        self.bt = Self::byte_track(&self.cfg, self.fps);
        self.ids.clear();
        self.looks.clear();
    }

    /// Track id per detection (`None` for detections not in an active track).
    pub fn update(&mut self, dets: &[Detection]) -> Vec<Option<u64>> {
        let input = dets.iter().map(|d| (d.bbox, d.score, 0i64)).collect();
        let tracks = self.bt.update(input);
        let mut out = vec![None; dets.len()];
        for t in tracks {
            let Some(i) = t.det_ind else { continue };
            if i >= out.len() || t.frame_id == 0 {
                continue;
            }
            let next = &mut self.next_id;
            let id = *self.ids.entry(t.track_id).or_insert_with(|| {
                let id = *next;
                *next += 1;
                id
            });
            out[i] = Some(id);
        }
        out
    }

    /// Check the appearance of track `id` in this frame; returns the id to use
    /// (a new one after a split).
    pub fn observe(&mut self, id: u64, a: &Appearance) -> u64 {
        if a.is_empty() {
            return id;
        }
        let look = self.looks.entry(id).or_default();
        let Some(c) = look.centroid.as_mut() else {
            look.centroid = Some(Centroid::mean_of([a]));
            return id;
        };
        match distance(&c.appearance, a) {
            Some(d) if d > self.cfg.split_distance => {
                look.mismatches += 1;
                if look.mismatches >= self.cfg.split_after {
                    let new_id = self.next_id;
                    self.next_id += 1;
                    for v in self.ids.values_mut() {
                        if *v == id {
                            *v = new_id;
                        }
                    }
                    self.looks.remove(&id);
                    self.looks.insert(
                        new_id,
                        Look {
                            centroid: Some(Centroid::mean_of([a])),
                            mismatches: 0,
                        },
                    );
                    return new_id;
                }
            }
            _ => {
                look.mismatches = 0;
                c.update(a, self.cfg.appearance_weight);
            }
        }
        id
    }
}
