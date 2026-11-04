2026-11-04

# Tool discovery: stack audit (BoxingGPT)

Read-only discovery. Nothing installed. Only this cache file was written.

Method: `npx -y skills find <term>` per technology. `npx -y skills add <repo> --list` for repo existence and skill-name checks. Installs are the skills.sh counts from `find`. "verified" = the skill name appears in the repo's `--list` output (existence only, content not reviewed). "find only" = search hit, not confirmed in repo list.

Skipped (already covered by installed skills or connected MCP): Playwright (playwright-cli), Vitest (vitest), Sentry (sentry plugin skills + MCP), Neon (neon-postgres + MCP), Railway (railway-deploy, use-railway), ffmpeg, Tokio (rust-async-patterns), Tailwind design (tailwind-design-system, which is design-system guidance, not Tailwind 4 API; candidates below cover the API).

## Tailwind CSS 4
- janszewczyk/claude-plugins@tailwind-css-4 - verified, 8 installs. Best named match.
- yuniorglez/gemini-elite-core@tailwind4-expert - find only, 63 installs.
- tangledgroup/tangled-skills@tailwindcss-4-2 - find only, 1 install. Repo lists 6 skills.
- No official tailwindlabs skill found.

## TanStack Query
- tanstack-skills/tanstack-skills@tanstack-query - verified, 10.2K installs. Org name suggests official TanStack; strongest candidate.
- deckardger/tanstack-agent-skills@tanstack-query-best-practices - find only, 13K installs. Repo lists 4 skills.

## openapi-typescript / openapi-fetch
- hjemmesidekongen/ai@openapi-typescript - verified, 2 installs. Low adoption.
- prescottprue/agent-skills@openapi-fetch - verified, 3 installs. Low adoption.
- oakoss/agent-skills@openapi - find only, 191 installs. Generic.
- Weak overall; the generator and client are simple enough to document from official docs.

## utoipa (Rust OpenAPI)
- suryavirkapur/skills@utoipa-axum - verified, 65 installs. Fits axum-web-framework.
- melonask/utoipa-skills@utoipa - verified, 11 installs.

## tracing (Rust logging)
- claude-dev-suite/claude-dev-suite@rust-tracing - verified, 1 install. Repo lists 738 skills.
- hashintel/hash@rust-tracing-practices - find only, 1 install. Repo lists 15 skills.
- opentelemetry-rust skills exist (smithery.ai, cedricziel) but are find only, 1-2 installs. Not needed unless OTel export is planned.

## ESLint flat config
- Nothing credible. eslint/eslint repo has no skill ("No skills found"). Find-only hits: skills.volces.com@eslint-flat-config-validator (7 installs), rstackjs/agent-skills@migrate-to-rslint (78, migration to rslint, not flat config). Treat as none.

## Prettier
- Nothing credible with adoption. biomejs/biome@prettier-compare - find only, 73 installs (Biome vs Prettier comparison; repo list failed to parse). patricio0312rev/skills@eslint-prettier-config - find only, 1.1K installs (generic).

## Biome
- bobmatnyc/claude-mpm-skills@biome - verified, 941 installs.
- paulrberg/agent-skills@biome-js - find only, 1.1K installs.
- biomejs/biome@biome-developer - find only, 308 installs, official Biome repo (its `--list` failed to parse, so not confirmed).

## lefthook (git hooks)
- fandhe-ai/agent-reference-skills@lefthook - verified, 1.2K installs. Best adoption.
- aaronflorey/agent-skills@lefthook - verified, 9 installs. Owner not checked as lefthook maintainer.

## GitHub Actions CI
- wshobson/agents@github-actions-templates - verified, 17.9K installs. Workflow templates.
- callstackincubator/agent-skills@github-actions - verified, 11.6K installs. Repo lists 10 skills.
- github/awesome-copilot@github-actions-hardening - verified, 2.4K installs. Security hardening; useful for the release pipeline.
- akin-ozer/cc-devops-skills@github-actions-validator - find only, 667 installs.

## cargo-nextest
- laurigates/claude-plugins@cargo-nextest - verified, 97 installs. Only nextest-specific hit.
- full-stack-skills/rust-skills@rust-testing - find only, 161 installs. General Rust testing.

## pyright
- laurigates/claude-plugins@basedpyright-type-checking - verified, 328 installs. Basedpyright variant, not plain pyright.
- bobmatnyc/claude-mpm-skills@pyright - verified, 187 installs. Plain pyright.
- microsoft/pyright@pyright-issue-analysis - find only, 1 install. Issue triage, not usage. Not useful.

## ruff
- laurigates/claude-plugins@ruff-linting - verified, 479 installs.
- github/awesome-copilot@ruff-recursive-fix - verified, 1.5K installs. Narrow use.
- laurigates/claude-plugins@ruff-formatting - find only, 82 installs.

## pytest
- github/awesome-copilot@pytest-coverage - verified, 12.9K installs.
- bobmatnyc/claude-mpm-skills@pytest - verified (name present), install count not recorded.
- laurigates/claude-plugins@pytest-advanced - find only, 359 installs.

## next-intl (Next.js App Router i18n)
- github/awesome-copilot@next-intl-add-language - verified, 9.4K installs.
- liuchiawei/agent-skills@next-intl-app-router - verified, 607 installs. Best fit for App Router routing.
- andrewsrigom/agent-skills@next-intl-routing-and-navigation (7 installs), @next-intl-server-runtime (8), @next-intl-messages-and-formatting (9) - find only; repo has 63 skills.

## ONNX Runtime (ort crate, Rust)
- Nothing found. Search for "ort onnxruntime rust" returned "No skills found". The earlier cache (bilderkennung.md) already rejected microsoft/onnxruntime ort-build/ort-test as maintainer-only.

## MCP servers (web search, 2 queries used)
- GitHub MCP: github/github-mcp-server (official GitHub). Remote endpoint and a local Docker image (ghcr.io/github/github-mcp-server). Search snippets only; the repo was not opened directly. Tool counts and star figures conflict across listings.
- Playwright MCP: microsoft/playwright-mcp (Microsoft, Apache-2.0). Setup `npx @playwright/mcp@latest`. Note it is separate from the installed playwright-cli skill. Version figures conflict across aggregators.

## Found nothing
- Rust ort (ONNX Runtime) skill.
- ESLint flat-config skill with adoption.
- Prettier skill with adoption.
- Plain nextest skill beyond laurigates.
- Official Tailwind 4 or ESLint skill.
