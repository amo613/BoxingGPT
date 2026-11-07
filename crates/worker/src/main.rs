//! BoxingGPT worker. Phase 1 runs the analysis chain locally on a video file:
//! `worker analyze <video>` writes events, rounds, stage files and a control video.

// Stages walk many per frame arrays side by side; index loops read clearer there.
#![allow(clippy::needless_range_loop)]

mod cache;
mod config;
mod data;
mod env;
mod groups_stage;
mod overlay_stage;
mod pass;
mod reid_stage;
mod rounds_stage;
mod stages;
mod strikes_stage;

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use domain::events::{Group, Hand};
use media::Window;
use media::overlay::Painter;
use media::probe::probe;
use serde_json::{Value, json};
use vision::models::{Ep, ModelsToml, Runtime, load};

use crate::cache::{Cache, media_sha256, stage_key};
use crate::config::AnalysisConfig;
use crate::data::{DetectData, FramesData, PoseData, ReidData, ShotsData, TrackData};
use crate::env::Env;
use crate::overlay_stage::{OverlayInput, StrikeMark};

#[derive(Parser)]
#[command(name = "worker", about = "BoxingGPT analysis worker")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Analyse a video file: stages up to `write`, plus the control video.
    Analyze {
        video: PathBuf,
        /// Output folder (default MEDIA_ROOT/runs/<video folder name>).
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long, default_value_t = 0.0)]
        start_s: f64,
        #[arg(long)]
        end_s: Option<f64>,
        /// Scheduled round length (else 180 s).
        #[arg(long)]
        round_length_s: Option<f64>,
        /// Skip the control video.
        #[arg(long)]
        no_overlay: bool,
        /// Run every model on the CPU.
        #[arg(long)]
        cpu: bool,
        /// Folder with strike_labels_v1 files of this video, shown in the control video.
        #[arg(long)]
        labels: Option<PathBuf>,
    },
    /// Verify every model of models.toml and reproduce golden.npz on CPU and CoreML.
    CheckModels,
}

/// Gong probabilities every 0.25 s (log mel frames of 10 ms).
const GONG_HOP_FRAMES: usize = 25;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,ort=warn".into()),
        )
        .with_target(false)
        .init();
    let cli = Cli::parse();
    let env = Env::load()?;
    match cli.cmd {
        Cmd::Analyze {
            video,
            out,
            start_s,
            end_s,
            round_length_s,
            no_overlay,
            cpu,
            labels,
        } => analyze(
            &env,
            &video,
            out,
            Window { start_s, end_s },
            round_length_s,
            !no_overlay,
            cpu,
            labels,
        ),
        Cmd::CheckModels => check_models(&env),
    }
}

/// Bump when a stage's code changes its output.
const CODE_VERSION: u32 = 1;

fn read_labels(dir: &Path) -> Result<Vec<StrikeMark>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.extension().is_some_and(|x| x == "json") {
            let v: Value = serde_json::from_slice(&std::fs::read(&p)?)?;
            for s in v["strikes"].as_array().into_iter().flatten() {
                let group = if s["group"] == "A" {
                    Group::A
                } else {
                    Group::B
                };
                let hand = if s["hand"] == "left" {
                    Hand::Left
                } else {
                    Hand::Right
                };
                let limb = s["limb"].as_str().unwrap_or("");
                let text = match (hand, limb) {
                    (_, "lead_hand") => "Führhand",
                    (_, "rear_hand") => "Schlaghand",
                    (Hand::Left, _) => "links",
                    (Hand::Right, _) => "rechts",
                };
                if let Some(t) = s["t_s"].as_f64() {
                    out.push(StrikeMark {
                        t,
                        group,
                        hand,
                        text: text.to_string(),
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| a.t.total_cmp(&b.t));
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn analyze(
    env: &Env,
    video: &Path,
    out: Option<PathBuf>,
    window: Window,
    round_length_s: Option<f64>,
    overlay: bool,
    cpu: bool,
    labels: Option<PathBuf>,
) -> Result<()> {
    let started = Instant::now();
    let cfg = AnalysisConfig::read(&env.config_dir.join("analysis.toml"))?;
    let models_toml = ModelsToml::read(&env.config_dir.join("models.toml"))?;
    let info = probe(video).context("decode_failed")?;
    if info.fps() < 23.9 {
        bail!("video_unsuitable: fps_too_low ({:.2})", info.fps());
    }
    if info.width.min(info.height) < 360 {
        bail!(
            "video_unsuitable: resolution_too_low ({}x{})",
            info.width,
            info.height
        );
    }
    if !info.constant_frame_rate() {
        bail!(
            "non_constant_frame_rate (nominal {:.3}, average {:.3})",
            info.fps(),
            info.avg_fps
        );
    }
    let end = window.end_s.unwrap_or(info.duration_s);
    if end - window.start_s > 6.0 * 3600.0 {
        bail!("video_unsuitable: video_too_long");
    }
    let bout_video_id = video
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "video".into());
    let out = out.unwrap_or_else(|| env.media_root.join("runs").join(&bout_video_id));
    std::fs::create_dir_all(&out)?;
    let cache = Cache::new(env.media_root.join("analysis"));
    let media_sha = media_sha256(video)?;
    let step = info.analysis_step();
    let decode_h = env.decode_height.unwrap_or(cfg.decode.max_height);
    let size = media::decode::decode_size(&info, decode_h);
    let rt = Runtime::new(&env.ort_dylib, cpu, env.coreml_cache_dir.clone())?;
    let ep = rt.ep;
    let m_det = load(
        &env.model_dir,
        "person-detector",
        models_toml.version("person-detector")?,
    )?;
    let m_pose = load(&env.model_dir, "pose", models_toml.version("pose")?)?;
    let m_shot = load(
        &env.model_dir,
        "shot-boundary",
        models_toml.version("shot-boundary")?,
    )?;
    let base = json!({
        "media_sha256": media_sha, "window": [window.start_s, window.end_s], "step": step, "size": [size.0, size.1],
        "ort": Runtime::version(),
    });
    let k_detect = stage_key(
        "detect",
        CODE_VERSION,
        &json!({"base": base, "model": m_det.id(), "ep": ep.as_str(), "cfg": [&cfg.decode, &cfg.detect]}),
    );
    let k_pose = stage_key(
        "pose",
        CODE_VERSION,
        &json!({"detect": k_detect, "model": m_pose.id(), "ep": ep.as_str(), "cfg": &cfg.pose}),
    );
    let k_shots = stage_key(
        "shots",
        CODE_VERSION,
        &json!({"base": base, "model": m_shot.id(), "cfg": &cfg.shots}),
    );
    let mut stages = serde_json::Map::new();
    let (frames, det, pose, shots) = if cache.has(&k_detect)
        && cache.has(&k_pose)
        && cache.has(&k_shots)
    {
        tracing::info!("detect, pose, shots from cache");
        for (s, k) in [
            ("detect", &k_detect),
            ("pose", &k_pose),
            ("shots", &k_shots),
        ] {
            stages.insert(s.into(), json!({"key": k, "cache_hit": true}));
        }
        (
            FramesData::load(&cache.dir(&k_detect).join("frames.json"))?,
            DetectData::load(&cache.dir(&k_detect).join("detect.npz"))?,
            PoseData::load(&cache.dir(&k_pose).join("pose.npz"))?,
            ShotsData::load(&cache.dir(&k_shots).join("shots.npz"))?,
        )
    } else {
        let t = Instant::now();
        let models = pass::PassModels {
            detector: vision::detect::PersonDetector::new(&rt, &m_det, ep, cfg.detect.clone())?,
            pose: vision::pose::PoseEstimator::new(&rt, &m_pose, ep)?,
            shots: vision::shots::ShotBoundary::new(&rt, &m_shot, vision::shots::EP)?,
        };
        let p = pass::run(video, &info, window, size, step, &cfg, models)?;
        if p.frames.index.is_empty() {
            bail!("decode_failed: no frames in the window");
        }
        let shots = stages::cuts(&p.shot_prob, &p.frame_hist, p.frames.fps, &cfg);
        let w = cache.begin(&k_detect)?;
        p.frames.save(&w.path("frames.json"))?;
        p.detect.save(&w.path("detect.npz"))?;
        w.commit("detect", json!({"model": m_det.id(), "ep": ep.as_str()}))?;
        let w = cache.begin(&k_pose)?;
        p.pose.save(&w.path("pose.npz"))?;
        w.commit("pose", json!({"model": m_pose.id(), "ep": ep.as_str()}))?;
        let w = cache.begin(&k_shots)?;
        shots.save(&w.path("shots.npz"))?;
        w.commit(
            "shots",
            json!({"model": m_shot.id(), "cuts": shots.cut.iter().filter(|c| **c).count()}),
        )?;
        let secs = t.elapsed().as_secs_f64();
        let dur = p.frames.index.len() as f64 / p.frames.fps;
        for (s, k) in [
            ("detect", &k_detect),
            ("pose", &k_pose),
            ("shots", &k_shots),
        ] {
            stages.insert(s.into(), json!({"key": k, "cache_hit": false, "seconds": secs, "realtime_factor": secs / dur}));
        }
        (p.frames, p.detect, p.pose, shots)
    };
    // track
    let k_track = stage_key(
        "track",
        CODE_VERSION,
        &json!({"detect": k_detect, "pose": k_pose, "shots": k_shots, "cfg": [&cfg.track, &cfg.pose]}),
    );
    let tr = if cache.has(&k_track) {
        stages.insert("track".into(), json!({"key": k_track, "cache_hit": true}));
        TrackData::load(&cache.dir(&k_track).join("track.npz"))?
    } else {
        let t = Instant::now();
        let tr = stages::track(&frames, &det, &pose, &shots, &cfg);
        let w = cache.begin(&k_track)?;
        tr.save(&w.path("track.npz"))?;
        w.commit("track", json!({}))?;
        stages.insert(
            "track".into(),
            json!({"key": k_track, "cache_hit": false, "seconds": t.elapsed().as_secs_f64()}),
        );
        tr
    };
    // segments
    let segs = stages::segments(&frames, &det, &pose, &tr, &shots, &cfg);
    let live = stages::live_mask(frames.index.len(), &segs);
    stages.insert("segments".into(), json!({"count": segs.len(), "live_ring": segs.iter().filter(|s| s.kind == "live_ring").count(), "source": "rule_v0"}));
    // reid (only once a person-reid version is configured)
    let mut k_reid: Option<String> = None;
    let reid = if let Ok(v) = models_toml.version("person-reid") {
        let m = load(&env.model_dir, "person-reid", v)?;
        let k = stage_key(
            "reid",
            CODE_VERSION,
            &json!({"track": k_track, "model": m.id(), "ep": ep.as_str(), "cfg": &cfg.reid}),
        );
        let data = if cache.has(&k) {
            stages.insert("reid".into(), json!({"key": k, "cache_hit": true}));
            ReidData::load(&cache.dir(&k).join("reid.npz"))?
        } else {
            let t = Instant::now();
            let mut emb = vision::reid::ReidEmbedder::new(&rt, &m, ep)?;
            let data = reid_stage::run(
                video, &info, window, &frames, &det, &pose, &tr, &mut emb, &cfg.reid,
            )?;
            let w = cache.begin(&k)?;
            data.save(&w.path("reid.npz"))?;
            w.commit(
                "reid",
                json!({"model": m.id(), "embeddings": data.det.len()}),
            )?;
            stages.insert(
                "reid".into(),
                json!({"key": k, "cache_hit": false, "seconds": t.elapsed().as_secs_f64(), "embeddings": data.det.len()}),
            );
            data
        };
        k_reid = Some(k);
        Some(data)
    } else {
        None
    };
    // groups
    let k_groups = stage_key(
        "groups",
        CODE_VERSION,
        &json!({"track": k_track, "reid": k_reid, "segments": serde_json::to_value(&segs)?, "cfg": [&cfg.groups, &cfg.corners]}),
    );
    let t = Instant::now();
    let gr = groups_stage::run(&frames, &det, &pose, &tr, &live, reid.as_ref(), &cfg)
        .context("groups")?;
    if !cache.has(&k_groups) {
        let w = cache.begin(&k_groups)?;
        groups_stage::write_fighters(
            &w.path("fighters.npz"),
            &frames,
            &det,
            &pose,
            &tr,
            &gr,
            &live,
        )?;
        std::fs::write(w.path("segments.json"), serde_json::to_vec_pretty(&segs)?)?;
        std::fs::write(
            w.path("groups.json"),
            serde_json::to_vec_pretty(
                &json!({"warnings": gr.warnings, "info": gr.info, "colour": gr.colour}),
            )?,
        )?;
        w.commit("groups", json!({"warnings": gr.warnings}))?;
    }
    stages.insert("groups".into(), json!({"key": k_groups, "seconds": t.elapsed().as_secs_f64(), "warnings": gr.warnings, "info": gr.info}));
    // audio
    let k_audio = stage_key(
        "audio",
        CODE_VERSION,
        &json!({"media_sha256": media_sha, "window": [window.start_s, window.end_s], "cfg": &cfg.audio}),
    );
    let mut audio_warnings = Vec::new();
    if !cache.has(&k_audio) {
        let w = cache.begin(&k_audio)?;
        match media::decode::decode_audio(video, &info, window)? {
            Some(samples) => {
                let (mel, rms) = vision::audio::log_mel(&samples, &cfg.audio);
                let peaks: Vec<f64> = vision::audio::loudness_peaks(&rms, &cfg.audio)
                    .into_iter()
                    .map(|t| t + window.start_s)
                    .collect();
                let mut a = ndarray::Array2::<f32>::zeros((mel.len(), cfg.audio.n_mels));
                for (i, row) in mel.iter().enumerate() {
                    for (j, v) in row.iter().enumerate() {
                        a[[i, j]] = *v;
                    }
                }
                let mut npz = data::npz_create(&w.path("audio.npz"))?;
                npz.add_array("logmel", &a)?;
                npz.add_array("rms_db", &ndarray::Array1::from(rms))?;
                npz.add_array("t0", &ndarray::Array1::from(vec![window.start_s]))?;
                npz.finish()?;
                std::fs::write(w.path("loudness_peaks.json"), serde_json::to_vec(&peaks)?)?;
            }
            None => audio_warnings.push("no_audio"),
        }
        w.commit("audio", json!({"warnings": audio_warnings}))?;
    }
    stages.insert(
        "audio".into(),
        json!({"key": k_audio, "warnings": audio_warnings}),
    );
    // gongs (only once a gong-detector version is configured)
    let gongs: Vec<f64> = if let Ok(v) = models_toml.version("gong-detector") {
        let m = load(&env.model_dir, "gong-detector", v)?;
        let k = stage_key(
            "gongs",
            CODE_VERSION,
            &json!({"audio": k_audio, "model": m.id(), "hop_frames": GONG_HOP_FRAMES}),
        );
        if cache.has(&k) {
            stages.insert("gongs".into(), json!({"key": k, "cache_hit": true}));
            serde_json::from_slice(&std::fs::read(cache.dir(&k).join("gongs.json"))?)?
        } else {
            let t = Instant::now();
            let found = match media::decode::decode_audio(video, &info, window)? {
                Some(samples) => {
                    let mel = vision::gong::log_mel(&samples);
                    let mut det =
                        vision::gong::GongDetector::new(&rt, &m, vision::models::Ep::Cpu)?;
                    det.gongs(&mel, GONG_HOP_FRAMES)?
                        .into_iter()
                        .map(|g| g + window.start_s)
                        .collect()
                }
                None => Vec::new(),
            };
            let w = cache.begin(&k)?;
            std::fs::write(w.path("gongs.json"), serde_json::to_vec(&found)?)?;
            w.commit("gongs", json!({"model": m.id(), "count": found.len()}))?;
            stages.insert(
                "gongs".into(),
                json!({"key": k, "cache_hit": false, "count": found.len(), "seconds": t.elapsed().as_secs_f64()}),
            );
            found
        }
    } else {
        Vec::new()
    };
    let rounds = rounds_stage::run(
        &frames,
        &det,
        &pose,
        &tr,
        &gr,
        &live,
        &cfg,
        &gongs,
        round_length_s,
    );
    let mut round_warnings = Vec::new();
    if rounds.rounds.is_empty() {
        round_warnings.push("no_rounds");
    }
    stages.insert(
        "rounds".into(),
        json!({"count": rounds.rounds.len(), "warnings": round_warnings}),
    );
    // strikes (only once a strike-spotter version is configured)
    let mut model_strikes: Vec<domain::events::Strike> = Vec::new();
    if let Ok(v) = models_toml.version("strike-spotter") {
        let m = load(&env.model_dir, "strike-spotter", v)?;
        let mut spotter = vision::strikes::StrikeSpotter::new(&rt, &m, Ep::Cpu)?;
        let t = Instant::now();
        let r = strikes_stage::run(
            &frames,
            &det,
            &tr,
            &gr,
            &live,
            &rounds.rounds,
            &mut spotter,
            0.6,
        )?;
        let mut w = Vec::new();
        if r.dropped_in_break > 0 {
            w.push("dropped_in_break");
        }
        if r.dropped_unusable_pose > 0 {
            w.push("dropped_unusable_pose");
        }
        stages.insert("strikes".into(), json!({
            "model": m.id(), "count": r.strikes.len(), "dropped_in_break": r.dropped_in_break,
            "dropped_unusable_pose": r.dropped_unusable_pose, "warnings": w, "seconds": t.elapsed().as_secs_f64(),
        }));
        model_strikes = r.strikes;
    }
    // corners
    let override_a = std::fs::read(video.with_file_name("corners.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .and_then(|v| v["a_corner"].as_str().map(str::to_string));
    let corners = rounds_stage::corners(&gr, override_a);
    stages.insert("corners".into(), serde_json::to_value(&corners)?);
    // write (eval mode: files instead of the database)
    let states: Vec<Value> = rounds
        .states
        .iter()
        .map(|s| serde_json::to_value(s).unwrap_or(Value::Null))
        .collect();
    std::fs::write(
        out.join("rounds.json"),
        serde_json::to_vec_pretty(
            &json!({"t0": rounds.t0, "rounds": rounds.rounds, "seconds": states}),
        )?,
    )?;
    let corner_of = |g: Group| match (&corners.a_corner, g) {
        (Some(a), Group::A) => Value::String(a.clone()),
        (Some(a), Group::B) => Value::String(if a == "red" {
            "blue".into()
        } else {
            "red".into()
        }),
        (None, _) => Value::Null,
    };
    let mut events = Vec::new();
    for r in &rounds.rounds {
        events.push(json!({"kind": "round_start", "t_video_s": r.start_s, "round": r.round}));
        events.push(json!({"kind": "round_end", "t_video_s": r.end_s, "round": r.round}));
    }
    for s in &model_strikes {
        let round = rounds
            .rounds
            .iter()
            .find(|r| s.t_video_s >= r.start_s && s.t_video_s < r.end_s);
        events.push(json!({
            "kind": "strike", "t_video_s": s.t_video_s, "round": round.map(|r| r.round),
            "t_round_s": round.map(|r| s.t_video_s - r.start_s), "group": s.group, "actor_corner": corner_of(s.group),
            "hand": s.hand, "limb": s.limb, "confidence": s.confidence, "evidence": s.evidence,
            "technique": null, "target": null, "outcome_probs": null,
        }));
    }
    events.sort_by(|a, b| {
        a["t_video_s"]
            .as_f64()
            .unwrap_or(0.0)
            .total_cmp(&b["t_video_s"].as_f64().unwrap_or(0.0))
    });
    std::fs::write(
        out.join("events.json"),
        serde_json::to_vec_pretty(&json!({
            "bout_video_id": bout_video_id, "media_sha256": media_sha, "corner_map": {"A": corner_of(Group::A), "B": corner_of(Group::B)},
            "needs_corner_confirmation": corners.needs_corner_confirmation, "events": events, "segments": segs,
        }))?,
    )?;
    // control video
    if overlay {
        let marks = match &labels {
            Some(dir) => read_labels(dir)?,
            None => model_strikes
                .iter()
                .map(|s| StrikeMark {
                    t: s.t_video_s,
                    group: s.group,
                    hand: s.hand,
                    text: match s.limb {
                        domain::events::Limb::LeadHand => "Führhand".to_string(),
                        domain::events::Limb::RearHand => "Schlaghand".to_string(),
                    },
                })
                .collect(),
        };
        let painter = Painter::load(&env.overlay_font, cfg.pose.min_keypoint_score)?;
        let pose_of = pose.of_det(det.bbox.len());
        let inp = OverlayInput {
            frames: &frames,
            det: &det,
            tr: &tr,
            gr: &gr,
            segs: &segs,
            rounds: &rounds,
            corners: &corners,
            strikes: &marks,
            cuts: &shots.cut,
            round_length_s: round_length_s.unwrap_or(cfg.rounds.default_round_length_s),
            pose_of: &pose_of,
        };
        overlay_stage::run(
            video,
            &info,
            window,
            size,
            step,
            &inp,
            &painter,
            &out.join("overlay.mp4"),
            &cfg,
        )?;
    }
    let run = json!({
        "video": video, "bout_video_id": bout_video_id, "media_sha256": media_sha,
        "info": {"width": info.width, "height": info.height, "fps": info.fps(), "duration_s": info.duration_s, "has_audio": info.has_audio},
        "analysis": {"fps": frames.fps, "step": step, "size": [size.0, size.1], "frames": frames.index.len(), "ep": ep.as_str()},
        "stages": stages, "seconds": started.elapsed().as_secs_f64(),
        "files": {"fighters": cache.dir(&k_groups).join("fighters.npz"), "audio": cache.dir(&k_audio)},
    });
    std::fs::write(out.join("run.json"), serde_json::to_vec_pretty(&run)?)?;
    tracing::info!(
        "run written to {} in {:.1} s",
        out.display(),
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

fn check_models(env: &Env) -> Result<()> {
    let models_toml = ModelsToml::read(&env.config_dir.join("models.toml"))?;
    let rt = Runtime::new(&env.ort_dylib, false, env.coreml_cache_dir.clone())?;
    let mut failed = false;
    for (name, version) in &models_toml.models {
        let m = load(&env.model_dir, name, *version)?;
        for ep in [Ep::Cpu, Ep::CoreMl] {
            if ep == Ep::CoreMl
                && (rt.ep != Ep::CoreMl || vision::models::CPU_ONLY.contains(&name.as_str()))
            {
                continue;
            }
            let tol = if ep == Ep::Cpu {
                m.manifest.tolerance
            } else {
                m.manifest.tolerance_coreml
            };
            let worst = vision::models::check_golden(&rt, &m, ep)?;
            let ok = worst <= tol;
            failed |= !ok;
            println!(
                "{name}@{version} {:6} max abs diff {worst:.2e} (tolerance {tol:.0e}) {}",
                ep.as_str(),
                if ok { "ok" } else { "FAILED" }
            );
        }
    }
    if failed {
        bail!("golden check failed");
    }
    Ok(())
}
