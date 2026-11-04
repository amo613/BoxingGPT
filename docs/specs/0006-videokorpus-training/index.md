# 0006. Videokorpus und Training: Videosuche, KI gestütztes Markieren, Messstand

**Date**: 2026-10-30
**Status**: Proposed

## Summary

Dieses Spec legt fest, wie BoxingGPT zu Trainingsdaten kommt und wie jede Modellversion gemessen wird. Das System sucht selbst öffentliche Videos zu den Kämpfen in der Datenbank, ordnet sie sicher zu und lädt sie in einen Korpus (die Sammlung aller Trainingsvideos). Claude markiert die Schläge darin nach einem Leitfaden und sagt bei jedem Merkmal, ob er sicher ist; du prüfst in Label Studio nur die unsicheren Stellen und eine verdeckte Stichprobe der sicheren. Ein fester Messstand misst jede neue Version der Bildmodelle an Kontrollrunden, veröffentlichten Schlagzahlen und Knockdowns, prüft die Messlatten und lässt keine schlechtere Version aktiv werden.

## Structure

Ein Sammelspec für drei Scope Features (Spec F im Scope). Jedes Teilspec ist für sich baubar.

| Teilspec | Feature im Scope | Inhalt |
|---|---|---|
| [0006-videosuche.md](0006-videosuche.md) | 12 Videosuche und Zuordnung | Suche über `yt-dlp`, Kanäle und Links, Zuordnungswert, Qualitätsprüfung, Download des besten Treffers, Zuordnung, Nachprüfung, Herkunft nur intern, Korpusexport mit schwachen Markierungen |
| [0006-markieren.md](0006-markieren.md) | 14 KI gestütztes Markieren | Leitfaden, Format `strike_labels_v2`, Auswahl der Runden, Markierung durch Claude mit Sicherheit, Prüfung in Label Studio, Übereinstimmung je Merkmal, Ablauf bei Schwäche, Kontrollmenge, Startpaket |
| [0006-messstand.md](0006-messstand.md) | 15 Messstand und Messlatten | Prüfmengen, Prüfläufe der echten Kette, Messgrößen, Messlatten Schlagzahl und Wucht, Berichte, Sperre bei Rückschritt, Ansicht 12.12 |

**Reihenfolge beim Bauen**: Slice 2: Videosuche (der Korpus wächst, während Slice 3 vorbereitet wird). Slice 3: Markieren und Messstand zusammen; die Kontrollmenge aus dem Markieren ist die erste Prüfmenge des Messstands. Die Version 2 der Schlagmodelle (Spec 0004b, Slice 4) trainiert auf dem Startpaket und wird am Messstand gemessen.

## Gemeinsame Verträge (gelten für alle Teilspecs)

**Herkunft nur intern**: Link, Plattform, Kanal, Hochlader und Rechteinhaber eines Videos stehen nur in `video_item` und in den Befehlen `api video …`. Keine API Antwort, keine Ansicht, kein Export und kein Prüfclip nennt sie; Vorschaubilder und Bilderbögen kommen aus unserem Speicher. Diese Regel folgt der Entscheidung aus Spec 0003.

**Training und Prüfung getrennt nach Event**: Die Events der Prüfmengen werden zuerst reserviert (`ml/eval_sets/reserved_events.json`, geschrieben von `labels select --set control` und `--set knockdown`, Teilspec Markieren); Events der 20 Startrunden aus Spec 0004a sind davon ausgeschlossen, weil sie schon im Training waren. Ein reserviertes Event liegt nie in einem Trainingsdatensatz. `uv run dataset build` prüft jede Quelle (Markierungen aller Sätze, `seed_v1`, schwache Markierungen aus dem Korpusexport) gegen alle reservierten Events und zusätzlich über `bout_id` und `media_sha256`, und bricht sonst mit `eval_leak` ab. Je Kampf nimmt das Training höchstens ein `bout_video` (das Hauptvideo, sonst das mit dem höchsten Wert), damit zwei Uploads desselben Kampfes nicht doppelt zählen. Innerhalb des Trainings wird nach Event in Training und Validierung geteilt (alle Kämpfe eines Abends auf derselben Seite), damit dieselbe Halle, Kamera und Übertragung nicht auf beiden Seiten liegt.

**Jugend**: Jugendkämpfe dürfen in Korpus, Markierung, Training und Prüfmengen. Sie tragen `youth` (Altersstatus `minor` eines Teilnehmers oder Regelwerk `u19`, `u17`, `u15`, Spec 0003), damit jede Auswertung sie getrennt zeigen kann.

**Trainingsdaten aus der echten Kette**: `api ml export-features --bout-videos <ids> --stages shots,detect,track,pose,segments,groups,audio --out $ML_DATA_ROOT/features` sucht je Video den aktuellen Lauf, liest je Stufe `analysis_run.stages.<stufe>.cache_key` (Spec 0004) und kopiert den Ordner `MEDIA_ROOT/analysis/<cache_key>/` samt `manifest.json` nach `features/<media_sha256>/<stufe>/<cache_key>/`; die Runden (Stufe `rounds` hat keinen Zwischenspeicher) kommen als `rounds.json` aus `round_segment` des Laufs dazu. Die Suche nach den Dateien einer Stufe steckt in einer einzigen Funktion `vision::pipeline::stage_dir(run, stage)`, die auch der Messstand nutzt. Fehlt ein Eintrag (aufgeräumt), meldet der Befehl `cache_missing` und reiht keinen neuen Lauf ein. `uv run dataset build --model <name> --labels <set>@<version>` baut daraus die Datensatzliste mit Teilung, Gewichten (Teilspec Markieren) und Leckprüfung und versioniert Liste und genutzte Merkmalsdateien mit DVC. So bleibt jedes Training reproduzierbar, auch wenn `media.gc` den Zwischenspeicher aufräumt. Fehlen für eine Markierung die Merkmalsdateien (etwa nach dem Löschen eines Videos), lässt `dataset build` sie aus, warnt und zählt sie im Bericht. Videos selbst kommen nie in DVC (Spec 0001b).

**Schwache Markierungen**: Ergebnis, Methode, Abbruchrunde und Abbruchzeit, Niederschläge und veröffentlichte Schlagzahlen jedes zugeordneten Videos stehen im Korpusexport (`api ml export-corpus`) und dienen dem Training (etwa Runden und Knockdowns) und dem Messstand.

**Worker und Aufträge**: Neue Rolle `worker --role corpus` (prüft beim Start `yt-dlp`, Deno und ffmpeg, löscht Dateien in `MEDIA_ROOT/incoming/`, die älter als 24 Stunden sind) für `video.schedule` (alle 15 Minuten, `dedupe_key = video.schedule`, also nie doppelt), `video.search` (`dedupe_key = video.search:<ziel>`), `video.channel_scan`, `video.download` (einer gleichzeitig, `dedupe_key = video.download:<bout_id oder event_id>`) und `video.link`. Verkettung: `video.download` legt am Ende das Original als `media_asset` an und reiht `media.normalize` ein wie ein Upload (Spec 0001); ist die Arbeitskopie fertig und gehört das Medium zu einem `video_item`, reiht `media.normalize` `video.link` ein. Ein abgebrochener Download löscht seine Teildatei; Wiederholung nach der Regel der Warteschlange (Spec 0001, höchstens 3 Versuche). `media.normalize`, `analysis.run` (auch mit `mode = eval`) und `recording.split` laufen wie bisher im Analyseworker. Damit Korpus und Messstand eigene Läufe nicht verdrängen, bekommt `job` ein Feld `priority` (Änderung an Spec 0001): Aufträge von Nutzern und Befehlen 0, Prüfläufe minus 5, Korpusläufe minus 10; abgeholt wird nach `priority` absteigend, dann nach Alter. Ein laufender Auftrag wird nicht unterbrochen. Der Auftrag `media.deleted` (Spec 0002) räumt zusätzlich die Dateien dieses Specs auf.

**Ablage**

| Ort | Inhalt |
|---|---|
| `MEDIA_ROOT/incoming/` | laufende Downloads, nach der Arbeitskopie gelöscht |
| `MEDIA_ROOT/corpus/<video_item_id>/` | `thumb.jpg`, `sheet.jpg` (Bilderbogen) |
| `ML_DATA_ROOT/features/` | Merkmalsdateien für das Training (in DVC) |
| `ML_DATA_ROOT/review_clips/` | Prüfclips für Label Studio (neu erzeugbar) |
| `ML_DATA_ROOT/eval_runs/` | Ereignisse der Prüfläufe (neu erzeugbar) |
| `ML_DATA_ROOT/label-studio/` | Daten von Label Studio |
| `ml/data/labels/`, `ml/eval_sets/` | Markierungen und Prüfmengen (in DVC) |

**Befehle für Claude**: `api video …` (Teilspec Videosuche), `api ml export-corpus`, `api ml export-features`, `api ml sync-labels`, `api ml sync-eval-sets`, `api eval …`, `api models activate` (Teilspec Messstand); in der Werkbank `uv run labels …`, `uv run review …`, `uv run dataset build`, `uv run eval …`.

**Wem welche Tabelle gehört (Ergänzung zu Spec 0002)**

| Spec | Tabellen |
|---|---|
| F (dieses Spec) | `video_item`, `video_match`, `video_search_state`, `video_channel`, `label_round`, `label_agreement_report`, `eval_set`, `eval_report` |

Spec F schreibt `bout_video`, `event_recording`, `media_asset` und `analysis_run` nur über die Funktionen von Spec B und Spec D.

**Änderungen an anderen Specs**

- **Spec 0001**: `worker --role corpus` in der Tabelle der Programme; neues Crate `corpus` (Suche, Abgleich, Download, genutzt von `api video …` und dem Korpusworker); `job.priority` (smallint, Standard 0) und Abholen nach `priority` absteigend, dann `created_at`; `media_asset.source_asset_id` mit `ON DELETE SET NULL`, weil bei gefundenen Videos nach der Arbeitskopie Zeile und Datei des Originals gelöscht werden; `ml/src/boxinggpt_ml/eval/` ist der Messstand dieses Specs; `publish_model.py` startet am Ende `uv run eval`.
- **Spec 0002**: `analysis_run.mode` erlaubt `eval`; Check `mode <> 'eval' OR (is_current = false AND pinned = false)`; mehrere Läufe mit `eval` je Video sind erlaubt; die Modellversionen eines Prüflaufs stehen wie immer in `analysis_run.model_versions`. Prüfläufe schreiben keine Zeilen in `bout_event` und `round_segment` (siehe Spec 0004 unten), deshalb muss kein Leseweg sie filtern. Prüfpfadaktionen `video.link`, `video.reject`, `video.precision_check`, `model.activate`; `bout_video.linked_by = video_search` gibt es schon.
- **Spec 0004**: Die Stufe `write` schreibt bei `mode = eval` nichts in die Datenbank, sondern `events.json` und `rounds.json` (gleiche Felder wie `bout_event` und `round_segment`, Ecken aus `corner_map`) in den Ordner des Laufs und nennt sie in `analysis_run.artifacts`; alle anderen Stufen laufen unverändert. „Kontrollmenge (Spec F)“ heißt `control_v1`; die Zielwerte der Teilspecs stehen als Startwerte in `ml/configs/gates.yaml`; die Gewichte von `impact_formula_v1` werden auf `knockdown_tune_v1` eingestellt (Teilspec Messstand); `strike_labels_v1` wird mit `uv run labels convert-v1` zu `strike_labels_v2`; die übrigen Markierarten nutzen die gemeinsame Ablage (Teilspec Markieren, AC-13).
- **Spec 0005**: `GET /api/v1/models` und `GET /api/v1/models/{name}/reports` liefern Bild und Prognosemodelle gemeinsam; Prognosemodelle behalten `backtest_report`.
- **design.md**: 12.9 ohne Kanal, Rechteinhaber und „Herkunft ansehen“, dafür Wert, Art, Status, `youth`, `suspect`, Speicher und Pausen; 12.11 mit offenen Prüfaufgaben und Status je Merkmal; 12.12 unverändert.
- **Konzept**: Abschnitt 17, Punkte 5 (Markierwerkzeug: Label Studio, Claude zuerst, du prüfst Unsicheres) und 6 (Messlatten: Startwerte in `gates.yaml`) entschieden; Abschnitt 9.2 entsprechend.
- **Scope**: Feature 14 „Done when“ an die Prüfung durch dich angepasst (Claude markiert, du prüfst unsichere Stellen und eine Stichprobe).

## Decision

**Chosen option**: Option 1 aus [rationale.md](rationale.md): automatische Videosuche mit `yt-dlp` und regelbasiertem Zuordnungswert, Markierung durch Claude mit Sicherheit je Merkmal und Prüfung des Unsicheren durch dich in Label Studio, Messstand in der ML Werkbank auf Läufen der echten Rust Kette mit Messlatten als Meilensteinen und Sperre bei Rückschritt.

**Implementation skills**: `yt-dlp` (`lwmxiaobei/yt-dlp-skill`, `~/.claude/skills/yt-dlp/`) · `data-labeling` (`seb1n/awesome-ai-agent-skills`, `~/.claude/skills/data-labeling/`) · `irr-report` (`smirik/psy-qm-skills`, `~/.claude/skills/irr-report/`) · `dvc-ml-workflow` (`daviddwlee84/agent-skills`, `~/.claude/skills/dvc-ml-workflow/`) · `ffmpeg` (`~/.claude/skills/ffmpeg/`) · `computer-vision-opencv` (`mindrally/skills`, `~/.claude/skills/computer-vision-opencv/`) · `uv` (`astral-sh/claude-code-plugins`, `~/.claude/skills/uv/`) · `polars` (`k-dense-ai/scientific-agent-skills`, `~/.claude/skills/polars/`) · `mlflow-docs` (`mlflow/skills`, `~/.claude/skills/mlflow-docs/`) · `probability-calibration` (`sports-data-hq/hockey-skills`, `~/.claude/skills/probability-calibration/`) · `rust-cli` (`full-stack-skills/rust-skills`, `~/.claude/skills/rust-cli/`) · `rust-concurrency` (`full-stack-skills/rust-skills`, `~/.claude/skills/rust-concurrency/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`)

## Build plan

Die Einzelschritte stehen in den Teilspecs; hier die Reihenfolge über alle drei.

Slice 2:
1. Videosuche Schritte 1 bis 7 ([0006-videosuche.md](0006-videosuche.md)): erst ein Kampf ganz durch (Suche, Wert, Download, Arbeitskopie, Zuordnung, Lauf), dann Prüfliste, Korpusworker, Events und Kanäle, Nachprüfung, Ansicht und Export.

Slice 3:
2. Markieren Schritte 1 bis 3 ([0006-markieren.md](0006-markieren.md)): Leitfaden, Format, eine Runde einmal durch Label Studio und zurück, Stand in 12.11.
3. Messstand Schritte 1 und 2 ([0006-messstand.md](0006-messstand.md)): Prüfläufe mit `mode = eval`, Messgrößen der Schlagerkennung, Bericht automatisch nach `publish_model.py`.
4. Markieren Schritt 4: Kontrollmenge markieren und prüfen; Messstand Schritt 3: Prüfmengen einfrieren und Leckprüfung.
5. Messstand Schritte 4 bis 6: Messlatten Schlagzahl und Wucht, Vergleich und Sperre, Ansicht 12.12.
6. Markieren Schritte 5 und 6: Startpaket von 300 Runden, Übereinstimmung, Ablauf bei Schwäche, übrige Markierarten.

## Consequences

**Positive**:
- Der Korpus wächst ohne Handarbeit mit der Datenbank; jedes Video bringt seine schwachen Markierungen mit.
- Deine Prüfzeit konzentriert sich dort, wo Claude unsicher ist, und die Qualität der sicheren Markierungen ist trotzdem gemessen.
- Jede Modellversion hat einen Bericht auf der echten Kette; keine schlechtere Version wird still aktiv.
- Training ist bis zu Markierversion, Merkmalsdateien und Prüfmenge reproduzierbar.

**Negative / tradeoffs**:
- `yt-dlp` muss oft aktualisiert werden, weil Plattformen sich ändern; eine Botprüfung pausiert die Suche für einen Tag, ohne Umgehung kann der Korpus zeitweise stillstehen.
- Die Prüfung mit Vorschlag ist nicht unabhängig; die gemessene Übereinstimmung ist eine obere Schätzung.
- Prüfläufe auf großen Prüfmengen kosten Rechenzeit auf dem Mac, vor allem bei neuen frühen Modellen (Personen, Haltung), die alle Stufen neu rechnen.
- Vier neue Tabellen nur für die Videosuche, dazu Label Studio als weiterer lokaler Dienst.
- Nur die Arbeitskopie gefundener Videos bleibt; eine bessere Arbeitskopie später braucht einen neuen Download, falls das Video noch online ist.

**Neutral**:
- Neue Werkbankbefehle (`labels`, `review`, `dataset`, `eval`) und Konfigurationsdateien (`labels.yaml`, `gates.yaml`, `corpus.toml`).
- Pseudo Markierungen (Modellwerte auf ungeprüften Videos als zusätzliche Trainingsdaten) sind vorbereitet, aber nicht Teil dieses Specs.

## Follow-up

- [ ] Neue Skills (`yt-dlp`, `data-labeling`, `irr-report`, `dvc-ml-workflow`) im Abschnitt `## Agent skills` eintragen (`/audit` oder `/sync`): `yt-dlp` im verschachtelten `AGENTS.md` von `crates/corpus`, die übrigen im `AGENTS.md` des ML Repositorys.
- [ ] Label Studio MCP Server (`HumanSignal/label-studio-mcp-server`) bei Bedarf später verbinden, falls Aufgaben oft von Hand im Chat gesteuert werden sollen.
- [ ] Pseudo Markierungen und weitere aktive Auswahl nach Slice 4 entscheiden, sobald `strike-spotter` Version 2 die Messlatten erreicht.
- [ ] Nach den ersten 500 Zuordnungen die Startgewichte von `match_rules_v1` an den Entscheidungen der Prüfliste nachjustieren.

## Rationale

Begründung und verworfene Optionen: siehe [rationale.md](rationale.md).
