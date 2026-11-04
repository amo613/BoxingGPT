# 0001. Fundament: Begründung

## Context

BoxingGPT ist zuerst ein Computer Vision und ML Produkt: Kampfvideos werden zu Ereignissen, Ereignisse zu Statistik, Statistik zu kalibrierten Prognosen, später live und mit Wettanbindung (Konzept, Abschnitte 4 bis 8). Gebaut wird von einer Person mit KI, ohne feste Deadline, lokal auf einem M5 Pro mit 48 GB, später in der Cloud.

Kräfte, die das Fundament bestimmen:
- **Rechenlast ist ungleich verteilt.** API und Oberfläche sind leicht, die Videoanalyse ist schwer und braucht GPU oder Neural Engine.
- **Sprachentscheidungen stehen fest** (Konzept 17): Backend und Pricing in Rust, Frontend in TypeScript, Python nur fürs Training. Modelle müssen also ohne Python laufen.
- **Live und Wetten kommen später**, aber das Fundament darf sie nicht verbauen: geringe Latenz, WebSockets, eine Warteschlange, die auf Redis wechseln kann.
- **Kosten**: Phase 0 und 1 sollen fast nichts kosten (lokal, kostenlose Stufen).
- **Optik ist ein Unterscheidungsmerkmal**: kein generischer KI Look; Vorbild ist das Design des TikTok Projekts.
- **Datenhoheit**: Daten in der EU (Neon Frankfurt), Videos zuerst lokal.

Ohne diese Entscheidungen würde jedes spätere Spec Werkzeuge erneut verhandeln, und die drei Repositories würden auseinanderlaufen.

## Options considered

### Option 1: Rust Monolith mit Analyseworkern, Next.js, Python nur fürs Training (gewählt)

Rust Backend (axum, sqlx, Postgres Warteschlange, ffmpeg Prozess, ONNX Runtime), Next.js Oberfläche, Training in Python mit Export nach ONNX.

**Pros**: eine schnelle, sichere Laufzeit für API und Analyse; keine Python Abhängigkeit in Produktion; Analyse skaliert getrennt; passt zur gesetzten Sprachentscheidung.
**Cons**: Rust ML Ökosystem dünner (`ort` nur Vorabversion); jede Modellidee braucht einen sauberen Export; drei Werkzeugketten.

### Option 2: Python Backend (FastAPI) mit Python Workern, Next.js Oberfläche (der Weg von Hooper)

Training und Inferenz in derselben Sprache, Backend in Python.

**Pros**: kürzester Weg von der Forschung zur Produktion, alle CV Bibliotheken direkt nutzbar.
**Cons**: widerspricht der gesetzten Sprachentscheidung; Python im Livepfad ist langsamer und schwerer zu betreiben; Pricing in Rust bräuchte einen zweiten Dienst.

### Option 3: TypeScript überall (Node Backend) plus eigener Python Inferenzdienst

Ein Node Backend wie im TikTok Projekt, Inferenz in einem separaten Python Dienst.

**Pros**: eine Sprache für Web und Backend, bekannte Werkzeuge.
**Cons**: zwei Laufzeiten im kritischen Pfad, Python bleibt in Produktion; Node für rechenintensive Videoarbeit ungeeignet; widerspricht der Rust Entscheidung.

### Option 4: Backend als Dienst (Supabase) plus Rust Worker

Datenbank, Anmeldung, Speicher und API von einem Anbieter, nur die Analyse selbst gebaut.

**Pros**: am wenigsten eigener Code für Standardteile.
**Cons**: Logik verteilt sich auf Datenbankfunktionen und Worker; starke Anbieterbindung; das Rust Backend für Pricing und Livefeed bräuchte man trotzdem.

## Rationale

Die Analyse ist das teuerste und zeitkritischste Stück, und sie wird später live laufen. Ein einziges Rust Binary für API und Worker, das Modelle direkt über ONNX Runtime ausführt, hält diesen Pfad kurz und ohne Python (Kraft: Sprachentscheidung und Livebetrieb). Der Monolith bleibt für eine Person beherrschbar; nur die Worker sind getrennt, weil ihr Lastprofil anders ist (Kraft: ungleiche Rechenlast). Eine Postgres Warteschlange statt eines Brokers spart Infrastruktur, solange der Durchsatz klein ist; die Schnittstelle erlaubt den späteren Wechsel zu Redis, den der Projektinhaber schon vorgesehen hat.

Neon statt lokalem Postgres folgt dem Wunsch des Projektinhabers und gibt Datenbankzweige für Tests; der Preis sind zwei Verbindungsadressen und Abfragen statt Benachrichtigungen in der Warteschlange. Clerk statt eines selbst betreibbaren OIDC Anbieters ist die Entscheidung des Projektinhabers; sie spart Einrichtungszeit, kostet später pro aktivem Nutzer. Das ist bewusst akzeptiert, und weil Rollen in der eigenen Datenbank liegen, bleibt ein Wechsel machbar.

Tailwind mit eigenen Komponenten statt einer Bibliothek ist die Antwort auf das Hauptrisiko beim Design: dass BoxingGPT wie jede andere KI App aussieht. Das Vorbild (Design Brief und Tokens des TikTok Projekts) zeigt, dass eine strenge, eigene Bildsprache mit wenigen Tokens trägt.

## Evidence

**Aktueller Stand der Werkzeuge** (Webprüfung am 28.10.2026)
- axum 0.8.9 (April 2026), sqlx 0.9.0 (Mai 2026), SeaORM 2.0.4 (September 2026), `object_store` 0.14.2 (September 2026): aktiv gepflegt.
- `ort` 2.0.0-rc.15 (Oktober 2026): keine stabile 2.x Version; exakte Version festhalten.
- apalis 1.0 nur als rc: Grund für die eigene Warteschlange.
- Next.js aktuell 16.4.3 auf npm.
- Neon Pooler: PgBouncer im Transaktionsmodus, keine Sitzungseinstellungen, kein `LISTEN/NOTIFY`, kein SQL `PREPARE`; vorbereitete Anweisungen auf Protokollebene ab PgBouncer 1.22; für Migrationen direkte Verbindung empfohlen.
- Nicht geprüft (Wissen mit Stand des Modells, beim Grundgerüst prüfen): actix-web, Diesel, ffmpeg Bindungen, TanStack Start, React Router 7, Tailwind 4 Details, Videoplayer Bibliotheken, Anmeldeanbieter und Preise, MLflow, DVC, uv Version, Sentry Rust SDK.

**Merkmale generisch wirkender KI Oberflächen** (Recherche am 28.10.2026, Quellen siehe References) sind in die Bannliste von design.md Abschnitt 2 eingeflossen, zusammen mit der Bannliste aus dem Design Brief des TikTok Projekts.

**Agent Skills** (Bestandsaufnahme der Projekte Anime-Style-Game und Gods-Eye-View-Prediction sowie Registersuche, 28.10.2026): global installiert, siehe `index.md`. Ohne passenden Skill: ONNX Runtime und `ort`, DVC, Pose Erkennung, Cloudflare R2 und Stream.

**Gegenprüfung durch ein zweites Modell** (28.10.2026, nur lesend): 35 Hinweise, 34 übernommen, 1 abgelehnt.
- Übernommen, unter anderem: Arbeitskopie mit konstanter Bildrate als einzige Zeitbasis; Medienadressen gelten `max(2 × Dauer, 1 h)` statt 10 Minuten (sonst bricht ein langes Video ab); genau ein Vertragsgenerator (utoipa) und eingecheckte erzeugte Typen mit Prüfung in jedem Repo; `ModelManifest` und `media_asset` als erste Verträge; genau definierte Toleranzen mit eigener CoreML Toleranz und Referenzwerten aus ONNX Runtime; Warteschlange mit Aufräumen, Dublettenschutz, Wiederholung mit Wartezeit, Abbruch über den Herzschlag und sparsamem Abfragetakt; Einladungsablauf über `/sign-up` mit Ticket; Mail und Name als Token Claims statt Clerk Aufruf; Fehler, Listen und Health Format; Migrationen nur über `api migrate`; Testzweig in Neon; Kontrast und Fokus an abgeschrägten Kanten; Tailwind Namensräume, Schriftachse, Breakpoints; Bildschritt im Player; Sprachrouting für spätere öffentliche Seiten; kein fremdes Kampfbild auf der Anmeldeseite.
- Abgelehnt: eine fertige Iconbibliothek statt eigener Icons. Die verbreiteten Iconsätze sind ein Erkennungszeichen generischer KI Apps, und die Oberfläche braucht nur etwa 20 Icons.

## References

**Project sources**
- [Konzept](../../concept/boxinggpt-konzept.md), Abschnitte 3, 5, 10, 13, 14, 17
- [Scope](../../scope/index.md), Spec A mit den Features 1, 5, 6, 7
- TikTok Projekt: `PLAN.md` Abschnitt 7 (Design Brief), `apps/web/app/tokens.css`, `apps/web/components/chart/liveline/` (Liveline, MIT)
- `.env.local` im Planungsordner (Neon Frankfurt gepoolt, Clerk Schlüssel vorhanden)

**Practices and standards**
- Monolith zuerst, Dienste erst bei nachgewiesenem Engpass
- Datenbankgestützte Warteschlange vor einem eigenen Broker
- Eine Quelle für Verträge, erzeugte Typen statt Handarbeit
- Kontrastwerte nach WCAG 2.2 (4,5 zu 1 für Text)

**Links** (in der Webprüfung abgerufen)
- [crates.io: axum](https://crates.io/api/v1/crates/axum)
- [crates.io: sqlx](https://crates.io/api/v1/crates/sqlx)
- [crates.io: sea-orm](https://crates.io/api/v1/crates/sea-orm)
- [crates.io: ort](https://crates.io/api/v1/crates/ort)
- [crates.io: object_store](https://crates.io/api/v1/crates/object_store)
- [npm: next (latest)](https://registry.npmjs.org/next/latest)
- [Neon: Connection pooling](https://neon.com/docs/connect/connection-pooling)
- [Liveline auf GitHub](https://github.com/benjitaylor/liveline)
- [Why your AI keeps building the same purple gradient website](https://prg.sh/ramblings/Why-Your-AI-Keeps-Building-the-Same-Purple-Gradient-Website)
- [Vibe coded websites look the same](https://codemyspec.com/blog/vibe-coded-websites-look-the-same)
- [Fix a generic AI landing page](https://superdesign.dev/blog/fix-generic-ai-landing-page)
- [How to make AI UI less generic](https://trends.daisyui.com/how-to-make-ai-ui-less-generic/)
