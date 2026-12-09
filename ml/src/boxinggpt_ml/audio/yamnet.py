"""YAMNet front end (log mel patches, as in tensorflow/models research/audioset/yamnet)
and bell scores per patch, for gong candidates (Spec 0004a `gong-detector`)."""

from __future__ import annotations

import subprocess
from pathlib import Path

import numpy as np

SR = 16000
WIN = 400  # 25 ms
HOP = 160  # 10 ms
NFFT = 512
N_MELS = 64
PATCH = 96  # 0.96 s
# YAMNet class indices of bell like sounds (yamnet_class_map.csv).
BELL_CLASSES = {
    172: "Gong",
    173: "Tubular bells",
    195: "Bell",
    196: "Church bell",
    200: "Chime",
    350: "Ding-dong",
    477: "Ding",
}


def load_audio(video: Path) -> np.ndarray:
    """Mono 16 kHz float samples of a video's sound track."""
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(video), "-vn", "-ac", "1", "-ar", str(SR), "-f", "s16le", "-"],
        check=True,
        capture_output=True,
    ).stdout
    return np.frombuffer(raw, np.int16).astype(np.float32) / 32768.0


def _hz_to_mel(f: np.ndarray) -> np.ndarray:
    return 1127.0 * np.log1p(f / 700.0)


def mel_matrix() -> np.ndarray:
    """[257, 64] like tf.signal.linear_to_mel_weight_matrix (125 to 7500 Hz, no DC)."""
    bins = NFFT // 2 + 1
    freqs = np.linspace(0.0, SR / 2, bins)
    mel = _hz_to_mel(freqs)
    edges = np.linspace(_hz_to_mel(np.array(125.0)), _hz_to_mel(np.array(7500.0)), N_MELS + 2)
    lo, ce, hi = edges[:-2], edges[1:-1], edges[2:]
    up = (mel[:, None] - lo[None]) / (ce - lo)[None]
    down = (hi[None] - mel[:, None]) / (hi - ce)[None]
    w = np.maximum(0.0, np.minimum(up, down))
    w[0] = 0.0
    return w.astype(np.float32)


def log_mel(samples: np.ndarray) -> np.ndarray:
    """Log mel frames [N, 64] with 10 ms hop; frame k starts at sample k * 160."""
    window = (0.5 - 0.5 * np.cos(2 * np.pi * np.arange(WIN) / WIN)).astype(np.float32)  # periodic Hann
    n = 1 + max(0, (len(samples) - WIN) // HOP)
    idx = np.arange(WIN)[None, :] + HOP * np.arange(n)[:, None]
    frames = samples[idx] * window
    mag = np.abs(np.fft.rfft(frames, NFFT, axis=1)).astype(np.float32)
    return np.log(mag @ mel_matrix() + 0.001)


def bell_scores(mel: np.ndarray, onnx: Path, hop_frames: int = 10) -> tuple[np.ndarray, np.ndarray]:
    """Per patch (0.96 s, every `hop_frames` times 10 ms): centre time [P] and class scores [P, 521]."""
    import onnxruntime as ort

    sess = ort.InferenceSession(str(onnx))
    name = sess.get_inputs()[0].name
    starts = np.arange(0, max(1, len(mel) - PATCH + 1), hop_frames)
    out = np.zeros((len(starts), 521), np.float32)
    for k, s in enumerate(starts):
        out[k] = np.asarray(sess.run(None, {name: mel[None, None, s : s + PATCH]})[0])[0]
    centre = (starts * HOP + (PATCH * HOP) / 2) / SR
    return centre, out
