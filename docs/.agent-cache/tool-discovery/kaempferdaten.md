2026-10-29

# Tool discovery: Rust data collection backend (discovery only, nothing installed)

## Already installed (not offered again)
Local ~/.claude/skills includes: postgres, sqlx, neon-postgres, rust-async-patterns, axum-web-framework, m06-error-handling, m07-concurrency, m10-performance, m15-anti-pattern, coding-guidelines, redis-patterns, railway-deploy, scope, develop, architect, check, test, debug, sync.

## Skills (checked via `npx skills find`; `--list` run non-interactively)

Rust
- full-stack-skills/rust-skills: rust-concurrency (tokio, backpressure, shutdown, task supervision), rust-cargo-build, rust-cli, rust-code-review. 33 skills, strongest Rust set found.
- actionbook/rust-skills: "web services" skill covering axum, reqwest, tower, rate limiting, middleware. Overlaps with installed axum-web-framework; use only for reqwest/tower gaps.
- tenequm/skills@rust-dev: Rust day-1 guide, crate shortlist (tokio, serde, axum, sqlx). Mostly generic.
- full-stack-skills/rust-skills@rust-http-client (find hit, 111 installs, not separately listed): reqwest client patterns. Verify before use.
- resonatehq/resonate-skills@resonate-durable-sleep-scheduled-work-rust (find hit, 1 install): durable scheduled work in Rust. Low adoption; repo has YAML parse errors on other skills.

HTML parsing and scraping (not Rust)
- mindrally/skills@beautifulsoup-parsing (887 installs), mindrally/skills@cheerio-parsing (837). Python and JS only, so reference material at most.

Wikidata and SPARQL
- kltng/humanities-skills@wikidata-search (17 installs, verified in repo): keyword and entity search, Special:EntityData, WDQS SPARQL. Best match for the Wikidata client.
- beita6969/scienceclaw@wikidata-knowledge (18 installs, find hit; repo listing showed other skills skipped for bad frontmatter, this one not confirmed).
- letta-ai/skills@sparql-university (42 installs, find hit, not confirmed in repo listing): SPARQL learning material.
- fuzheado/wikipedia-ai-skills@wikimedia-api-access (14 installs, find hit, unchecked): Wikimedia API access.

Scheduling
- No credible Rust cron skill found. Weak candidates only: epappas/rustclaw@cron (1 install), resonate above.

Fuzzy matching and entity resolution
- dadbodgeoff/drift@fuzzy-matching (50 installs): the repo has no valid SKILL.md, so it is unusable.
- No credible Postgres or Rust entity-resolution skill found. Installed postgres skill is the nearest fit (pg_trgm, if covered).

Data pipeline
- wshobson/agents@data-quality-frameworks (11.4K): generic, not Rust. Low relevance.

## MCP servers (dev-time helpers for the agent, not runtime dependencies of the backend)
- Wikidata MCP (zzaebok/mcp-wikidata, Python, uv): https://playbooks.com/mcp/zzaebok-wikidata. Most established listing; search IDs, metadata, run SPARQL. Read-only use.
- Wikidata SPARQL MCP (QuentinCody, Cloudflare Workers): https://lobehub.com/bg/mcp/quentincody-wikidata-sparql-mcp-server. SPARQL-focused alternative.
- Wikidata MCP (ryge, Python): https://lobehub.com/ru/mcp/ryge-wikidata-mcp. sparql_query tool against the public endpoint.
- Fetch MCP (official reference): https://glama.ai/mcp/servers/@modelcontextprotocol/fetch. Fetches pages, converts to Markdown. Also packaged as mcp-server-fetch on PyPI: https://pypi.org/project/mcp-server-fetch
- Scrapling MCP: https://scrapling.readthedocs.io/en/latest/ai/mcp-server/ . Browser-fingerprint HTTP fetching, 10 tools. Useful for testing scrape targets, not for the Rust crawler itself.
- Firecrawl and Apify (hosted scraping MCPs): not recommended for a polite self-hosted crawler; third-party cost and terms.
- Note: the Wikidata MCP listings are community projects, not Wikimedia-official. Code, licences and maintenance not verified.

## Found nothing
- Rust HTML scraper or parsing skill (scraper/select crate): nothing credible.
- Rust cron scheduler skill: nothing with adoption.
- Postgres fuzzy or entity-resolution skill: nothing credible.
- Rust data pipeline skill: nothing.
- Official Wikidata MCP: none exists.

Searches used: 3 of 8 (wikidata MCP server, web scraping MCP server, fetch MCP server). Skill registry queries: all 10 terms.
