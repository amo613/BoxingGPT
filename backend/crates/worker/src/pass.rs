//! The frame pass: one decode of the window runs `detect`, `pose` (raw
//! keypoints, appearance, camera motion) and the thumbnails of `shots`.

use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result, anyhow};
use domain::appearance::{HIST_LEN, Hist, bin, normalised, rgb_to_hsv};
use domain::pose::Pose;
use media::Window;
use media::decode::{Frame, VideoDecoder};
use media::probe::MediaInfo;
use vision::appearance::extract;
use vision::camera::CameraMotion;
use vision::detect::{Detection, PersonDetector, Prepared};
use vision::image_ops::area_downscale;
use vision::pose::PoseEstimator;
use vision::shots::{ShotBoundary, THUMB_H, THUMB_W};

use crate::config::AnalysisConfig;
use crate::data::{DetectData, FramesData, PoseData};

/// Everything the pass produces.
pub struct PassOutput {
    pub frames: FramesData,
    pub detect: DetectData,
    pub pose: PoseData,
    pub shot_prob: Vec<f32>,
    /// Colour histogram of each thumbnail (for the flash check of cuts).
    pub frame_hist: Vec<Hist>,
}

struct Decoded {
    frame: Frame,
    prepared: Prepared,
    thumb: Vec<u8>,
    grey: Vec<f32>,
}

/// Models of the pass.
pub struct PassModels {
    pub detector: PersonDetector,
    pub pose: PoseEstimator,
    pub shots: ShotBoundary,
}

fn thumb_hist(thumb: &[u8]) -> Hist {
    let mut h: Hist = [0.0; HIST_LEN];
    for p in thumb.chunks_exact(3) {
        let (hh, s, v) = rgb_to_hsv(p[0], p[1], p[2]);
        h[bin(hh, s, v)] += 1.0;
    }
    normalised(h).unwrap_or([0.0; HIST_LEN])
}

/// Box around the confident keypoints of a pose (x, y, w, h), widened a little
/// for arms that move on; `None` with fewer than four confident points.
fn keypoint_box(p: &Pose, min_score: f32, size: (u32, u32)) -> Option<[f32; 4]> {
    let pts: Vec<(f32, f32)> = p
        .iter()
        .filter(|k| k.score >= min_score)
        .map(|k| (k.x, k.y))
        .collect();
    if pts.len() < 4 {
        return None;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for (x, y) in pts {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    let (w, h) = (x1 - x0, y1 - y0);
    let x0 = (x0 - 0.15 * w).max(0.0);
    let y0 = (y0 - 0.12 * h).max(0.0);
    let x1 = (x1 + 0.15 * w).min(size.0 as f32);
    let y1 = (y1 + 0.05 * h).min(size.1 as f32);
    (x1 > x0 && y1 > y0).then_some([x0, y0, x1 - x0, y1 - y0])
}

/// Run the pass over `window` of `video`.
#[allow(clippy::too_many_arguments)]
pub fn run(
    video: &Path,
    info: &MediaInfo,
    window: Window,
    size: (u32, u32),
    step: u32,
    cfg: &AnalysisConfig,
    models: PassModels,
) -> Result<PassOutput> {
    let PassModels {
        mut detector,
        pose: mut poser,
        shots,
    } = models;
    // The decode thread also prepares the detector input, the shot thumbnail and
    // the small grey image of the camera motion, so the main thread only runs models.
    let (frame_tx, frame_rx) = crossbeam_channel::bounded::<Decoded>(6);
    let mut decoder = VideoDecoder::spawn(video, info, window, step, size)?;
    let det_input = detector.input();
    let cam_small = CameraMotion::new(size.0, size.1);
    let decode_thread = std::thread::spawn(move || -> Result<()> {
        while let Some(frame) = decoder.next_frame()? {
            let prepared = det_input.prepare(&frame.image)?;
            let thumb = area_downscale(&frame.image, THUMB_W, THUMB_H);
            let grey = cam_small.small_grey(&frame.image);
            if frame_tx
                .send(Decoded {
                    frame,
                    prepared,
                    thumb,
                    grey,
                })
                .is_err()
            {
                break;
            }
        }
        Ok(())
    });
    let (thumb_tx, thumb_rx) = crossbeam_channel::bounded::<Vec<u8>>(256);
    let shots_thread = std::thread::spawn(move || -> Result<Vec<f32>> {
        let mut sb = shots;
        for t in thumb_rx {
            sb.push(t)?;
        }
        Ok(sb.finish()?)
    });

    let pr = cfg.pose.rules();
    let mut camera = CameraMotion::new(size.0, size.1);
    let mut frames = FramesData {
        index: Vec::new(),
        t: Vec::new(),
        width: size.0,
        height: size.1,
        fps: info.fps() / step as f64,
        step,
    };
    let mut detect = DetectData {
        start: vec![0],
        ..Default::default()
    };
    let mut pose = PoseData::default();
    let mut frame_hist = Vec::new();
    let foot_min = size.1 as f32 * cfg.decode.top_excluded;
    let started = Instant::now();
    let mut last_log = Instant::now();
    // Boxes of the posed persons for frames without a detector run.
    let mut follow: Vec<Detection> = Vec::new();
    let total = ((window.end_s.unwrap_or(info.duration_s) - window.start_s) * info.fps()
        / step as f64)
        .max(1.0);
    for Decoded {
        frame,
        prepared,
        thumb,
        grey,
    } in frame_rx
    {
        let img = &frame.image;
        let every = cfg.decode.detect_every.max(1);
        let dets: Vec<Detection> =
            if every == 1 || frames.index.len().is_multiple_of(every) || follow.is_empty() {
                detector.detect_prepared(&prepared)?
            } else {
                follow.clone()
            };
        let mut order: Vec<usize> = (0..dets.len())
            .filter(|&i| dets[i].bbox[1] + dets[i].bbox[3] > foot_min)
            .collect();
        // Largest first, but persons cut off by the bottom edge (spectators in
        // front of a far camera) only after everyone standing fully in the picture;
        // a tall cut off person is a close up (a fighter on TV) and keeps its place.
        let bottom = size.1 as f32 * cfg.decode.bottom_cut;
        let close_up = size.1 as f32 * cfg.decode.close_up;
        let cut =
            |i: usize| dets[i].bbox[1] + dets[i].bbox[3] > bottom && dets[i].bbox[3] < close_up;
        order.sort_by(|&a, &b| {
            cut(a).cmp(&cut(b)).then(
                (dets[b].bbox[2] * dets[b].bbox[3]).total_cmp(&(dets[a].bbox[2] * dets[a].bbox[3])),
            )
        });
        order.truncate(cfg.decode.max_posed_persons);
        let boxes: Vec<[f32; 4]> = order.iter().map(|&i| dets[i].bbox).collect();
        let poses = if boxes.is_empty() {
            Vec::new()
        } else {
            poser.estimate(img, &boxes)?
        };
        follow = order
            .iter()
            .zip(poses.iter())
            .filter_map(|(k, p)| {
                keypoint_box(p, cfg.pose.min_keypoint_score, size).map(|b| Detection {
                    bbox: b,
                    score: dets[*k].score,
                })
            })
            .collect();
        let base = detect.bbox.len() as u32;
        for (k, p) in order.iter().zip(poses.iter()) {
            pose.det.push(base + *k as u32);
            pose.app.push(extract(img, p, &pr));
            pose.kpt.push(*p);
        }
        let all_boxes: Vec<[f32; 4]> = dets.iter().map(|d| d.bbox).collect();
        pose.cam.push(camera.update_small(grey, size, &all_boxes));
        for d in &dets {
            detect.bbox.push(d.bbox);
            detect.score.push(d.score);
        }
        detect.start.push(detect.bbox.len() as u32);
        frame_hist.push(thumb_hist(&thumb));
        thumb_tx
            .send(thumb)
            .map_err(|_| anyhow!("shot thread stopped"))?;
        frames.t.push(info.time_of(frame.index));
        frames.index.push(frame.index);
        if last_log.elapsed().as_secs_f64() >= 10.0 {
            let n = frames.index.len() as f64;
            tracing::info!(
                "pass: {:.0}% ({} frames, {:.1} fps, {:.2}x real time)",
                100.0 * n / total,
                n,
                n / started.elapsed().as_secs_f64(),
                (n / frames.fps) / started.elapsed().as_secs_f64()
            );
            last_log = Instant::now();
        }
    }
    drop(thumb_tx);
    decode_thread
        .join()
        .map_err(|_| anyhow!("decoder thread panicked"))?
        .context("decode_failed")?;
    let shot_prob = shots_thread
        .join()
        .map_err(|_| anyhow!("shot thread panicked"))??;
    tracing::info!(
        "pass done: {} frames in {:.1} s ({:.2}x real time)",
        frames.index.len(),
        started.elapsed().as_secs_f64(),
        (frames.index.len() as f64 / frames.fps) / started.elapsed().as_secs_f64().max(1e-9)
    );
    Ok(PassOutput {
        frames,
        detect,
        pose,
        shot_prob,
        frame_hist,
    })
}
