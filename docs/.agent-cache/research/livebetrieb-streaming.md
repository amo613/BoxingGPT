# Live streaming research: phone/venue ingest, delivery, recording, analysis feed

Date: 2026-11-04
Method: 11 page fetches and 5 web searches. Marks: [opened] = fetched page text; [search hit] = only the search snippet, not read in full; [unverified] = no source found or inference.
Prices are USD list prices as shown on the pages, and the pages say they can change.

## 1. Cloudflare Stream Live

- Ingest on the Stream Live page: RTMPS and SRT. WebRTC WHIP is NOT listed on that page; it is covered on the WebRTC page. [opened: https://developers.cloudflare.com/stream/stream-live/]
- Automatic recording: "All Stream Live videos are automatically recorded." Recordings are available "within 60 seconds after a live stream ends." [opened: same URL]
- WebRTC page: WHIP ingest plus WHEP playback, "sub-second"; claimed "less than 500 milliseconds of latency" for viewers. [opened: https://developers.cloudflare.com/stream/webrtc-beta/]
- WHEP limit: "WHIP and WHEP must be used together: we do not yet support inputs using RTMP/SRT to be played using WHEP." So WHEP works only for WHIP-ingested streams. [opened: webrtc-beta]
- WebRTC inputs cannot be recorded ("not currently eligible for recording, thus no storage is consumed"). Live HLS playback of WebRTC inputs and recording are "not yet supported." [opened: webrtc-beta]
- Simulcast/live outputs: the WebRTC page says "Simulcasting (restreaming via RTMP/SRT) is not supported." So WHIP inputs have no restream. For RTMP/SRT inputs: up to 50 concurrent destinations per live input; destinations use RTMP URLs in the examples (no SRT destination shown); outputs can be toggled during a broadcast. [opened: https://developers.cloudflare.com/stream/stream-live/simulcasting/]
- HLS latency: no figure stated anywhere on the Stream Live page. [opened] Treat as unverified.
- Limits on WebRTC: no fixed viewer cap stated, but "Live viewer counts are not supported." Codecs: VP8, VP9, H.264 (Constrained Baseline 3.1). Recommended OBS framerate 30, bitrate 3000-7000 kbps (recommendations, not caps). [opened: webrtc-beta]
- Pricing [opened: https://developers.cloudflare.com/stream/pricing/]:
  - Storage: $5 per 1,000 minutes stored per month (about $0.005 per stored minute per month).
  - Delivery: $1 per 1,000 minutes delivered (about $0.001 per minute). Ingest and encoding: free. No egress fee.
  - Live recordings (RTMP/SRT) count as stored minutes. A live stream with no viewers has no delivery charge.
  - WebRTC (WHEP) playback counts as delivered minutes. Page says WebRTC billing "began October 15th, 2026," i.e. it is already in effect on 2026-11-04.
  - SRT/RTMP simulcast outputs count as delivery.
  - No free Stream minutes tier shown. If storage quota is full you cannot start new live streams.

## 2. Mux Live

- Ingest [opened: https://www.mux.com/docs/guides/start-live-streaming]: RTMP at rtmp://global-live.mux.com:5222/app (port 5222, not 1935); RTMPS at rtmps://global-live.mux.com:443/app; SRT for receiving. WebRTC/WHIP: not mentioned, so treat as NOT supported [unverified beyond "not mentioned"].
- Latency modes (one per stream) [opened, same page]: standard about 30 s (default); reduced about 10-15 s; low about 5 s ("varies with viewer location and connectivity"). Playback is HLS (stream.mux.com/{PLAYBACK_ID}.m3u8). No WebRTC playback found.
- Simulcast: API endpoints exist to create/retrieve/delete simulcast targets; the platforms supported are not listed on the page. [opened] Pricing for simulcast: "contact sales" [opened: https://www.mux.com/pricing].
- Recording: automatic. Recording starts when the stream reaches "recording" status; the asset is created and becomes on-demand after the stream goes idle [opened, same docs page]. Clients auto-disconnect after 12 h; longer streams need Mux contact.
- Pricing, 1080p Plus list rates [opened: https://www.mux.com/pricing]:
  - Live encoding (input): $0.03125 per minute ingested.
  - Storage of recordings: $0.003 per minute per month.
  - Delivery: $0.001 per minute delivered, first 100,000 minutes/month free.
  - Free tier: 100,000 delivery minutes/month; $20 monthly credit on pay-as-you-go. Live is not free to encode. 720p cheaper; 2K/4K/Premium more (rates not on the fetched text).
  - Mux's own example: 1,200 live min/month -> $37.50 encoding, $3.60 storage, delivery $0 under the 100k free.

## 3. AWS IVS

- Low-latency channels [opened: https://docs.aws.amazon.com/ivs/latest/LowLatencyUserGuide/getting-started-create-channel.html]: ingest RTMPS or RTMP. The page does not show SRT there. Recording is an optional channel setting.
- Latency for low-latency channels [search hit: https://docs.aws.amazon.com/ivs/latest/LowLatencyUserGuide/what-is.html and https://aws.amazon.com/ivs/features/]: under 5 s per the docs; features page says 3-5 s, usually under 5 s. Requires the IVS player; third-party HLS players are not supported for lowest latency. Keyframe interval affects start: 2 s keyframe ~6-7 s start; 1 s keyframe ~3-4 s start.
- SRT ingest for IVS [search hit: the what-is page]: SRT is mentioned as ingest protocol for low-latency channels. Treat as search-hit only.
- Real-time Stages (WebRTC) [search hit: aws.amazon.com/ivs/features]: latency under 300 ms; ingest RTMPS and WHIP; output WebRTC; SRT not listed. Stage can be broadcast to a channel. [unverified: exact wording not opened]
- Pricing [opened: https://aws.amazon.com/ivs/pricing/], USD, first 10,000 hours tier for output:
  - Standard channel input: $2.00 per hour (Standard with Multitrack Video $0.50; Advanced HD $0.85; Advanced SD $0.50; Basic $0.20).
  - Output (per viewer-hour delivered, by resolution), North America/Europe: audio-only $0.0072; SD $0.036; HD $0.072; Full HD $0.144. Basic channels use the same output rates. Other regions higher (South America $0.0084-0.168; Asia etc. up to $0.184 for FHD; Australia to $0.20; South Korea to $0.25).
  - Real-time Stages, per participant-hour (publish and subscribe both counted; NA/EU): $0.072; audio-only $0.0072. Billing region is where viewers/participants connect.

## 4. MediaMTX (bluenviron/mediamtx)

- Latest release on the releases page: v1.21.3, "25 Oct" [opened: https://github.com/bluenviron/mediamtx/releases]. The year is not shown on the fetched text; assumed 2026 [unverified].
- Protocols per release notes [opened]: WHEP (panic fix mentioned), SRT, RTMP, RTSP, HLS are mentioned. WHIP was NOT mentioned in the fetched release notes [unverified: check README].
- Recording: yes, via fMP4 recorder with recordPath. Forwarding: "forward destinations" supporting RTSP, RTMP, SRT (per v1.20.0 notes) [opened].
- Implication: MediaMTX can be a self-hosted relay between ingest and analysis, but the WHIP status must be checked in its README before relying on it for phone WebRTC ingest.

## 5. Phone browser capture

(a) 1080p / 50-60 fps via getUserMedia
- No official source found that states iOS Safari's supported 1080p/60 combinations. [search hit: WebKit bugs 196214, 179994, 210186; MDN Constraints page] Older reports: 1280x720 max in 2017 WebKit bug; later reports say 1080p works on iOS 13.4+ on iPhone.
- MDN [search hit]: a single-value constraint (e.g. frameRate: 60) is "ideal"-like and may be silently lowered. Use ideal/min/max, and read track.getSettings() / getCapabilities() on the target device.
- A 2019 WebKit bug reports frameRate: 60 avoided a low-light fps drop [search hit; workaround, not a support statement].
- Result: 1080p30 is likely; 1080p50/60 must be tested on real iPhones. [unverified]
- Android Chrome: no source fetched for capture limits. [unverified]

(b) MediaRecorder MP4/H.264 on iOS Safari
- caniuse [opened: https://caniuse.com/mediarecorder]: iOS Safari supported from 14.5 onward (safe baseline); 14.0-14.4 disabled by default. Android Chrome: caniuse table shows only version 156 for the row; treat as supported in current Chrome [unverified detail].
- WebKit blog [search hit: https://webkit.org/blog/11353/mediarecorder-api/]: Safari supports MP4 with H.264 video and AAC audio. isTypeSupported('video/mp4') is the recommended runtime check. Safari 18.4 added WebM/Ogg/fragmented MP4 (search-hit guide; unverified).
- Practical: check MediaRecorder.isTypeSupported('video/mp4;codecs=avc1') first. Recording while streaming on iOS: no source found on resource limits [unverified].

(c) Screen lock / background on iOS
- WebKit bug reports and developer forums [search hit: bugs.webkit.org 226163, 230698, 259337, 255770; developer.apple.com/forums/thread/750254] describe: video/audio track goes "ended" or "muted" after roughly 30 s in background; after lock/unlock on iOS 17 outgoing video may not recover without re-requesting getUserMedia (~1 min). Suggested workaround: listen to visibilitychange and onmuted/ended, and re-call getUserMedia when the page is foregrounded.
- No official Apple document found. Treat as: capture stops on lock or background. Assume a native-like wakelock is not available in Safari (not verified). [unverified]
- Implication: a web phone stream must stay in the foreground with the screen on; reconnect logic is required.

(d) Maintained JavaScript WHIP client [search hits only]
- whip-whep (npm, medooze/whip-js; MIT; WHIP and WHEP modules; v1.2.0; about 357 weekly downloads at the time of the listing).
- @eyevinn/whip-web-client (github.com/Eyevinn/whip; Apache-2.0; a listing shows last push 2024-03-17, so possibly stale).
- whip-whep-client (TypeScript-first, CDN build; small download count).
- Recommendation: whip-whep (medooze) is the most established by downloads; verify recent commits before adopting. [search hit only]

(e) ONNX Runtime Web WebGPU
- [opened: https://onnxruntime.ai/docs/tutorials/web/ep-webgpu.html]: WebGPU "available out-of-box in latest versions of Chrome and Edge on Windows, macOS, Android and ChromeOS." Safari: only "Safari Technology Preview" is named; iOS not stated.
- Result: Android Chrome: WebGPU yes. iOS Safari: not confirmed by this page; likely needs testing on iOS 26/27 [unverified]. Plan a WASM (CPU) fallback.

## Cost sketch (for choosing; assumptions, not quotes)

Assumed: 4 events/month x 6 h = 1,440 minutes/month of live time; 300 average concurrent viewers across all live minutes (viewer-minutes = 432,000/month). This is an assumption to replace with real numbers.
- Cloudflare: storage 1,440 x $0.005 = $7.20; delivery 432,000 x $0.001 = $432.00. Total about $439/month (WebRTC WHEP delivery priced same as HLS delivery per page).
- Mux (1080p Plus): encoding 1,440 x $0.03125 = $45.00; storage $4.32; delivery (432,000 - 100,000) x $0.001 = $332.00. Total about $381/month.
- IVS Standard, HD output: input 24 h x $2.00 = $48.00; output 7,200 viewer-hours x $0.072 = $518.40. Total about $566/month. Basic input ($0.20/h) lowers input to $4.80 but output is the same.
- IVS Stages, NA/EU: 7,200 participant-hours x $0.072 = $518.40 (publishers count as well).
- Viewer count dominates cost. Recording: Cloudflare and Mux bill recording storage separately (see above).

## Gaps (what is not verified)
- Cloudflare HLS latency: not stated in docs.
- Cloudflare WHIP+WHEP path for analysis: no output of raw signal documented; WHEP is delivery only.
- Mux WHIP: not in the docs fetched.
- MediaMTX WHIP support: not in release notes fetched.
- iOS capture limits for 1080p50/60 and background behavior: only search snippets and bug reports.
- Android Chrome 1080p fps limits: not searched.
- iOS Safari WebGPU: not confirmed.
- IVS SRT for low-latency channels: search hit only.
- IVS Stages latency and ingest details: search hit only.
- Analysis-machine feed: Mac can only make outbound connections; this means it must pull (WHEP/HLS/SRT caller mode) from a cloud/relay, or receive via an outbound pull. Inference, not verified against a specific product doc.

## Sources
Opened:
- https://developers.cloudflare.com/stream/stream-live/
- https://developers.cloudflare.com/stream/webrtc-beta/
- https://developers.cloudflare.com/stream/stream-live/simulcasting/
- https://developers.cloudflare.com/stream/pricing/
- https://www.mux.com/docs/guides/start-live-streaming
- https://www.mux.com/pricing
- https://aws.amazon.com/ivs/pricing/
- https://docs.aws.amazon.com/ivs/latest/LowLatencyUserGuide/getting-started-create-channel.html
- https://github.com/bluenviron/mediamtx/releases
- https://onnxruntime.ai/docs/tutorials/web/ep-webgpu.html
- https://caniuse.com/mediarecorder

Search hit only:
- https://bugs.webkit.org/show_bug.cgi?id=226163 (and 230698, 259337, 255770, 196214, 179994, 210186)
- https://developer.apple.com/forums/thread/750254
- https://webkit.org/blog/11353/mediarecorder-api/
- https://developer.mozilla.org/en-US/docs/Web/API/Media_Capture_and_Streams_API/Constraints
- https://docs.aws.amazon.com/ivs/latest/LowLatencyUserGuide/what-is.html
- https://aws.amazon.com/ivs/features/
- https://www.npmjs.com/package/whip-whep
- https://github.com/medooze/whip-js
- https://github.com/Eyevinn/whip
