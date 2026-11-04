# Tool discovery: livebetrieb (2026-11-04)

Method: `npx -y skills find <term>` per tool; `npx -y skills add <repo> --list` for existence. Installed skills in ~/.claude/skills were skipped (none of the candidates overlap). Verified = found in repo --list. Find only = search hit, not confirmed in repo list.

## MediaMTX (RTMP/SRT/WebRTC)
- damionrashford/media-os@mediamtx-server (16 installs) - VERIFIED. Server config and operation.
- damionrashford/media-os@mediamtx-docs (17 installs) - VERIFIED. Docs lookup.
- damionrashford/media-os@workflow-streaming-distribution (13 installs) - VERIFIED in repo, streaming workflow.
- moq-dev/moq@moq (40 installs) - find only. Media-over-QUIC, not MediaMTX.
- yangge521/dev-skills-zh@rtmp-streaming (1 install) - find only.
- MCP: none found for MediaMTX. Search returned only the upstream project (github.com/bluenviron/mediamtx). Control API exists; a wrapper would be custom.

## Cloudflare Stream
- code-dimension/code-dimension-skills@cloudflare-stream (1 install) - VERIFIED. Covers Stream VOD and live, webhooks, limits, pricing.
- cloudflare/skills: no Stream skill (Basin and K2 hits are unrelated).
- MCP: already connected, not offered.

## WebRTC / WHIP / getUserMedia (browser)
- claude-dev-suite/claude-dev-suite@webrtc (211 installs) - VERIFIED. General WebRTC.
- voidmatcha/frontend-niche-skills@media-capture-device-contracts (2 installs) - find only. getUserMedia and device contracts.
- ethankennerly/usertest-recorder-nextjs@browser-media-recording (1 install) - find only. MediaRecorder.
- cometchat/cometchat-skills@cometchat-react-calls (11 installs) - find only. Vendor SDK, weak fit.
- WHIP: no dedicated WHIP skill found. Only unrelated "whip" hits.
- MCP: not searched (budget used on other tools).

## Hetzner Cloud (small VPS)
- laguagu/claude-code-nextjs-skills@hetzner-cloud (117 installs) - VERIFIED.
- connorads/dotfiles@hetzner-server (235 installs) - find only. Not confirmed in repo --list.
- evolv3-ai/vibe-skills@hetzner (42 installs) - find only.
- fcakyon/claude-codex-settings@hetzner-deploy (78 installs) - find only.
- MCP (web search): dkruyt/mcp-hetzner (Python, Cloud API, third party). WBF Solutions hetzner-cloud-mcp (PHP, MIT, 60 tools, Cloud API plus SSH). ivarwerner/hetzner-mcp (local, token stays on machine). None official; security and maintenance not checked.
  - https://glama.ai/mcp/servers/@dkruyt/mcp-hetzner
  - https://glama.ai/mcp/servers/zjagtu4ouo

## Docker Compose deployment
- docker/skills@docker-compose-patterns (1.7K installs) - VERIFIED. Official Docker repo.
- manutej/luxor-claude-marketplace@docker-compose-orchestration (3K installs) - find only.
- pluginagentmarketplace/custom-plugin-docker@docker-compose-setup (209 installs) - find only.
- seb1n/awesome-ai-agent-skills@docker-compose-setup (131 installs) - find only.
- MCP (web search): Krelborn/docker-compose-mcp (Node, stop, pull, restart, logs; runs with user's Docker permissions). Only point it at trusted compose files.
  - https://glama.ai/mcp/servers/Krelborn/docker-compose-mcp

## Notes
- No credible hit for a dedicated WHIP skill.
- No MCP server for MediaMTX.
- Hetzner MCP servers are all third party; check before connecting to production.
