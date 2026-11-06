# 0001. Fundament: Stack, ML Werkbank, Designsystem und interner Zugang

**Date**: 2026-10-28
**Status**: In Progress

## Summary

Dieses Spec legt das technische Fundament von BoxingGPT fest. Der Code lebt in drei getrennten Repositories (Rust Backend, Next.js Oberfläche, Python Training) unter einem Planungsordner, die Daten in Neon Postgres, die Videos zuerst lokal auf deiner SSD. Modelle werden in Python trainiert, nach ONNX (ein austauschbares Modellformat) exportiert und laufen im Rust Backend ohne Python. Die Oberfläche folgt einem eigenen, dunklen Designsystem nach dem Vorbild deines TikTok Projekts, die Anmeldung läuft über Clerk und ist am Anfang nur für dich.

## Structure

Ein Sammelspec für vier Scope Features (Spec A im Scope). Jedes Teilspec ist für sich baubar.

| Teilspec | Feature im Scope | Art |
|---|---|---|
| [0001-stack-architektur.md](0001-stack-architektur.md) | 1 Stack und Architektur | Entscheidung (Proposed stack), das Grundgerüst baut `/develop` daraus |
| [0001-ml-werkbank.md](0001-ml-werkbank.md) | 5 ML Werkbank | Feature mit Anforderungen und Bauplan |
| [0001-designsystem.md](0001-designsystem.md) | 6 Designsystem und Oberfläche | Feature mit Anforderungen und Bauplan, Vorlage in [docs/design.md](../../design.md) |
| [0001-interner-zugang.md](0001-interner-zugang.md) | 7 Interner Zugang | Feature mit Anforderungen und Bauplan |

**Reihenfolge beim Bauen**: Stack (Grundgerüst) → Projektregeln (`/audit`, Feature 2) → Designsystem Schritt 1 (Tokens, Schriften, Tailwind Theme) → Interner Zugang → Designsystem Schritte 2 bis 7 → ML Werkbank. Die Anmeldeseite braucht die Tokens, alle weiteren Seiten brauchen den Zugang.

## Gemeinsame Verträge (gelten für alle Teilspecs)

**Ordner und Repositories**

```
BoxingGPT/                     Planungsrepository (GitHub privat: boxinggpt)
├── .gitignore                 enthält .env*, backend/, web/, ml/, .qodo/
├── docs/                      Konzept, Scope, Specs, design.md, Recherchen
├── backend/                   eigenes Git Repository: boxinggpt-backend (Rust)
├── web/                       eigenes Git Repository: boxinggpt-web (Next.js)
└── ml/                        eigenes Git Repository: boxinggpt-ml (Python, Training)
```

- Erster Schritt des Grundgerüsts, noch vor `git init`: die `.gitignore` des Planungsordners anlegen. Die heutige `.env.local` im Planungsordner (Neon und Clerk Schlüssel) wird am selben Tag auf `backend/.env.local` und `web/.env.local` verteilt und im Planungsordner gelöscht.
- Medien liegen nie in einem Repository.

**Verträge zwischen den Repositories (das Backend ist die einzige Quelle)**

- Genau ein Generator: utoipa erzeugt aus den Rust Typen die OpenAPI 3.1 Beschreibung `backend/contracts/openapi.json`. Die JSON Schemas unter `backend/contracts/schemas/*.json` zieht das Crate `contracts` aus `openapi.json#/components/schemas`; es gibt keinen zweiten Generator.
- Erste Verträge schon in Spec A: `ModelManifest` (die `model.json` der ML Werkbank), `MediaAsset`, `ApiError`, `Health`, `Me`.
- `web/` und `ml/` erzeugen daraus ihren Code und **checken ihn ein** (`web/lib/api/schema.d.ts`, `ml/src/boxinggpt_ml/contracts/`), zusammen mit einer Datei `CONTRACTS_COMMIT`, die den Backend Commit nennt, aus dem sie stammen.
- Quelle für die Erzeugung: Ordner `BACKEND_DIR` (Standard `../backend`), sonst `GET /openapi.json` eines laufenden Backends. Dieser Endpunkt ist ohne Anmeldung erreichbar und enthält keine Daten.
- Prüfungen: `cargo run -p contracts -- --check` (Backend), `pnpm contracts:check` (Web), `uv run contracts-check` (ML) schlagen fehl, wenn der neu erzeugte Stand vom eingecheckten abweicht.
- Jedes Format trägt `schema_version`; abwärts inkompatible Änderungen erhöhen sie. Eine Formatänderung beginnt immer im Backend.

**API Grundformen (gelten für jeden Endpunkt)**

- Fehler: `{"error": {"code": "<snake_case>", "message": "<Text>", "request_id": "<uuid>"}}` mit passendem HTTP Status.
- Listen: `{"items": [...], "next_cursor": null | "<cursor>"}`.
- Kopfzeile `x-request-id`: wird übernommen oder erzeugt, in jeder Antwort und jedem Fehler zurückgegeben, in Auftragsdaten an Worker weitergereicht und in allen Logs geführt.
- `GET /health`: `{"status": "ok" | "degraded", "db": "ok" | "error", "version": "<git sha>"}` mit HTTP 200; 503 nur, wenn der Prozess selbst nicht arbeitsfähig ist (sonst startet Railway bei jedem kurzen Neon Aussetzer neu).

**Zeitbasis und Medien**

- Jedes hochgeladene Video wird einmal in eine **Arbeitskopie** umgewandelt: H.264 und AAC in MP4, konstante Bildrate gleich der Ursprungsrate, Zeit beginnt bei 0 (`ffmpeg -fps_mode cfr -avoid_negative_ts make_zero -movflags +faststart`, Hardware Kodierung auf dem Mac). Das Original bleibt gespeichert, wird aber nie ausgeliefert oder analysiert.
- Alle Zeiten (`t_video_s`, Sekunden als Fließkomma) beziehen sich auf die Arbeitskopie. Im Worker gilt `t = bildindex × fps_den / fps_num`; im Browser `mediaTime` desselben Videos. Damit stimmen Analyse und Player überein.
- Spec A besitzt die Tabelle `media_asset` (Felder im Teilspec Stack); Spec B (0002) verweist darauf und erfasst abgeleitete Dateien in eigenen Tabellen.

**Umgebungsvariablen (Werte nur in `.env.local` des jeweiligen Repos, nie eingecheckt)**

| Variable | Repo | Zweck |
|---|---|---|
| `DATABASE_URL` | backend | Neon, gepoolte Verbindung (Host mit `-pooler`), laufende App |
| `DATABASE_URL_DIRECT` | backend | Neon, direkte Verbindung, Migrationen und Wartung |
| `DATABASE_URL_TEST` | backend | direkte Verbindung zum Neon Zweig `test` |
| `CLERK_ISSUER` | backend | Clerk Instanz URL; daraus `/.well-known/jwks.json` |
| `CLERK_AUTHORIZED_PARTIES` | backend | erlaubte Herkunft der Token, kommagetrennt (lokal `http://localhost:3000`) |
| `CORS_ALLOWED_ORIGINS` | backend | erlaubte Browserherkunft für die API (lokal gleich `CLERK_AUTHORIZED_PARTIES`) |
| `DEFAULT_USER_ROLE` | backend | Rolle neuer Nutzer, jetzt `admin` |
| `MEDIA_URL_SECRET` | backend | Schlüssel für signierte Medienadressen (mindestens 32 zufällige Bytes) |
| `MEDIA_URL_SECRET_PREVIOUS` | backend | optional, alter Schlüssel während eines Wechsels |
| `MEDIA_ROOT` | backend | Medienspeicher als `object_store` Adresse, lokal `file:///Volumes/<ssd>/boxinggpt/media`, später `s3://…` (R2) |
| `MODEL_DIR` | backend, ml | Ordner mit veröffentlichten ONNX Modellen |
| `FFMPEG_BIN`, `FFPROBE_BIN` | backend | Pfade zu ffmpeg und ffprobe (Standard: aus `PATH`) |
| `CLERK_SECRET_KEY` | web | Clerk Server Schlüssel (das Backend braucht ihn erst mit Spec I) |
| `NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY` | web | Clerk öffentlicher Schlüssel |
| `NEXT_PUBLIC_API_URL` | web | öffentliche Backend Adresse (lokal `http://localhost:8080`), auch für Videos |
| `API_URL` | web | Backend Adresse nur für Servercode (auf Railway die private Adresse), Standard `NEXT_PUBLIC_API_URL` |
| `APP_URL` | web | eigene Adresse, Ziel der Clerk Einladungslinks (lokal `http://localhost:3000`) |
| `ML_DATA_ROOT` | ml | normaler Pfad für `mlflow/` und `dvc-store/` (lokal auf der SSD) |
| `MLFLOW_TRACKING_URI` | ml | lokaler MLflow Server (`http://127.0.0.1:5000`) |

**Sprache und Konventionen**

- Code, Bezeichner, Commit Nachrichten und Codekommentare auf Englisch. Oberflächentexte Englisch als Standard, Deutsch umschaltbar.
- Identifikatoren sind UUID Version 7, immer in der Anwendung erzeugt (`Uuid::now_v7()` in Rust, `uuid_utils` in Python), nie als Datenbankstandard.
- Alle Zeitstempel in der Datenbank kommen aus Postgres `now()`, nie aus der Uhr eines Workers.

## Decision

**Chosen option**: Option 1: Rust Monolith mit Analyseworkern, Next.js Oberfläche, Python nur fürs Training (Details in [rationale.md](rationale.md)).

Ein Rust Backend (axum, sqlx, eigene Postgres Warteschlange, ffmpeg als Prozess, ONNX Runtime) mit getrennt startbaren Analyseworkern, eine Next.js 16 Oberfläche mit Tailwind und eigenem Designsystem, Clerk für die Anmeldung, Neon als Datenbank, lokale Medien auf SSD, Python mit uv, MLflow und DVC fürs Training, Hosting später auf Railway.

**Implementation skills**: je Teilspec aufgeführt; alle global unter `~/.claude/skills/` installiert: `axum-web-framework`, `sqlx`, `rust-async-patterns`, `coding-guidelines`, `m06-error-handling`, `m07-concurrency`, `m10-performance`, `m15-anti-pattern`, `neon-postgres`, `postgres`, `redis-patterns`, `ffmpeg`, `use-railway`, `nextjs-turbopack`, `vercel-react-best-practices`, `vercel-composition-patterns`, `tailwind-design-system`, `playwright-cli`, `vitest`, `clerk`, `clerk-setup`, `clerk-custom-ui`, `clerk-backend-api`, `clerk-testing`, `uv`, `pytorch-patterns`, `mlflow-onboarding`, `mlflow-docs`, `computer-vision-opencv`.

## Consequences

**Positive**:
- Ein Prozess für API und Logik, Analyse skaliert getrennt auf eigenen Rechnern.
- Keine Python Laufzeit in Produktion; Modelle laufen schnell auf dem Mac (CoreML) und in der Cloud (CUDA).
- Eine Quelle und ein Generator für alle Verträge; Abweichungen fallen in der Prüfung jedes Repos auf.
- Analyse und Player rechnen mit derselben Zeitbasis.

**Negative / tradeoffs**:
- Drei Repositories bedeuten drei Werkzeugketten und Vertragsänderungen in mehreren Schritten.
- Jedes Video wird einmal neu kodiert (Rechenzeit und doppelter Speicher).
- `ort` ist nur als Vorabversion (2.0 rc) verfügbar; exakte Version festhalten und jedes Update testen.
- Neons Pooler kann keine Postgres Benachrichtigungen; die Warteschlange fragt ab, solange ein Worker läuft, und hält Neon in dieser Zeit wach.
- Clerk kostet ab einer bestimmten Nutzerzahl Geld pro aktivem Nutzer und bindet die Anmeldung an einen Anbieter.

**Neutral**:
- Sentry wird bewusst erst zum Schluss angebunden; bis dahin strukturierte Logs mit Anfragekennung.
- Railway hat keine GPUs; Analyseworker mit GPU brauchen später einen zweiten Anbieter.

## Follow-up

- [ ] Die global installierten Agent Skills (siehe Implementation skills) und die verbundenen MCP Server (Neon, Clerk, Railway, Cloudflare, alle auf Nutzerebene) gehören in den Abschnitt `## Agent skills` der Root `AGENTS.md` jedes Repositories; das erfasst `/audit` (Feature 2).
- [ ] Für ONNX Runtime und `ort`, DVC, Pose Erkennung sowie Cloudflare R2 und Stream gibt es keinen passenden Agent Skill; hier gilt die offizielle Dokumentation. Erneut suchen, sobald diese Teile gebaut werden.
- [ ] Scope Feature 1 sagt „Fehler werden zentral erfasst“. Sentry kommt laut Entscheidung erst zum Schluss; bis dahin gilt strukturierte Protokollierung. Den Scope Text beim nächsten `/scope` angleichen.
- [ ] GPU Anbieter für Cloud Training und Cloud Analyse wählen, sobald der Mac nicht mehr reicht (Kandidaten: Modal, RunPod, Lambda).
- [ ] Umzug Medien, Modelle und DVC Speicher nach Cloudflare R2, wenn Analyse oder Team in die Cloud gehen; Worker laden Modelle dann beim Start nach `MODEL_DIR`.
- [ ] Warteschlange auf Redis umstellen, wenn Durchsatz oder Livebetrieb es verlangen (gleiche Schnittstelle).
- [ ] Produktions Dockerfile mit festgelegter statischer ffmpeg Version (7 oder neuer), sobald auf Railway deployt wird.

## Rationale

Begründung, verglichene Optionen, Quellen und Ergebnis der Gegenprüfung: siehe [rationale.md](rationale.md).
