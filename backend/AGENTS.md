# BoxingGPT backend

Rust workspace (Edition 2024). Phase 1 runs the analysis chain locally; server crates come later.

## Crates
- `domain`: pure rules (keypoints, pose, appearance, groups, stance, rounds, events); no I/O.
- `contracts`: shared contracts (`ModelManifest`); schemas in `contracts/schemas/` are generated (`UPDATE_SCHEMAS=1 cargo test -p contracts`).
- `media`: ffmpeg pipes (probe, decode, audio, encode) and the control video overlay.
- `vision`: model loading (checksum, `models.toml`), ONNX Runtime sessions, detection, pose, tracking, camera motion, shots, audio features.
- `worker`: the only binary in phase 1: `analyze`, `check-models`.

## Commands
```bash
cargo build --release -p worker
cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
./target/release/worker check-models
./target/release/worker analyze <video> [--start-s S --end-s E --round-length-s 120 --labels <dir> --no-overlay]
```

## Environment
`MODEL_DIR`, `MEDIA_ROOT` (stage cache in `MEDIA_ROOT/analysis`, runs in `MEDIA_ROOT/runs`), `ORT_DYLIB_PATH`
(official ONNX Runtime 1.31 library), optional `ANALYSIS_DECODE_HEIGHT`, `COREML_CACHE_DIR`, `OVERLAY_FONT`, `BACKEND_CONFIG_DIR`.
All thresholds live in `config/analysis.toml`, model versions in `config/models.toml`.

## Rules
Root `AGENTS.md` applies. ONNX Runtime sessions always set `AutoDevicePolicy::Default`, otherwise ort registers its own CoreML setup on macOS.
