//! `round-events`: clinch, referee break and referee pause as spans from the learned model
//! (replaces the clinch, break and pause rules when the model is configured).

use domain::bout_events::Span;
use domain::round_events::{N_THIRD, WIDTH, spans, third_person};
use domain::rounds::RoundSeg;
use domain::strike_features::{N_FEAT, Seq30};
use vision::round_events::RoundEvents;

use crate::data::{DetectData, FramesData};
use crate::groups_stage::GroupsResult;

/// Spans per event in the order of `domain::round_events::EVENTS`; confidence is the mean
/// probability inside the span.
pub type EventSpans = [Vec<Span>; 3];

/// Third person values of analysis frame `f` from every detection that is not a fighter.
fn third(det: &DetectData, gr: &GroupsResult, f: usize) -> [f32; N_THIRD] {
    let fighter = |g: usize| {
        let d = gr.fighter_det[f][g];
        (gr.fighter_pose[f][g] >= 0 && d >= 0).then_some(d as usize)
    };
    let ids = [fighter(0), fighter(1)];
    let others: Vec<[f32; 4]> = det
        .frame(f)
        .filter(|d| !ids.contains(&Some(*d)))
        .map(|d| det.bbox[d])
        .collect();
    third_person(ids.map(|d| d.map(|d| det.bbox[d])), &others)
}

/// Run the model over the whole video (every `stride`th 30 Hz step); probabilities outside the
/// rounds count as 0.
#[allow(clippy::too_many_arguments)]
pub fn run(
    frames: &FramesData,
    det: &DetectData,
    gr: &GroupsResult,
    seq: &Seq30,
    feat: &[[[f32; N_FEAT]; 2]],
    live: &[bool],
    rounds: &[RoundSeg],
    model: &mut RoundEvents,
) -> anyhow::Result<EventSpans> {
    let n = frames.t.len();
    let steps: Vec<usize> = (0..seq.t.len()).step_by(model.stride.max(1)).collect();
    if steps.is_empty() || n == 0 {
        return Ok(Default::default());
    }
    let mut x = Vec::with_capacity(steps.len() * WIDTH);
    for &i in &steps {
        let t = seq.t[i];
        let f = frames
            .t
            .partition_point(|&v| v <= t)
            .saturating_sub(1)
            .min(n - 1);
        x.extend_from_slice(&feat[i][0]);
        x.extend_from_slice(&feat[i][1]);
        x.push(if live[f] { 1.0 } else { 0.0 });
        x.extend_from_slice(&third(det, gr, f));
    }
    let probs = model.probs(x, steps.len())?;
    let t: Vec<f64> = steps.iter().map(|&i| seq.t[i]).collect();
    let in_round: Vec<bool> = t
        .iter()
        .map(|&v| rounds.iter().any(|r| v >= r.start_s && v < r.end_s))
        .collect();
    let mut out: EventSpans = Default::default();
    for (k, o) in out.iter_mut().enumerate() {
        let p: Vec<f32> = probs
            .iter()
            .zip(&in_round)
            .map(|(p, r)| if *r { p[k] } else { 0.0 })
            .collect();
        *o = spans(&p, &t, &model.post[k])
            .into_iter()
            .map(|(a, b)| {
                let inside: Vec<f32> = t
                    .iter()
                    .zip(&p)
                    .filter(|(v, _)| **v >= a && **v <= b)
                    .map(|(_, x)| *x)
                    .collect();
                Span {
                    start_s: a,
                    end_s: b,
                    confidence: inside.iter().sum::<f32>() / inside.len().max(1) as f32,
                }
            })
            .collect();
    }
    Ok(out)
}
