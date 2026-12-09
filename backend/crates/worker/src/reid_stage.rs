//! `reid`: appearance embeddings of every posed and tracked person, sampled at
//! `reid.rate_hz` (a second decode of the window, only every k-th analysis frame).

use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result};
use media::Window;
use media::decode::VideoDecoder;
use media::probe::MediaInfo;
use vision::reid::ReidEmbedder;

use crate::config::ReidCfg;
use crate::data::{DetectData, FramesData, PoseData, ReidData, TrackData};

/// Analysis frames between two samples (at least 1).
pub fn sample_every(frames: &FramesData, cfg: &ReidCfg) -> u32 {
    ((frames.fps / cfg.rate_hz).round() as u32).max(1)
}

/// Run the stage over the window.
#[allow(clippy::too_many_arguments)]
pub fn run(
    video: &Path,
    info: &MediaInfo,
    window: Window,
    frames: &FramesData,
    det: &DetectData,
    pose: &PoseData,
    tr: &TrackData,
    embedder: &mut ReidEmbedder,
    cfg: &ReidCfg,
) -> Result<ReidData> {
    let started = Instant::now();
    let k = sample_every(frames, cfg);
    let by_index: HashMap<i64, usize> = frames
        .index
        .iter()
        .enumerate()
        .map(|(f, i)| (*i, f))
        .collect();
    // Posed and tracked detections per frame (the candidates of `groups`).
    let mut per_frame: Vec<Vec<u32>> = vec![Vec::new(); frames.index.len()];
    for (p, d) in pose.det.iter().enumerate() {
        if tr.det_track[*d as usize] >= 0 && tr.usable[p] {
            let f = det.start.partition_point(|s| *s <= *d) - 1;
            per_frame[f].push(*d);
        }
    }
    let mut decoder = VideoDecoder::spawn(
        video,
        info,
        window,
        frames.step * k,
        (frames.width, frames.height),
    )?;
    let mut out = ReidData::default();
    while let Some(frame) = decoder.next_frame()? {
        let Some(&f) = by_index.get(&frame.index) else {
            continue;
        };
        let dets = &per_frame[f];
        if dets.is_empty() {
            continue;
        }
        let boxes: Vec<[f32; 4]> = dets.iter().map(|d| det.bbox[*d as usize]).collect();
        let emb = embedder.embed(&frame.image, &boxes).context("reid")?;
        for (d, e) in dets.iter().zip(emb) {
            out.det.push(*d);
            out.boxer.push(e.boxer.unwrap_or(f32::NAN));
            out.emb.push(e.vector);
        }
    }
    tracing::info!(
        "reid: {} embeddings every {} frames in {:.1} s",
        out.det.len(),
        k,
        started.elapsed().as_secs_f64()
    );
    Ok(out)
}
