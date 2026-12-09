//! Control video: the analysis frames with the detailed skeleton, groups or
//! corners, stance, wrist trails, strikes, round state and cuts.

use std::collections::VecDeque;
use std::path::Path;
use std::time::Instant;

use anyhow::{Result, anyhow};
use domain::events::{Group, Hand};
use domain::keypoints::kp;
use domain::rounds::SecondState;
use image::RgbImage;
use media::Window;
use media::decode::VideoDecoder;
use media::encode::VideoEncoder;
use media::overlay::{Flash, OverlayFrame, OverlayPerson, Painter, Tint};
use media::probe::MediaInfo;

use crate::config::AnalysisConfig;
use crate::data::{DetectData, FramesData, TrackData};
use crate::groups_stage::GroupsResult;
use crate::rounds_stage::{Corners, RoundsResult};
use crate::stages::Segment;

/// Seconds a strike stays in the list of recent strikes.
const STRIKE_LIST_S: f64 = 4.0;
/// Strikes listed at most.
const STRIKE_LIST_MAX: usize = 4;

/// A strike to highlight (from labels or the model).
#[derive(Clone, Debug)]
pub struct StrikeMark {
    pub t: f64,
    pub group: Group,
    pub hand: Hand,
    pub text: String,
}

/// A rule event shown as a banner from `start` to `end` (lower `rank` wins).
pub struct EventMark {
    pub start: f64,
    pub end: f64,
    pub rank: u8,
    pub text: String,
}

/// Recent wrist positions of a group's fighter.
pub struct Trail {
    t: f64,
    track: i64,
    left: Option<(f32, f32)>,
    right: Option<(f32, f32)>,
}

/// Everything the overlay reads.
pub struct OverlayInput<'a> {
    pub frames: &'a FramesData,
    pub det: &'a DetectData,
    pub tr: &'a TrackData,
    pub gr: &'a GroupsResult,
    pub segs: &'a [Segment],
    pub rounds: &'a RoundsResult,
    pub corners: &'a Corners,
    pub strikes: &'a [StrikeMark],
    pub events: &'a [EventMark],
    pub cuts: &'a [bool],
    pub round_length_s: f64,
    /// Pose index per detection (-1 when not posed).
    pub pose_of: &'a [i32],
}

fn mmss(s: f64) -> String {
    let s = s.max(0.0);
    format!("{:02}:{:04.1}", (s / 60.0).floor() as u32, s % 60.0)
}

fn tint_of(g: Group, c: &Corners) -> Tint {
    match (&c.a_corner, g) {
        (Some(a), Group::A) if a == "red" => Tint::Red,
        (Some(a), Group::A) if a == "blue" => Tint::Blue,
        (Some(a), Group::B) if a == "red" => Tint::Blue,
        (Some(a), Group::B) if a == "blue" => Tint::Red,
        (_, Group::A) => Tint::GroupA,
        (_, Group::B) => Tint::GroupB,
    }
}

fn corner_word(g: Group, c: &Corners) -> &'static str {
    match tint_of(g, c) {
        Tint::Red => "Rot",
        Tint::Blue => "Blau",
        _ => "",
    }
}

fn build(
    inp: &OverlayInput,
    f: usize,
    trails: &[VecDeque<Trail>; 2],
    cfg: &AnalysisConfig,
) -> OverlayFrame {
    let t = inp.frames.t[f];
    let pose_of_det = |d: usize| (inp.pose_of[d] >= 0).then(|| inp.pose_of[d] as usize);
    let mut persons = Vec::new();
    for d in inp.det.frame(f) {
        let p = pose_of_det(d);
        let role = inp.gr.role[d];
        let group = match inp.gr.group[d] {
            0 => Some(Group::A),
            1 => Some(Group::B),
            _ => None,
        };
        let (tint, label) = match (group, role) {
            (Some(g), _) => {
                let stance = match inp.gr.stance[f][g.index()] {
                    0 => "Orthodox",
                    1 => "Rechtsausleger",
                    _ => "Auslage ?",
                };
                let cw = corner_word(g, inp.corners);
                let name = if g == Group::A { "A" } else { "B" };
                let label = if cw.is_empty() {
                    format!("{name} · {stance} · #{}", inp.tr.det_track[d])
                } else {
                    format!("{name} · {cw} · {stance} · #{}", inp.tr.det_track[d])
                };
                (tint_of(g, inp.corners), label)
            }
            (None, 2) => (Tint::Referee, "Ringrichter".to_string()),
            _ => (Tint::Other, String::new()),
        };
        if p.is_none() && tint == Tint::Other {
            continue;
        }
        let mut person = OverlayPerson {
            pose: p.map(|p| inp.tr.smooth[p]),
            bbox: inp.det.bbox[d],
            tint,
            label,
            trails: [Vec::new(), Vec::new()],
            flashes: Vec::new(),
        };
        if let Some(g) = group {
            // Only this track's recent wrist points, cut at jumps.
            let track = inp.tr.det_track[d];
            let max_jump = inp.det.bbox[d][3] * 0.35;
            for side in 0..2 {
                let mut pts: Vec<(f32, f32)> = Vec::new();
                for tp in trails[g.index()].iter().filter(|tp| tp.track == track) {
                    let Some(p) = (if side == 0 { tp.left } else { tp.right }) else {
                        continue;
                    };
                    if pts.last().is_some_and(|q| {
                        ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt() > max_jump
                    }) {
                        pts.clear();
                    }
                    pts.push(p);
                }
                person.trails[side] = pts;
            }
            for s in inp
                .strikes
                .iter()
                .filter(|s| s.group == g && t >= s.t && t - s.t <= cfg.overlay.flash_s)
            {
                person.flashes.push(Flash {
                    hand: s.hand,
                    age_s: (t - s.t) as f32,
                    text: s.text.clone(),
                });
            }
        }
        persons.push(person);
    }
    let round = inp
        .rounds
        .rounds
        .iter()
        .find(|r| t >= r.start_s && t < r.end_s);
    let sec = ((t - inp.rounds.t0).floor().max(0.0) as usize)
        .min(inp.rounds.states.len().saturating_sub(1));
    let state = match inp.rounds.states.get(sec) {
        Some(SecondState::Fighting) => "Kampf",
        Some(SecondState::Break) => "Pause",
        _ => "unklar",
    };
    let seg = inp
        .segs
        .iter()
        .find(|s| f >= s.start_frame && f < s.end_frame);
    let mut hud = vec![format!("Zeit {} · Bild {}", mmss(t), inp.frames.index[f])];
    hud.push(match round {
        Some(r) => format!(
            "Runde {} · {} / {}",
            r.round,
            mmss(t - r.start_s),
            mmss(inp.round_length_s)
        ),
        None => {
            let after = inp.rounds.rounds.iter().rev().find(|r| t >= r.end_s);
            match after {
                Some(r) if inp.rounds.rounds.last().is_some_and(|l| l.round == r.round) => {
                    "nach der letzten Runde".into()
                }
                Some(r) => format!("Pause nach Runde {}", r.round),
                None => "vor Runde 1".into(),
            }
        }
    });
    hud.push(format!(
        "Zustand: {state} · Abschnitt: {}",
        seg.map_or("?", |s| if s.kind == "live_ring" {
            "Ringansicht"
        } else {
            "andere Ansicht"
        })
    ));
    let corner_txt = match &inp.corners.a_corner {
        Some(c) => format!(
            "Ecken: A = {} ({:.0} %, {})",
            if c == "red" { "Rot" } else { "Blau" },
            inp.corners.confidence * 100.0,
            inp.corners.method
        ),
        None => "Ecken: offen (Bestätigung nötig)".into(),
    };
    hud.push(corner_txt);
    // The last strikes with their full text, readable longer than the flash at the hand.
    let recent: Vec<&StrikeMark> = inp
        .strikes
        .iter()
        .filter(|s| t >= s.t && t - s.t <= STRIKE_LIST_S)
        .collect();
    for s in recent.iter().rev().take(STRIKE_LIST_MAX) {
        let name = if s.group == Group::A { "A" } else { "B" };
        let hand = if s.hand == Hand::Left {
            "links"
        } else {
            "rechts"
        };
        hud.push(format!("{name} {hand}: {}", s.text));
    }
    let mut tally = Vec::new();
    if let Some(r) = round {
        for g in [Group::A, Group::B] {
            let n = inp
                .strikes
                .iter()
                .filter(|s| s.group == g && s.t >= r.start_s && s.t <= t)
                .count();
            let cw = corner_word(g, inp.corners);
            let name = if g == Group::A { "A" } else { "B" };
            tally.push((tint_of(g, inp.corners), format!("{name} {cw}  {n} Schläge")));
        }
    }
    let last_cut = (1..=f).rev().find(|&g| inp.cuts[g]);
    let banner = if last_cut.is_some_and(|c| ((f - c) as f64) < 0.4 * inp.frames.fps) {
        Some("SCHNITT".to_string())
    } else {
        let event = inp
            .events
            .iter()
            .filter(|e| t >= e.start && t <= e.end)
            .min_by_key(|e| e.rank)
            .map(|e| e.text.clone());
        event.or_else(|| {
            round
                .filter(|r| t - r.start_s < 1.5)
                .map(|r| format!("RUNDE {}", r.round))
        })
    };
    OverlayFrame {
        persons,
        hud,
        tally,
        banner,
    }
}

/// Decode the window again and write the control video.
#[allow(clippy::too_many_arguments)]
pub fn run(
    video: &Path,
    info: &MediaInfo,
    window: Window,
    size: (u32, u32),
    step: u32,
    inp: &OverlayInput,
    painter: &Painter,
    out: &Path,
    cfg: &AnalysisConfig,
) -> Result<()> {
    let mut dec = VideoDecoder::spawn(video, info, window, step, size)?;
    let mut enc = VideoEncoder::spawn(
        out,
        size,
        (info.fps_num, info.fps_den * step),
        Some((video, window)),
    )?;
    let mut trails: [VecDeque<Trail>; 2] = [VecDeque::new(), VecDeque::new()];
    let threads = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .max(2);
    let mut batch: Vec<(RgbImage, OverlayFrame)> = Vec::with_capacity(threads * 2);
    let mut f = 0usize;
    let started = Instant::now();
    let flush = |batch: &mut Vec<(RgbImage, OverlayFrame)>, enc: &mut VideoEncoder| -> Result<()> {
        std::thread::scope(|s| {
            let chunk = batch.len().div_ceil(threads).max(1);
            for part in batch.chunks_mut(chunk) {
                s.spawn(move || {
                    for (img, of) in part.iter_mut() {
                        let (img, of): (&mut RgbImage, &OverlayFrame) = (img, of);
                        painter.draw(img, of);
                    }
                });
            }
        });
        for (img, _) in batch.drain(..) {
            enc.write(&img)?;
        }
        Ok(())
    };
    while let Some(frame) = dec.next_frame()? {
        if f >= inp.frames.index.len() {
            break;
        }
        if frame.index != inp.frames.index[f] {
            return Err(anyhow!("overlay decode out of step at frame {f}"));
        }
        let t = inp.frames.t[f];
        for g in 0..2 {
            if inp.cuts[f] {
                trails[g].clear();
            }
            let p = inp.gr.fighter_pose[f][g];
            let d = inp.gr.fighter_det[f][g];
            if p >= 0 && d >= 0 {
                let pose = &inp.tr.smooth[p as usize];
                let pr = cfg.pose.rules();
                trails[g].push_back(Trail {
                    t,
                    track: inp.tr.det_track[d as usize],
                    left: pr.point(pose, kp::L_WRIST),
                    right: pr.point(pose, kp::R_WRIST),
                });
            }
            while trails[g]
                .front()
                .is_some_and(|tp| t - tp.t > cfg.overlay.trail_s)
            {
                trails[g].pop_front();
            }
        }
        let of = build(inp, f, &trails, cfg);
        batch.push((frame.image, of));
        if batch.len() >= threads * 2 {
            flush(&mut batch, &mut enc)?;
        }
        f += 1;
        if f.is_multiple_of(1500) {
            tracing::info!(
                "overlay: {f} frames ({:.1} fps)",
                f as f64 / started.elapsed().as_secs_f64()
            );
        }
    }
    flush(&mut batch, &mut enc)?;
    enc.finish()?;
    tracing::info!(
        "overlay written: {} ({f} frames, {:.1} s)",
        out.display(),
        started.elapsed().as_secs_f64()
    );
    Ok(())
}
