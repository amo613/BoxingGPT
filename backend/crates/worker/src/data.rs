//! In memory results of the frame stages and their NPZ files.

use std::fs::File;
use std::ops::Range;
use std::path::Path;

use anyhow::{Context, Result};
use domain::appearance::{Appearance, HIST_LEN, Hist};
use domain::keypoints::NUM_KEYPOINTS;
use domain::pose::{Keypoint, Pose};
use ndarray::{Array1, Array2, Array3};
use ndarray_npy::{NpzReader, NpzWriter};
use serde::{Deserialize, Serialize};
use vision::camera::CameraStep;

/// Analysis frames of a run.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FramesData {
    /// Original frame index per analysis frame.
    pub index: Vec<i64>,
    /// `t_video_s` per analysis frame.
    pub t: Vec<f64>,
    pub width: u32,
    pub height: u32,
    /// Analysis rate.
    pub fps: f64,
    pub step: u32,
}

/// Person boxes per frame (frame `f` owns `start[f]..start[f + 1]`).
#[derive(Clone, Debug, Default)]
pub struct DetectData {
    pub start: Vec<u32>,
    pub bbox: Vec<[f32; 4]>,
    pub score: Vec<f32>,
}

impl DetectData {
    pub fn frame(&self, f: usize) -> Range<usize> {
        self.start[f] as usize..self.start[f + 1] as usize
    }

    pub fn frames(&self) -> usize {
        self.start.len().saturating_sub(1)
    }
}

/// Raw poses of the posed detections, their appearance, and camera motion per frame.
#[derive(Clone, Debug, Default)]
pub struct PoseData {
    /// Detection index of each pose.
    pub det: Vec<u32>,
    pub kpt: Vec<Pose>,
    pub app: Vec<Appearance>,
    pub cam: Vec<CameraStep>,
}

impl PoseData {
    /// Pose index per detection (-1 when not posed).
    pub fn of_det(&self, n_det: usize) -> Vec<i32> {
        let mut v = vec![-1; n_det];
        for (p, d) in self.det.iter().enumerate() {
            v[*d as usize] = p as i32;
        }
        v
    }
}

/// Cut probabilities and cuts (a cut lies before frame `f` when `cut[f]`).
#[derive(Clone, Debug, Default)]
pub struct ShotsData {
    pub prob: Vec<f32>,
    pub cut: Vec<bool>,
}

/// Track id per detection, smoothed poses and usability per pose.
#[derive(Clone, Debug, Default)]
pub struct TrackData {
    pub det_track: Vec<i64>,
    pub smooth: Vec<Pose>,
    pub usable: Vec<bool>,
}

fn npz_writer(path: &Path) -> Result<NpzWriter<File>> {
    Ok(NpzWriter::new_compressed(
        File::create(path).with_context(|| format!("creating {}", path.display()))?,
    ))
}

fn npz_reader(path: &Path) -> Result<NpzReader<File>> {
    NpzReader::new(File::open(path).with_context(|| format!("opening {}", path.display()))?)
        .with_context(|| format!("reading {}", path.display()))
}

pub fn poses_to_array(poses: &[Pose]) -> Array3<f32> {
    let mut a = Array3::<f32>::zeros((poses.len(), NUM_KEYPOINTS, 3));
    for (i, p) in poses.iter().enumerate() {
        for (k, kp) in p.iter().enumerate() {
            a[[i, k, 0]] = kp.x;
            a[[i, k, 1]] = kp.y;
            a[[i, k, 2]] = kp.score;
        }
    }
    a
}

pub fn array_to_poses(a: &Array3<f32>) -> Vec<Pose> {
    (0..a.shape()[0])
        .map(|i| {
            let mut p = [Keypoint::default(); NUM_KEYPOINTS];
            for (k, kp) in p.iter_mut().enumerate() {
                *kp = Keypoint {
                    x: a[[i, k, 0]],
                    y: a[[i, k, 1]],
                    score: a[[i, k, 2]],
                };
            }
            p
        })
        .collect()
}

fn apps_to_array(apps: &[Appearance]) -> Array3<f32> {
    let mut a = Array3::<f32>::from_elem((apps.len(), 3, HIST_LEN), -1.0);
    for (i, ap) in apps.iter().enumerate() {
        for (r, h) in ap.regions().iter().enumerate() {
            if let Some(h) = h {
                for (j, v) in h.iter().enumerate() {
                    a[[i, r, j]] = *v;
                }
            }
        }
    }
    a
}

fn array_to_apps(a: &Array3<f32>) -> Vec<Appearance> {
    (0..a.shape()[0])
        .map(|i| {
            let get = |r: usize| -> Option<Hist> {
                if a[[i, r, 0]] < 0.0 {
                    return None;
                }
                let mut h = [0.0; HIST_LEN];
                for (j, v) in h.iter_mut().enumerate() {
                    *v = a[[i, r, j]];
                }
                Some(h)
            };
            Appearance {
                shorts: get(0),
                gloves: get(1),
                torso: get(2),
            }
        })
        .collect()
}

impl FramesData {
    pub fn save(&self, path: &Path) -> Result<()> {
        std::fs::write(path, serde_json::to_vec(self)?)?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self> {
        Ok(serde_json::from_slice(&std::fs::read(path)?)?)
    }
}

impl DetectData {
    pub fn save(&self, path: &Path) -> Result<()> {
        let mut w = npz_writer(path)?;
        w.add_array("start", &Array1::from(self.start.clone()))?;
        let mut b = Array2::<f32>::zeros((self.bbox.len(), 4));
        for (i, bb) in self.bbox.iter().enumerate() {
            for j in 0..4 {
                b[[i, j]] = bb[j];
            }
        }
        w.add_array("bbox", &b)?;
        w.add_array("score", &Array1::from(self.score.clone()))?;
        w.finish()?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self> {
        let mut r = npz_reader(path)?;
        let start: Array1<u32> = r.by_name("start")?;
        let b: Array2<f32> = r.by_name("bbox")?;
        let score: Array1<f32> = r.by_name("score")?;
        Ok(Self {
            start: start.to_vec(),
            bbox: (0..b.shape()[0])
                .map(|i| [b[[i, 0]], b[[i, 1]], b[[i, 2]], b[[i, 3]]])
                .collect(),
            score: score.to_vec(),
        })
    }
}

impl PoseData {
    pub fn save(&self, path: &Path) -> Result<()> {
        let mut w = npz_writer(path)?;
        w.add_array("det", &Array1::from(self.det.clone()))?;
        w.add_array("kpt", &poses_to_array(&self.kpt))?;
        w.add_array("app", &apps_to_array(&self.app))?;
        let mut c = Array2::<f32>::zeros((self.cam.len(), 4));
        for (i, s) in self.cam.iter().enumerate() {
            c[[i, 0]] = s.dx;
            c[[i, 1]] = s.dy;
            c[[i, 2]] = s.scale;
            c[[i, 3]] = s.response;
        }
        w.add_array("cam", &c)?;
        w.finish()?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self> {
        let mut r = npz_reader(path)?;
        let det: Array1<u32> = r.by_name("det")?;
        let kpt: Array3<f32> = r.by_name("kpt")?;
        let app: Array3<f32> = r.by_name("app")?;
        let c: Array2<f32> = r.by_name("cam")?;
        Ok(Self {
            det: det.to_vec(),
            kpt: array_to_poses(&kpt),
            app: array_to_apps(&app),
            cam: (0..c.shape()[0])
                .map(|i| CameraStep {
                    dx: c[[i, 0]],
                    dy: c[[i, 1]],
                    scale: c[[i, 2]],
                    response: c[[i, 3]],
                })
                .collect(),
        })
    }
}

impl ShotsData {
    pub fn save(&self, path: &Path) -> Result<()> {
        let mut w = npz_writer(path)?;
        w.add_array("prob", &Array1::from(self.prob.clone()))?;
        w.add_array("cut", &Array1::from(self.cut.clone()))?;
        w.finish()?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self> {
        let mut r = npz_reader(path)?;
        let prob: Array1<f32> = r.by_name("prob")?;
        let cut: Array1<bool> = r.by_name("cut")?;
        Ok(Self {
            prob: prob.to_vec(),
            cut: cut.to_vec(),
        })
    }
}

impl TrackData {
    pub fn save(&self, path: &Path) -> Result<()> {
        let mut w = npz_writer(path)?;
        w.add_array("det_track", &Array1::from(self.det_track.clone()))?;
        w.add_array("smooth", &poses_to_array(&self.smooth))?;
        w.add_array("usable", &Array1::from(self.usable.clone()))?;
        w.finish()?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self> {
        let mut r = npz_reader(path)?;
        let t: Array1<i64> = r.by_name("det_track")?;
        let s: Array3<f32> = r.by_name("smooth")?;
        let u: Array1<bool> = r.by_name("usable")?;
        Ok(Self {
            det_track: t.to_vec(),
            smooth: array_to_poses(&s),
            usable: u.to_vec(),
        })
    }
}

/// Appearance embeddings of sampled person boxes (`reid` stage), stored as
/// `i8` per value with one scale per row.
#[derive(Clone, Debug, Default)]
pub struct ReidData {
    /// Detection index of each embedding.
    pub det: Vec<u32>,
    /// L2 normalised embeddings.
    pub emb: Vec<Vec<f32>>,
    /// Probability that the box shows a boxer (NaN without the model output).
    pub boxer: Vec<f32>,
}

impl ReidData {
    pub fn save(&self, path: &Path) -> Result<()> {
        let dim = self.emb.first().map_or(0, Vec::len);
        let mut q = Array2::<i8>::zeros((self.emb.len(), dim));
        let mut scale = Vec::with_capacity(self.emb.len());
        for (i, e) in self.emb.iter().enumerate() {
            let m = e.iter().fold(0.0f32, |a, x| a.max(x.abs())).max(1e-9);
            scale.push(m / 127.0);
            for (j, x) in e.iter().enumerate() {
                q[[i, j]] = (x / m * 127.0).round() as i8;
            }
        }
        let mut w = npz_writer(path)?;
        w.add_array("det", &Array1::from(self.det.clone()))?;
        w.add_array("emb", &q)?;
        w.add_array("scale", &Array1::from(scale))?;
        w.add_array("boxer", &Array1::from(self.boxer.clone()))?;
        w.finish()?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self> {
        let mut r = npz_reader(path)?;
        let det: Array1<u32> = r.by_name("det")?;
        let q: Array2<i8> = r.by_name("emb")?;
        let scale: Array1<f32> = r.by_name("scale")?;
        let boxer: Array1<f32> = r.by_name("boxer")?;
        let emb = (0..q.shape()[0])
            .map(|i| {
                let v: Vec<f32> = q.row(i).iter().map(|x| *x as f32 * scale[i]).collect();
                let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
                v.into_iter().map(|x| x / n).collect()
            })
            .collect();
        Ok(Self {
            det: det.to_vec(),
            emb,
            boxer: boxer.to_vec(),
        })
    }
}

/// Write named f32/i64/u8 arrays of the fighter export used by the ML workbench.
pub fn npz_create(path: &Path) -> Result<NpzWriter<File>> {
    npz_writer(path)
}
