# 0001a. Stack und Architektur

## Summary

Das Backend ist ein Rust Programm aus mehreren Modulen (modularer Monolith) mit getrennt startbaren Analyseworkern, die Videos über ffmpeg lesen und Modelle über ONNX Runtime ausführen. Daten liegen in Neon Postgres, lange Analyseaufträge laufen über eine kleine Warteschlange in Postgres, Videos zunächst auf deiner SSD, jedes Video als einheitliche Arbeitskopie. Die Oberfläche ist Next.js 16 mit Tailwind, die API ist REST mit automatisch erzeugter Beschreibung. Alles läuft lokal auf deinem Mac, später auf Railway.

## Proposed stack

| Layer | Choice | Reason |
|---|---|---|
| Architekturmuster | Modularer Monolith (`api`) plus getrennte Analyseworker (`worker`) aus einem Cargo Workspace | Ein Ort für Logik und Daten, die teure Analyse skaliert getrennt und kann auf GPU Rechner wandern |
| Backend Sprache | Rust stable, Edition 2024 | Entschieden im Konzept (Geschwindigkeit, Sicherheit, ein Binary) |
| Webframework | axum 0.8 (geprüft: 0.8.9, April 2026) auf tokio | Standard im Rust Ökosystem, Middleware über tower, WebSockets eingebaut für den späteren Livefeed |
| Datenbank | Neon Postgres, Region Frankfurt | Relational, verzweigbar für Tests, EU Daten, bereits eingerichtet |
| Datenbankzugriff | sqlx 0.9 (geprüft: 0.9.0, Mai 2026), SQL mit Prüfung beim Kompilieren, Migrationen, Offline Modus (`.sqlx` eingecheckt) | Volle Kontrolle über SQL für Ereignisspeicher und Statistik, Bau ohne Datenbankverbindung möglich |
| Hintergrundaufträge | Eigene Warteschlange in Postgres hinter der Schnittstelle `JobQueue`; später Redis mit gleicher Schnittstelle | Keine zusätzliche Infrastruktur, funktioniert mit Neons Pooler |
| Videodekodierung | ffmpeg und ffprobe ab Version 7 als eigener Prozess, Rohbilder per Pipe an Rust; Start verweigert bei älterer Version | Hardware Dekodierung auf dem Mac (VideoToolbox), gleicher Weg für Dateien, RTMP und SRT |
| Modellausführung | ONNX Runtime über `ort` exakt `=2.0.0-rc.15` (geprüft Oktober 2026); CoreML auf macOS, CUDA auf Linux, jeweils per Zielplattform eingeschaltet, sonst CPU | Industriestandard für exportierte Modelle, kein Python in Produktion |
| Medienspeicher | Crate `object_store` (geprüft: 0.14.2, September 2026) über `MEDIA_ROOT`: jetzt lokales Dateisystem, später Cloudflare R2 über die S3 Schnittstelle | Eine Schnittstelle, Umzug ist eine Einstellung |
| API Stil | REST mit JSON, OpenAPI 3.1 aus dem Rust Code (utoipa), später WebSockets für Livedaten | Passt zu „Backend ist die Quelle“ |
| Verträge | Ein Generator (utoipa); JSON Schemas werden aus `openapi.json` gezogen, kein zweites Werkzeug | Zwei Generatoren würden sich bei Aufzählungen und leeren Werten widersprechen |
| Frontend | Next.js 16 (geprüft: 16.4.3 auf npm), React 19, TypeScript streng, App Router | Bekannt aus dem TikTok Projekt, Serverrendering für spätere öffentliche Seiten |
| Styling | Tailwind CSS 4 mit eigenen Tokens und eigenen Komponenten, keine Komponentenbibliothek | Details in [0001-designsystem.md](0001-designsystem.md) |
| Paketmanager Web | pnpm | Strenge Abhängigkeiten, schnell |
| API Client Web | Typen mit openapi-typescript aus `openapi.json` (eingecheckt), Aufrufe über openapi-fetch, Zwischenspeicher über TanStack Query | Typsicher ohne Codegenerator mit eigenem Laufzeitcode |
| Anmeldung | Clerk (Next.js SDK im Web, Tokenprüfung im Rust Backend über die öffentlichen Schlüssel) | Details in [0001-interner-zugang.md](0001-interner-zugang.md) |
| Konfiguration | `.env.local` je Repository (nie eingecheckt), im Backend über dotenvy; in Produktion Railway Variablen | Geheimnisse bleiben außerhalb von Git |
| Protokolle | `tracing` mit JSON Ausgabe, `x-request-id` je Anfrage und Auftrag; Abfrageparameter werden nie protokolliert | Strukturierte Logs ab Tag 1, keine Signaturen in Logs |
| Fehlerüberwachung | Sentry, bewusst zum Schluss angebunden | Entscheidung des Projektinhabers |
| Codehosting | GitHub, private Repositories: `boxinggpt`, `boxinggpt-backend`, `boxinggpt-web`, `boxinggpt-ml` | Standard, gute Werkzeuganbindung |
| Lokale Umgebung | Neon in der Cloud, Rust, Next.js und ML direkt auf dem Mac, ffmpeg über Homebrew, Medien auf externer SSD | Container auf dem Mac erreichen weder GPU noch Neural Engine |
| Hosting später | Railway für API, Web und CPU Worker (Region EU), Migration als Schritt vor dem Deploy; GPU Worker bei einem eigenen GPU Anbieter (Wahl bei Bedarf) | Bekannt aus dem TikTok Projekt; Railway bietet keine GPUs |

Versionen ohne „geprüft“ werden beim Grundgerüst auf den aktuellen Stand gebracht und dann festgehalten.

**Implementation skills**: `axum-web-framework` (`manutej/luxor-claude-marketplace`, `~/.claude/skills/axum-web-framework/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`) · `rust-async-patterns` (`wshobson/agents`, `~/.claude/skills/rust-async-patterns/`) · `coding-guidelines`, `m06-error-handling`, `m07-concurrency`, `m10-performance`, `m15-anti-pattern` (`actionbook/rust-skills`, `~/.claude/skills/<name>/`) · `neon-postgres` (`neondatabase/agent-skills`, `~/.claude/skills/neon-postgres/`) · `postgres` (`timescale/pg-aiguide`, `~/.claude/skills/postgres/`) · `redis-patterns` (`affaan-m/ecc`, `~/.claude/skills/redis-patterns/`) · `ffmpeg` (`digitalsamba/claude-code-video-toolkit`, `~/.claude/skills/ffmpeg/`) · `nextjs-turbopack` (`affaan-m/ecc`, `~/.claude/skills/nextjs-turbopack/`) · `use-railway` (`railwayapp/railway-skills`, `~/.claude/skills/use-railway/`)

## Aufbau des Backends (Cargo Workspace)

| Crate | Art | Inhalt |
|---|---|---|
| `api` | Programm | axum Server: Routen, Anmeldung, OpenAPI, Medienauslieferung; Unterbefehl `api migrate` |
| `worker` | Programm | mit `--role analysis` (Standard) Analyseworker für `analysis.run` und `recording.split` (Spec 0004), einen Auftrag gleichzeitig; mit `--role data` Datenworker für Abrufe (Spec 0003); mit `--role corpus` Korpusworker für Videosuche und Download (Spec 0006, braucht `yt-dlp`, Deno und ffmpeg); mit `--role live` Liveworker für `live.run` und `live.finalize` (Spec 0008, auf dem Mac) |
| `domain` | Bibliothek | reine Typen und Logik ohne Ein und Ausgabe (Taxonomie, später Rating und Pricing) |
| `db` | Bibliothek | sqlx Abfragen und `migrations/` |
| `jobs` | Bibliothek | Schnittstelle `JobQueue` und die Postgres Umsetzung |
| `vision` | Bibliothek | ffmpeg Prozesssteuerung, Arbeitskopie, Bildvorbereitung, ONNX Ausführung, Modelllader; Stufenrahmen mit Zwischenspeicher `vision::pipeline` (Spec 0004) |
| `media` | Bibliothek | Zugriff auf den Medienspeicher über `object_store`, signierte Adressen |
| `ingest` | Bibliothek | Anschlüsse an Datenquellen, Leser, Vereinheitlichung, Abruf, Abgleich (Spec 0003); genutzt von `api data …` und `worker --role data` |
| `corpus` | Bibliothek | Videosuche, Zuordnungswert, Download über `yt-dlp` (Spec 0006a); genutzt von `api video …` und `worker --role corpus` |
| `contracts` | Bibliothek und Programm | Typen für API und Formate; erzeugt `contracts/openapi.json` und zieht daraus `contracts/schemas/`; `--check` Modus |

Regel: `domain` hängt von nichts Technischem ab; nur `api` und `worker` sind ausführbare Programme.

## Tabellen, die Spec A besitzt

`app_user` (siehe [0001-interner-zugang.md](0001-interner-zugang.md)), `job` und `media_asset`. Spec B ([0002](../0002-domaene-datenmodell/index.md)) verweist auf `media_asset` (Videos der Kämpfe, Porträts) und legt alles Weitere an; abgeleitete Dateien (Posedaten, Clips, Ausschnitte) erfasst Spec B in `analysis_run.artifacts` und `bout_event.evidence`, nicht als eigene `media_asset` Zeilen.

`media_asset`
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid (v7) | ja | Primärschlüssel |
| `kind` | text | ja | `original` oder `working` (Arbeitskopie) |
| `source_asset_id` | uuid | nein | bei `working`: Verweis auf das Original; `ON DELETE SET NULL`, weil bei gefundenen Videos das Original nach der Arbeitskopie gelöscht wird (Spec 0006a) |
| `storage_key` | text | ja | Pfad im Medienspeicher, eindeutig |
| `content_type` | text | ja | zum Beispiel `video/mp4` |
| `size_bytes` | bigint | ja | |
| `sha256` | text | ja | Prüfsumme der Datei |
| `duration_s` | float8 | nein | aus ffprobe |
| `fps_num`, `fps_den` | int | nein | Bildrate als Bruch (zum Beispiel 30000/1001) |
| `width`, `height` | int | nein | |
| `created_at` | timestamptz | ja | Postgres `now()` |

## Arbeitskopie (Vertrag)

- Nach dem Upload liest `ffprobe` die Daten des Originals. Ein Auftrag `media.normalize` erzeugt die Arbeitskopie: H.264 (Hardwarekodierer auf dem Mac), AAC, MP4, `-fps_mode cfr` mit der Ursprungsrate, `-avoid_negative_ts make_zero`, `-movflags +faststart`. Meldet ffprobe Halbbilder (Feldreihenfolge nicht `progressive`), entflechtet `bwdif` sie zu Vollbildern mit der Bildrate der Vollbilder; Drehangaben des Originals werden angewendet, sodass die Arbeitskopie aufrecht ist und keine Drehangabe mehr trägt (ergänzt am 30.10.2026, Spec 0004).
- Ausgeliefert und analysiert wird nur die Arbeitskopie. Der Worker prüft beim Dekodieren mit ffprobe, dass die Bildrate konstant ist, und bricht sonst mit `non_constant_frame_rate` ab.
- Zeit im Worker: `t_video_s = bildindex × fps_den / fps_num`.

## Warteschlange in Postgres (Vertrag)

- Tabelle `job`: `id` (UUIDv7), `kind` (Text), `payload` (jsonb, enthält `request_id`), `dedupe_key` (Text, optional), `priority` (smallint, Standard 0; ergänzt am 30.10.2026, Spec 0006: Prüfläufe minus 5, Korpusläufe minus 10), `status` (`queued`, `running`, `succeeded`, `failed`, `cancelled`), `attempts`, `max_attempts` (Standard 3), `run_after`, `locked_by`, `locked_at`, `heartbeat_at`, `progress` (0 bis 1), `last_error`, `created_at`, `updated_at`. Alle Zeiten aus Postgres `now()`.
- Dubletten: eindeutiger Teilindex auf `dedupe_key` für `status IN ('queued', 'running')`; dieselbe Analyse lässt sich nicht doppelt einreihen.
- Abholen in einer Transaktion: `SELECT … FOR UPDATE SKIP LOCKED` auf den Auftrag mit `run_after <= now()` und der höchsten `priority`, bei Gleichstand den ältesten, sofort `running`. Funktioniert über Neons Pooler, weil Sperren und Ändern in derselben Transaktion liegen.
- Aufräumen: Jeder Worker setzt vor jeder Abfrage verwaiste Aufträge zurück (`status = 'running'` und `heartbeat_at < now() - 60 s`): zurück auf `queued` mit `attempts + 1`, oder `failed`, wenn `max_attempts` erreicht ist. Ausnahme (Spec 0008): ein neu gestarteter Worker übernimmt einen laufenden Auftrag mit seiner eigenen Kennung `locked_by` sofort.
- Wiederholung nach Fehler: `run_after = now() + 30 s × 2^attempts`.
- Herzschlag alle 10 Sekunden; er liefert den aktuellen Status zurück. Steht er auf `cancelled`, bricht der Worker den Auftrag ab.
- Abfragetakt: 1 Sekunde, solange Arbeit da ist; ohne Arbeit verdoppelt bis höchstens 60 Sekunden. Solange ein Worker läuft, bleibt Neon wach; lokal startest du den Worker nur bei Bedarf.
- Aufträge sind idempotent: ein erneuter Lauf erzeugt dasselbe Ergebnis und keine Dubletten.
- Die Schnittstelle `JobQueue` (einreihen, abholen, Herzschlag, abschließen, fehlschlagen, abbrechen) ist die einzige Stelle, die die Speicherart kennt. Redis ersetzt später nur die Umsetzung.

## Neon Verbindungen und Migrationen (Vertrag)

- Laufende App: `DATABASE_URL` (gepoolt), Pool `api` 10 Verbindungen, `worker` 2 je Prozess. Migrationen und Wartung: `DATABASE_URL_DIRECT`.
- Keine Sitzungseinstellungen (`SET`), keine `LISTEN/NOTIFY` und kein SQL `PREPARE` über die gepoolte Verbindung. Lehnt sqlx den Parameter `channel_binding=require` ab, wird er aus der Adresse entfernt.
- Migrationen liegen in `db/migrations`. Sie laufen nie beim Start von `api`, sondern über `api migrate` (direkte Verbindung); auf Railway als Schritt vor dem Deploy.
- Beim Start vergleichen `api` und `worker` die angewendeten Migrationen mit den eingebauten und starten nicht, wenn die Datenbank älter ist.
- Tests: Neon Zweig `test` (einmal angelegt, vor jedem CI Lauf zurückgesetzt), Adresse in `DATABASE_URL_TEST`. Datenbanktests laufen in einer gemeinsamen Datenbank, jeder Test in einer eigenen, am Ende zurückgerollten Transaktion; keine Datenbank pro Test.
- CI prüft `cargo sqlx prepare --check` und `cargo run -p contracts -- --check`.

## Was das Grundgerüst mindestens kann (Bedingungen, keine Bauschritte)

- Planungsordner mit `.gitignore`, danach die drei Repositories; die Schlüssel sind aus der Planungs `.env.local` verteilt und diese ist gelöscht.
- `api` beantwortet `GET /health` im festgelegten Format, `worker` startet und meldet sich, `web` zeigt eine Seite (Schutz durch die Anmeldung folgt mit dem Zugang).
- `api` und `worker` verweigern den Start bei ffmpeg unter Version 7 und bei veralteter Datenbank. Der Datenworker braucht kein ffmpeg, prüft aber `pdftotext` (Poppler ab Version 24), sobald ein PDF Anschluss aktiv ist (Spec 0003).
- `cargo build`, `cargo clippy` und `pnpm build` laufen ohne Fehler; `uv sync --locked` richtet `ml/` ein.
- `api migrate` legt `job` und `media_asset` an; `contracts/openapi.json` wird erzeugt, und `web/` erzeugt daraus seine Typen.

## Kurze Begründung

Ein Monolith ist für eine Person mit KI am schnellsten zu bauen und zu betreiben; nur die Videoanalyse hat ein anderes Lastprofil und läuft deshalb in eigenen Prozessen. Die Arbeitskopie macht die Zeitbasis eindeutig, weil Handyvideos oft variable Bildraten und für Browser ungeeignete Formate haben. Ausführlich in [rationale.md](rationale.md).

## Follow-up

- [ ] Beim Grundgerüst prüfen, dass sqlx über Neons gepoolte Adresse funktioniert (vorbereitete Anweisungen auf Protokollebene); falls nicht, Anweisungscache für die gepoolte Verbindung abschalten.
- [ ] Namen der `ort` Funktionen für CoreML und CUDA in der Dokumentation von `ort` prüfen und festhalten.
- [ ] Railway Region und Dienstaufteilung festlegen, sobald jemand außer dir zugreifen muss; spätestens für Slice 7 (Livebetrieb, Spec 0008) mit Medienspeicher auf R2.
