# BoxingGPT

## Stack

- **Aufbau**: Planungsrepository (dieser Ordner, `docs/`) mit drei eigenen Git Repositories darin: `backend/` (Rust), `web/` (Next.js), `ml/` (Python, nur Training); Verträge kommen immer aus dem Backend (Spec 0001)
- **Backend**: Rust stable (Edition 2024), Cargo Workspace, axum 0.8 auf tokio, sqlx 0.9 auf Neon Postgres, `ort` (ONNX Runtime), ffmpeg ab 7, `object_store`, utoipa (OpenAPI 3.1)
- **Web**: Next.js 16, React 19, TypeScript streng, Tailwind CSS 4, `openapi-fetch`, TanStack Query, Clerk
- **ML**: Python 3.12 mit uv, PyTorch (MPS), MLflow, DVC; Ausgabe ONNX oder `logistic_json`
- **Dienste**: Neon, Clerk, Cloudflare (Stream, später R2), Stripe Connect, Railway (später), Hetzner (Eingangsserver), Sentry (zum Schluss)
- **Package manager**: cargo, pnpm, uv

## Build approach

Tracer Bullet: zuerst ein dünner, echter Weg durch alle Schichten, danach wird jede Stufe einzeln dicker.

## Commands

```bash
# Je Repository nach dem Grundgerüst (Spec 0001)
cd backend && cargo build && cargo nextest run && cargo run -p api      # Migration: cargo run -p api -- migrate
cd web && pnpm install && pnpm dev && pnpm test                         # Verträge: pnpm contracts:check
cd ml && uv sync --locked && uv run pytest                              # Verträge: uv run contracts-check
```

## Specs

Stored in `docs/specs/`. Format: `docs/specs/NNNN-title/` (Sammelspec mit `index.md`, Teilspecs, `rationale.md`). Scope in `docs/scope/`, Gestaltung in `docs/design.md`, Konzept in `docs/concept/`.

## Rules

- Clean Architecture: das Crate `domain` ist rein (keine Ein und Ausgabe, kein sqlx, axum, tokio); Schnittstellen (Traits) liegen innen, Adapter (`db`, `jobs`, `media`, `vision`, `ingest`, `corpus`) außen; zusammengesetzt wird nur in `api` und `worker`.
- Abhängigkeiten zeigen nur nach innen; über Grenzen gehen eigene Typen (DTOs), nie Datenbankzeilen oder interne Typen in API Antworten.
- Anwendungsfälle sind dünn: sie rufen Domainlogik und Schnittstellen auf, Fachregeln stehen in `domain`.
- Fehler: `thiserror` in Bibliotheken, `anyhow` nur in Programmen, Fehlerform `ApiError`; kein `unwrap` oder `expect` außerhalb von Tests.
- Jedes Programm prüft beim Start alle Umgebungsvariablen und bricht mit klarer Meldung ab.
- Öffentliche Schnittstellen sind dokumentiert: Rustdoc an `pub` Elementen, utoipa an jedem Endpunkt, TSDoc an exportierten Funktionen.
- Erzeugte Verträge (`schema.d.ts`, `contracts/`) nie von Hand ändern; jede Formatänderung beginnt im Backend.
- Web: benannte Exporte, keine Fachlogik in Komponenten, Barrierefreiheit nach WCAG AA, Tokens aus `docs/design.md`.
- Produktregeln: Quellen und Herkunft erscheinen nie in Oberfläche, öffentlicher API oder Feed; Jugendkämpfe haben auf unserer Plattform nie Märkte.
- Schlank bauen: keine erfundenen Schalter, Zustände oder Dienste, die kein Spec verlangt.

## Tooling

- Format und Prüfung: Rust `rustfmt` und `clippy -D warnings`; Web ESLint (flache Konfiguration) und Prettier; ML `ruff` (Format und Prüfung) und `pyright` streng.
- Vor jedem Commit (lefthook je Repository): geänderte Dateien formatieren, prüfen, Typen checken.
- Tests: Rust `cargo nextest` mit Datenbanktests auf einem Neon Testzweig; Web Vitest und Playwright; ML pytest. Eingerichtet von `/test`.
- CI: noch nicht.

## Git

- integration: on (je Repository)
- branch prefix: feat/
- commit: end-of-build
- Nachrichten als Conventional Commits; nie Claude als Co Author, keine Zeile „Generated with Claude Code“.
- Push und Pull Requests nur nach Bestätigung.

## Agent skills

- [ponytail](~/.claude/skills/ponytail/): die einfachste Lösung, die wirklich funktioniert
- [karpathy-guidelines](~/.claude/skills/karpathy-guidelines/): kleine, überprüfbare Änderungen statt Umbauten

Skills je Repository (Rust, Web, ML, Stripe, Solana und weitere, global installiert) stehen unter „Implementation skills“ in den Specs und kommen nach dem Grundgerüst in `backend/AGENTS.md`, `web/AGENTS.md` und `ml/AGENTS.md`. Declined: docker-compose-patterns · MCP servers: Neon, Cloudflare, Clerk, Railway, Sentry (connected), Stripe, GitHub, Playwright (recommended)

## Context files

<!-- Nested AGENTS.md files are listed here as they are created -->

_Drafted by /audit from the repo, worth a quick human pass. Edit freely: once a line stops matching this draft, later runs treat it as curated and will flag rather than overwrite it._
