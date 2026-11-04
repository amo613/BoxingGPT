# Tool discovery: videokorpus (yt-dlp, Label Studio, IAA, DVC)
Date: 2026-10-30
Method: `npx skills find` per term; `npx skills add <repo> --list` for existence. Installed skills checked first (none of these tools present). Web searches: 4.
Legend: VERIFIED = present in --list output. FIND ONLY = appeared in find results, not confirmed. Installs = count shown by find.

## yt-dlp
Skills:
- lwmxiaobei/yt-dlp-skill@yt-dlp — VERIFIED, 1.7K installs. Download video/audio from many sites via yt-dlp. Best direct fit.
- mapleshaw/yt-dlp-downloader-skill@yt-dlp-downloader — VERIFIED, 817 installs. Video/audio/subtitle download, quality select. Alternative.
- joeseesun/yt-search-download@yt-search-download — VERIFIED, 741 installs. YouTube search (needs YouTube Data API v3) plus yt-dlp download and subtitles. Fits "search" part.
- composiohq/awesome-claude-skills@youtube-downloader — FIND ONLY, 6.1K installs. Not checked for yt-dlp use.
MCP servers (web):
- yt-dlp-mcp (PyPI, v0.2.0) — transcripts, YouTube search, channel listing. Needs yt-dlp, fastmcp. Not verified as maintained.
- @mseep/yt-dlp-mcp (npm, v0.6.26) — multi-site download (subs, video, audio). Needs Node 20+, yt-dlp on PATH. Most general.
- youtube-search-mcp (easyhak) — YouTube search and download via yt-dlp + FastMCP 2.0. Needs FFmpeg.

## Label Studio
Skills:
- seb1n/awesome-ai-agent-skills@data-labeling — VERIFIED, 144 installs. Generic labeling workflow (manual tools, active learning, weak supervision). Not Label Studio specific.
- amnadtaowsoam/cerebraskills@label-studio-setup — FIND ONLY, 4 installs. Clone failed (auth), could not verify.
- davidjurgens/potato-skill@potato-skill — FIND ONLY, 11 installs. Potato annotation tool, not Label Studio.
- ormus-solutions/libremlops-claude-code@labeling-patterns — FIND ONLY, 1 install. Repo verified, skill not listed in first results.
MCP servers (web):
- HumanSignal/label-studio-mcp-server (official, GitHub) — manages projects, tasks, predictions. Uses label-studio-sdk; needs LABEL_STUDIO_URL and LABEL_STUDIO_API_KEY. Best fit for label-studio-sdk work.

## Video annotation / inter-annotator agreement (Cohen kappa, Krippendorff alpha)
Skills:
- smirik/psy-qm-skills@irr-report — VERIFIED (repo lists skill), 5 installs. Inter-rater reliability report. Best fit for IAA reporting.
- 2ngnhan/dsr-evaluator-pilot@cohens-kappa — VERIFIED (repo lists skill), 1 install. Cohen's kappa only.
- alterlab-ieu/alterlab-academic-skills@alterlab-qualitative-analysis — FIND ONLY, 33 installs. Qualitative coding, not IAA-specific.
- votee-ai/magic-agent-skills@magic-linguistic-annotate — FIND ONLY, 4 installs. Linguistic annotation, weak fit.
MCP servers: none found. Search returned only method articles (Cohen vs Krippendorff). Compute IAA with a Python lib (e.g. krippendorff, sklearn cohen_kappa_score) instead.

## DVC
Skills:
- terminalskills/skills@dvc — VERIFIED (listed in 1109-skill repo), 3 installs. DVC skill, content not reviewed.
- daviddwlee84/agent-skills@dvc-ml-workflow — VERIFIED, 3 installs. dvc init, dvc.yaml pipelines, params, dvc exp run, remotes. Best fit.
MCP servers:
- None official. Vinkius hosted "DVC MCP" targets DVC Studio (commercial, not the CLI). Generic mlops-mcp-server (PyPI) does not confirm DVC support. A thin DIY wrapper over the dvc CLI is the realistic option.

## Notes
- Install counts are low for the niche tools (IAA, Label Studio); treat as unproven.
- Nothing installed. No project files edited (only this cache file).
