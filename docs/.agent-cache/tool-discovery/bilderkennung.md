2026-10-30

# Tool discovery: video analysis pipeline (bilderkennung)

Read-only discovery. Nothing installed. "Verified" = the repo's skill list was fetched with `npx -y skills add <owner/repo> --list` and the skill name exists. Verification confirms existence only, not quality.

Already installed (skipped): computer-vision-opencv, pytorch-patterns, ffmpeg, mlflow-docs.

## Skills by technology

### Pose estimation
- aeren23/image-processing-skills@mediapipe-tracking (verified, 4 installs): MediaPipe tracking. Repo also has yolo-pipeline (verified, 7 installs).
- derushio/wasm-skills@mediapipe-pose-estimation (not verified, 4 installs): browser/WASM, low fit for a Python pipeline.
- nvidia/skills@tao-train-centerpose (verified, 1.6K installs): CenterPose is object 6-DoF pose, not human keypoints. CUDA/TAO training, so no MPS path.
- nvidia/skills@tao-train-pose-classification (verified, same repo): pose-sequence classification. NVIDIA/CUDA oriented; use as a reference for the action-recognition-on-pose-sequences step.
- No verified skill for human keypoint pose on MPS.

### Object detection and tracking
- nvidia/skills@deepstream-dev (verified, 2.4K installs): GPU tracking pipelines. NVIDIA-only, reference value only on this Mac.
- aeren23/image-processing-skills@yolo-pipeline (verified, 7 installs): YOLO pipeline. Small install base, check before relying on it.
- nvidia/skills@deepstream-import-vision-model (verified): model import for DeepStream. Low fit.

### ONNX and ONNX Runtime
- microsoft/onnxruntime@ort-build and @ort-test (verified, 15 installs each): these are for building and testing ORT itself, not for app-side export or inference. Low fit.
- microsoft/onnxruntime@onnx-opset-bump-checklist (verified): ORT maintainer checklist. Low fit.
- bobmatnyc/claude-mpm-skills@ort (not verified, 149 installs): unknown content, check before use.
- huggingface/skills@transformers-js (verified, 2.1K installs): ONNX models in JS/browser. Relevant to audio classification as well.
- Model export: no verified app-side PyTorch-to-ONNX export skill.

### Action recognition
- nvidia/skills@tao-train-action-recognition (verified, 1.6K installs): CUDA/TAO training. Reference only on MPS.
- bytedance/agentkit-samples@byted-las-long-video-understand (not verified, 37 installs): cloud video understanding. Likely out of scope for local analysis.

### Video analysis and ffmpeg
- fabriqaai/ffmpeg-analyse-video-skill@ffmpeg-analyse-video (verified, 1.6K installs): frame extraction plus vision summaries. Overlaps the installed ffmpeg skill.
- postplusai/postplus-skills@frame-extraction (not verified, 968 installs).
- starchild-ai-agent/official-skills@video-analysis (not verified, 1.8K installs).

### Audio event and classification
- huggingface/skills@transformers-js (verified, 2.1K installs): audio classification in JS. Best verified candidate.
- crazymsn/academic-skills@transformers (not verified, 37 installs).
- No verified Python audio-event detection skill (e.g. PANNs or YAMNet).

### Computer vision (general)
- mindrally/skills@computer-vision-opencv (verified, 3.9K installs): same name as the installed skill, so likely a duplicate. Skipped.
- roboflow/computer-vision-skills@roboflow-inference (verified, 328 installs) and @roboflow-training-and-evaluation (verified, 321 installs): hosted Roboflow API and training. Cloud dependency.
- sickn33/agentic-awesome-skills@computer-vision-expert (not verified, 383 installs).

### Model export and quantization
- wshobson/agents@quantized-export (verified, 2.7K installs): quantized model export. Credible source. Check the ONNX target specifically.

### Apple Silicon and MPS
- pytorch/pytorch@metal-kernel (verified, 3.2K installs): official PyTorch repo, Metal/MPS custom kernels. Best candidate for the MPS requirement.
- mohitmishra786/low-level-dev-skills@apple-silicon (verified, 314 installs): general Apple Silicon notes. Moderate credibility.
- pytorch/pytorch also has cuda-streams and cuda-index-width (verified): CUDA only, skip.

## MCP servers (web search, 3 queries)
- OpenCV MCP Server, PyPI opencv-mcp-server (https://pypi.org/project/opencv-mcp-server/0.1.0/): image and video tools over OpenCV. Community project, not verified.
- mcp-vision, groundlight (https://www.flowhunt.io/mcp-servers/mcp-vision): Hugging Face zero-shot detection (locate_objects, zoom_to_object). Docker setup, still in development.
- Reka Vision MCP, reka-ai/reka-mcp (https://docs.reka.ai/vision/mcp-server): video library, indexing, timestamped moment search. Needs a Reka API key and sends video to a cloud service.
- Gemini video MCP, moe5445 (https://lobehub.com/nl/mcp/moe5445-gemini-video-mcp-server): Gemini 2.5 Pro video analysis. Needs a Google AI key and a cloud upload.
- MCP Video Reader, gleidsonfersanp (https://lobehub.com/ko/mcp/gleidsonfersanp-video-reader-mcp): frames fetched on demand to save tokens.
- mcp-video, vmram95 (https://lobehub.com/zh-TW/mcp/vmram95-mcp-video): frame extraction, needs ffmpeg. Transcription was still planned.
- ONNX: no dedicated ONNX MCP server found. Glama list (https://glama.ai/mcp/servers/integrations/onnx) has only tangential servers (Kokoro TTS via ONNX Runtime, FastEmbed). Results for "onx"/"onyx" were unrelated.
- All MCP results are from directory pages and small projects. None verified beyond the search snippets.

## Found nothing
- Verified human pose-estimation skill (keypoints, MPS).
- Verified app-side PyTorch to ONNX export skill.
- Verified action recognition on pose sequences that runs on MPS.
- Verified Python audio-event detection skill.
- Dedicated ONNX MCP server.
