# Videokorpus-Werkzeuge: yt-dlp und Label Studio (Stand 2026-10-30)

Legend: **[opened]** = page fetched and read. **[search hit only]** = only a search snippet, not verified against the page. **[unverified]** = could not be confirmed from sources.
Year for dates without a year is inferred from the page context (current releases), not printed on the page.

## 1. yt-dlp

### Release
- Latest release: **2026.10.26** (page says "26 Oct 22:25"). [opened] https://github.com/yt-dlp/yt-dlp/releases/latest
- Breaking: minimum Python raised to **3.11** (3.10 dropped). Windows binaries need Windows 10+. [opened] same URL

### YouTube JavaScript runtime (EJS) - relevant for 2026 setup
- YouTube needs an external JS runtime to solve challenges. Order/defaults per EJS wiki: **Deno >= 2.3.0 (recommended, enabled by default)**, **Node >= 22.0.0 (opt-in)**, Bun (deprecated, >1.3.14 unsupported), QuickJS-NG (binary must be named `qjs`). [opened] https://github.com/yt-dlp/yt-dlp/wiki/EJS
- EJS replaces the old JSInterp/PhantomJS approach. [opened] same URL
- Install: `pip install -U "yt-dlp[default]"` (pulls `yt-dlp-ejs`). Standalone PyInstaller binaries bundle it. Distro packages vary. [opened] same URL
- Flags: `--js-runtimes node` or `--js-runtimes "deno:/path"`; `--remote-components ejs:npm` (deno/bun only) or `ejs:github`. [opened] same URL
- Without a JS runtime, only image/storyboard formats may be available. [search hit only] https://dev.to/nareshipme/fixing-yt-dlp-in-docker-n-challenge-ejs-scripts-deno-2x-and-the-playerclientios-cookie-trap-54d6

### Bot-check / 429 error
- Error text "Sign in to confirm you're not a bot": community reports say the fix is fresh cookies via `--cookies` or `--cookies-from-browser`; server/datacenter IPs often hit it. [search hit only] https://dev.to/osovsky/6-ways-to-get-youtube-cookies-for-yt-dlp-in-2026-only-1-works-2cnb , https://forum.videohelp.com/showthread.php?p=2790768
- **[unverified]** exact error strings and whether yt-dlp itself surfaces HTTP 429 vs. the bot-check message. Not confirmed in the README or wiki I read.
- **[unverified]** a 2026 claim that yt-dlp wiki now says "Use --cookies instead" for one export method.

### Options (ytsearch, flat-playlist, -J, --skip-download, sleep/retries, --limit-rate, --download-archive, -S, -f)
- **[unverified]** The README fetch failed: the first 40k chars ended in General Options, and the offset-based retry hit a redirect and was not completed. I could not open the option lines.
- Search hit only (Mintlify guide, not opened): `--flat-playlist` with `--print id` / `--print url` lists URLs without download; `--flat-playlist --dump-json` gives metadata per entry; `-J` / `--dump-single-json` dumps the whole playlist as one JSON object and simulates unless `--no-simulate`. https://www.mintlify.com/yt-dlp/yt-dlp/guides/playlists
- Search hit only: channel URL `https://www.youtube.com/@Name` is treated as the uploads playlist; `/videos` tab URL is the explicit form. Mintlify guide above.
- **[unverified]** `ytsearchN:query` prefix (general knowledge says it returns N YouTube results; not confirmed in any source here). `--download-archive`, `--sleep-requests`, `--sleep-interval`, `--limit-rate`, `--retries`, `-S res:1080,fps` and `-f "bv*[height<=1080]+ba/b"` also **unverified** in this run. Verify against `yt-dlp --help` on the pinned version before relying on them.

## 2. Label Studio

### Release
- Open source Label Studio latest: **1.23.2**, released 29 Sep. [opened] https://github.com/HumanSignal/label-studio/releases/latest
- Upgrade notes: if pip installs are used, rotate `SECRET_KEY` (older versions stored it in `<data_dir>/.env` with loose permissions). SSRF protection is on by default; image exports skip media from private/local addresses. Uploaded HTML/SVG/XML is now sandboxed when served from `/storage-data/uploaded/`. A custom reverse proxy must add the same header. [opened] same URL
- Surprise for image exports: with the default install, non-local storage (S3/GCS/Azure) files are left out of exports unless `LABEL_STUDIO_HOST` / `ALLOWED_HOSTS` are set. [opened] same URL

### Video tag
- `<Video name value frameRate sync muted height timelineHeight defaultPlaybackSpeed minPlaybackSpeed>`. Defaults: `frameRate` 24, `height` 600, `timelineHeight` 64, speed 1. `frameRate` may come from task data (e.g. `$fps`). [opened] https://labelstud.io/tags/video
- Playback speed: controlled by `defaultPlaybackSpeed` and `minPlaybackSpeed`. There is no `controls` or `playbackSpeed` attribute on that page. [opened] same URL
- Video classification: `<Video>` + `<Choices toName="video">` is a documented example. [opened] same URL
- Transcription: `<Video>` + `<TextArea toName="video">` is documented. [opened] same URL
- Frame stepping: **not documented on the Video tag page** [opened]. Search hit: a plugin example (`frame_offset`) shows one frame back / current / one frame forward in synced players, with TimelineLabels on the current view. https://docs.humansignal.com/plugins/frame_offset (search hit only). Built-in keyboard frame-step shortcuts: **[unverified]**.
- Video format advice: MP4/H.264, AAC, constant frame rate (~30 fps); VFR causes label misalignment; transcode first. [opened] https://labelstud.io/tags/video
- Timeline segmentation: `<TimelineLabels>` used with `<Video>` to label frame ranges. Output: `{"value": {"ranges": [{"start": 3, "end": 5}], "timelinelabels": ["Moving"]}}`. Click = single frame, drag = range. [search hit only] https://labelstud.io/tags/timelinelabels , https://labelstud.io/tutorials/yolo_timeline_labels (not opened). Matches `frameRate` to the source FPS. Not opened on the page itself.

### Pre-annotations / predictions via SDK
- Current SDK major is **2** (latest `label-studio-sdk` release: **2.1.3**, 29 Oct). Requires Python **3.11+**. Breaking: `client.interfaces.duplicate` no longer accepts `code` or required `compiled`/`title`; `created_by` / `organization` removed from project-template and prompt-version request fields. [opened] https://github.com/HumanSignal/label-studio-sdk/releases/latest
- Note: the PyPI page for label-studio-sdk failed to load (not verified there).
- Predictions (current pattern): `client.predictions.create(task=task.id, **PredictionValue(...).model_dump())` with `model_version`, `score`, `result`. [search hit only] https://api.labelstud.io/tutorials/tutorials/add-model-predictions , https://api.labelstud.io/api-reference/api-reference/predictions/create
- Legacy pattern: `project.create_prediction(task_id, result=..., score=...)` (from older SDK guide). [search hit only] https://labelstud.io/guide/sdk
- Import with tasks: the JSON task format accepts a `predictions` key. [search hit only] same tutorial URL.
- Community warning: confusion between `projects.import_tasks` and `predictions.create`; some users report pre-annotations not showing in UI. [search hit only] https://community.labelstud.io/t/example-for-sdk-pre-annotation-of-an-ocr-task/471
- **[unverified]** exact v2 method names for prediction creation. Check the v2 SDK docs before writing code.

### Local file serving
- Enable: `LABEL_STUDIO_LOCAL_FILES_SERVING_ENABLED` (default False). Root: `LABEL_STUDIO_LOCAL_FILES_DOCUMENT_ROOT` (default `/`). Every local storage path must sit under the document root. Windows paths need doubled backslashes. Serving local files is a security risk; leave it off unless needed. [search hit only] https://labelstud.io/guide/start , https://docs.humansignal.com/guide/storage_local , https://tts-labelstudio-audios.ai4bharat.org/env/lib/python3.12/site-packages/label_studio/io_storages/localfiles/README.md (third-party copy, not official)
- Docker: mounting a host folder at `/label-studio/mydata` works without env vars. [search hit only] same start guide
- Local storage UI: Settings > Cloud Storage > Local Files; absolute path pre-filled from the root. [search hit only]
- **Note:** the 403 on `/data/local-files/` is covered only in the third-party README; not verified against the official docs.

### Install options
- **[unverified]** pip / Docker commands. Not fetched in this run. Start guide at https://labelstud.io/guide/start (search hit only, not opened).

## Pages opened (citable)
1. https://github.com/yt-dlp/yt-dlp/releases/latest
2. https://github.com/yt-dlp/yt-dlp/wiki/EJS
3. https://github.com/HumanSignal/label-studio/releases/latest
4. https://labelstud.io/tags/video
5. https://github.com/HumanSignal/label-studio-sdk/releases/latest
6. (Not opened, search hit: https://labelstud.io/guide/start; https://docs.humansignal.com/guide/storage_local)

Fetch budget used: 8 (one of them, the raw README, was a redirect not followed). Search budget used: 5 (of 5).
