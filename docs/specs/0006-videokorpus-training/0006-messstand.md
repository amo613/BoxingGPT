# 0006c. Messstand und Messlatten

## Summary

Der Messstand misst jede neue Version eines Bildmodells automatisch an festen Prüfmengen: an der Kontrollmenge, an veröffentlichten Schlagzahlen und an Knockdowns mit bekanntem auslösendem Schlag. Gemessen wird immer die echte Rust Kette mit der neuen Version, nicht nur das Modell in Python. Jeder Bericht prüft die Messlatten (festgelegte Zielwerte) und vergleicht mit der aktiven Version. Eine Version, die schlechter ist als die aktive, wird nicht aktiv; eine gerissene Messlatte blockiert nichts, sie zeigt nur, dass der nächste Schritt noch nicht erreicht ist.

## Requirements

**User stories**:
- Als Entwickler will ich für jede neue Modellversion ohne Handarbeit einen Bericht mit allen Messlatten.
- Als Projektinhaber will ich sehen, ob unsere Schlagzahlen nah an veröffentlichten Zahlen liegen und ob die Wucht Knockdowns erkennt.
- Als Betreiber will ich sicher sein, dass keine schlechtere Version aktiv wird.

**Acceptance criteria**:
- **AC-1**: Prüfmengen sind eingefrorene, versionierte Dateien `ml/eval_sets/<name>/v<n>.json` (DVC), gespiegelt in `eval_set`: `control_v1` (die 20 Kontrollrunden aus dem Teilspec Markieren), `reference_v1` (zugeordnete Videos ohne `suspect`, mit `corners_confirmed` und veröffentlichten Schlagzahlen je Runde oder je Kampf; höchstens 300 Kämpfe, geschichtet nach Ebene und Kameraart; ihre Events werden beim Einfrieren reserviert), `knockdown_v1` (Knockdowns aus dem Teilspec Markieren, AC-14, mit `kd_cause`) und `knockdown_tune_v1` (die andere Hälfte, an der die Gewichte von `impact_formula_v1` eingestellt werden). Eine eingefrorene Version ändert sich nie; neue Mitglieder ergeben eine neue Version. Ist ein Mitglied später nicht mehr lauffähig (Video gelöscht), wird es im Prüflauf als `unavailable` ausgelassen und im Bericht gezählt; fehlen mehr als 10 %, sind die Messlatten dieser Prüfmenge `insufficient`. Kein reserviertes Event darf in einem Trainingsdatensatz liegen; `uv run dataset build` bricht sonst mit `eval_leak` ab (Sammelspec).
- **AC-2**: `publish_model.py` startet am Ende `uv run eval --model <name> --version <v>` (außer mit `--no-eval`). Der Lauf ruft `api eval analyze --models <name>=<v> --sets <liste>` auf; dieser legt je Video der Prüfmengen einen Analyselauf mit `mode = eval` an, in dem die neue Version die aktive ersetzt und alle anderen Modelle aus `models.toml` gelten, nutzt den Zwischenspeicher (nur die betroffene Stufe und alle späteren rechnen neu) und wartet. Für denselben Satz Videos legt er zugleich Vergleichsläufe mit den aktiven Versionen an (meist ganz aus dem Zwischenspeicher); beide nutzen den Stand von `models.toml` beim Start des Befehls, der im Bericht steht. Prüfläufe umfassen immer das ganze Video (bei Abendaufnahmen das Fenster des Kampfes), laufen mit `priority` minus 5 und übernehmen die Eckenbestätigung über `corner_override` (Spec 0004a). `api eval export --runs <ids>` schreibt die Ereignisse und Runden je Lauf (aus `events.json` und `rounds.json`, Sammelspec) nach `ML_DATA_ROOT/eval_runs/<run_id>.json`. Läufe mit `mode = eval` schreiben nichts in `bout_event` oder `round_segment`, werden nie aktuell, ändern keine Statistik und lösen keine Prognose aus. Scheitert der Lauf eines Mitglieds, wird es ausgelassen und in `errors` genannt; scheitern mehr als 5 %, entsteht kein Bericht (`eval_incomplete`), und die Version kann nicht aktiv werden.
- **AC-3**: Die Messgrößen je Modellart folgen den Zielwerten aus Spec 0004 und werden auf den markierten Zeitfenstern (`reviewed_windows`) gerechnet: Schlagerkennung mit Präzision, Trefferquote und F1 (ein Treffer bei gleicher Gruppe und Hand innerhalb 0,2 s, jedem markierten Schlag höchstens ein erkannter, nach Zeitabstand zugeordnet), Hand richtig, Technik Makro F1 (über Techniken mit mindestens 10 markierten Schlägen; seltenere einzeln mit Anzahl), Ziel richtig, Ergebnis mit Fläche unter der Kurve für gelandet und Kalibrierfehler, Rundenzahl gegen `bout_result`, dazu die Abschnitts und Ereigniswerte aus Spec 0004, sobald deren Markierungen vorliegen. Jede Größe wird für die ganze Menge und getrennt nach Ebene, Kameraart, Bildrate und Höhe berichtet, jeweils mit Anzahl und 95 % Intervall aus einem Bootstrap über Runden.
- **AC-4**: Messlatte Schlagzahl: Für jede Kombination aus Kämpfer und Runde in `reference_v1` mit veröffentlichter Zahl je Runde wird unsere Zahl geworfener Schläge mit der veröffentlichten verglichen. Unsere Zahl ist `thrown_total`, `thrown_jab` und `thrown_power` nach Kennzahlen Version 2 (Spec 0002c, Spec 0004b AC-6: jeder Schlag zählt als geworfen, gleich welches Ergebnis) aus den Ereignissen des Prüflaufs; Ecke zu Kämpfer über `corner_map` des Prüflaufs und die aufgelöste Aufstellung. Endet der Prüflauf mit `needs_corner_confirmation = true`, wird das Video ausgelassen und gezählt. Runden werden nur nach Nummer verglichen, wenn die Zahl erkannter Runden der veröffentlichten Rundenzahl entspricht; sonst zählt für dieses Video nur die Summe je Kampf. Innerhalb heißt: Abstand höchstens 15 % der veröffentlichten Zahl; veröffentlichte Nullen werden ausgelassen. Bestanden, wenn mindestens 80 % innerhalb liegen; getrennt geprüft für gesamt, Jab und Power, wo der Anbieter sie nennt (bei CompuBox ist Power jeder Schlag, der kein Jab ist). Gibt es Zahlen mehrerer Anbieter, gilt die Reihenfolge in `gates.yaml` (`compubox`, `punchstat`, `jabbr`, `other`). Mindestens 50 Kämpferrunden; sonst wird auf Summen je Kampf geprüft (mindestens 20 Kämpferkämpfe), sonst `insufficient`. Der Bericht nennt, welche Ebene geprüft wurde.
- **AC-5**: Messlatte Wucht: Für jeden Knockdown in `knockdown_v1` wird der markierte auslösende Schlag einem erkannten Schlag zugeordnet (gleiche Gruppe und Hand innerhalb 0,2 s); er besteht, wenn dieser als gelandet gilt (Spec 0004b AC-6) und weniger als 5 % aller gelandeten Schläge des ganzen Kampfes eine strikt höhere Wucht ohne den Teil `stagger` haben (`context.impact_parts.no_stagger`, berechnet nach `impact_formula_v1`, Spec 0004b AC-7); gleiche Werte zählen also zu seinen Gunsten. Nicht erkannt oder nicht gelandet zählt als nicht bestanden. Bestanden ab 80 % bei mindestens 10 Knockdowns, sonst `insufficient`.
- **AC-6**: Alle Messlatten stehen in `ml/configs/gates.yaml` (eingecheckt): je Modell oder Kette die Messgröße, die Richtung (`higher_is_better`), die Grenze, die Prüfmenge, die Mindestzahl, ab welcher Modellversion sie gilt (`from_version`) und die Quelle (etwa „Spec 0004b AC-1“). Die Gewichte von `impact_formula_v1` stellt `uv run eval tune-impact --set knockdown_tune_v1` ein: er schlägt Werte für den Abschnitt der Wucht in `backend/config/analysis.toml` vor, die Übernahme ist ein Commit. Die Startwerte sind die aus Spec 0004 und Feature 15; eine geänderte Grenze ist ein Commit mit Begründung.
- **AC-7**: Der Bericht enthält alle Messgrößen je Prüfmenge und Gruppe, jede Messlatte mit Wert, 95 % Intervall, Grenze, Anzahl und Status (`passed`, `failed`, `insufficient`; entschieden nach dem Wert, das Intervall dient der Einordnung), `passed` (alle geltenden eigenen Messlatten des Modells bestanden; Messlatten der Kette stehen getrennt unter `chain_gates` und zählen nicht hinein), `gate_summary` (Zahl bestandener, gerissener und unzureichender Messlatten), die Werte der aktiven Version auf den Vergleichsläufen und `regressions`: jede Messgröße einer Messlatte (eigene und der Kette), die gegenüber der aktiven Version um mehr als 0,02 absolut in ihrer schlechten Richtung liegt und deren 95 % Intervall des Unterschieds die Null nicht enthält (gepaarter Bootstrap über Events, 2000 Ziehungen, fester Zufallswert, Grenzen bei 2,5 und 97,5 %). Gibt es keine aktive Version, sind `baseline_version` leer und `regressions` leer. Er wird als Datei und Messwerte im MLflow Lauf des Modells abgelegt und mit `api eval import-report <datei>` in `eval_report` geschrieben.
- **AC-8**: `api models activate <name> <version>` schreibt die Version in `backend/config/models.toml` nur, wenn ein Bericht dieser Version ohne `regressions` vorliegt; mit Rückschritt nur mit `--force --reason <text>`, festgehalten im Prüfpfad (`model.activate`). Gerissene Messlatten blockieren die Aktivierung nicht. Ohne Bericht: Abbruch mit `no_eval_report`.
- **AC-9**: `GET /api/v1/models` listet alle Modelle (Bildmodelle aus `models.toml` und `MODEL_DIR`, Prognosemodelle aus Spec 0005) mit Versionen, Datum, Datenversion, aktiv oder nicht und Messlattenstatus (`passed` und `gate_summary` des neuesten Berichts je Version); `GET /api/v1/models/{name}/reports` liefert für Bildmodelle die `eval_report` Zeilen (für Prognosemodelle `backtest_report`, Spec 0005e); `GET /api/v1/models/{name}/reports/{id}` liefert den ganzen Bericht samt Punkten für das Streudiagramm (unsere gegen veröffentlichte Zahl je Kämpferrunde) und Rängen der Knockdown Schläge. Ansicht 12.12 zeigt das wie in `design.md` beschrieben.
- **AC-10**: `api eval milestones` zeigt für die aktive Kette, welche Messlatten bestanden sind; Feature 15 ist erfüllt, wenn jede neue Modellversion automatisch einen Bericht mit geprüften Messlatten bekommt (AC-2, AC-7), unabhängig davon, ob sie bestanden sind.

## Decision

**Chosen option**: Messgrößen und Messlatten in der ML Werkbank (`boxinggpt_ml.eval`), gerechnet auf Ereignissen echter Rust Läufe mit `mode = eval`; Messlatten als eingecheckte Datei; Rückschritt gegen die aktive Version sperrt die Aktivierung, Messlatten markieren Meilensteine.

Kurze Begründung: Nur die echte Kette zeigt, was später in der Statistik steht (Schnitte, Wiederholungen, Ecken, Rundengrenzen); ein reiner Modellvergleich in Python würde Fehler der Kette verschweigen. Die Rechnung der Messgrößen in Python nutzt die üblichen Bibliotheken und landet direkt im MLflow Lauf, in dem das Modell entstand. Messlatten als Sperre wären am Anfang falsch, weil frühe Versionen sie absichtlich noch nicht erreichen; ein Rückschritt dagegen ist nie gewollt. Zweitbeste Wahl wäre ein Messstand ganz in Rust gewesen (wie der Prüfstand der Prognose in Spec 0005e); er bräuchte die Markierungen in der Datenbank und eigene Statistikroutinen ohne Gewinn.

## Feature design

### Ablauf

1. Training und Export in der Werkbank (Spec 0001b), `publish_model.py` legt die Version in `MODEL_DIR` ab.
2. `uv run eval`: Prüfmengen lesen, `api eval analyze`, warten, `api eval export`.
3. Messgrößen und Messlatten rechnen, Vergleich mit der aktiven Version (deren Läufe auf denselben Videos, aus dem Zwischenspeicher oder neu mit `mode = eval`).
4. Bericht in MLflow und `api eval import-report`.
5. Bei Bedarf `api models activate`, danach Worker neu starten (Spec 0001b).

### Prüfmengen einfrieren

`uv run eval freeze --set <name>` erzeugt die nächste Version aus dem aktuellen Stand: `control` aus den Kontrollrunden mit Status `reviewed`; `reference` aus `api ml export-corpus` (Bedingungen aus AC-1); `knockdown` und `knockdown_tune` aus allen Knockdowns mit markiertem auslösendem Schlag (Teilspec Markieren, AC-14), nach Event zufällig im Verhältnis 1 zu 1 aufgeteilt (fester Zufallswert), ein Event nie in beiden. Die erste Version friert erst ein, wenn jede Hälfte mindestens 10 Knockdowns hat. Die Datei nennt Videos, Runden, `media_sha256`, die Markierversion und die Events; `api ml sync-eval-sets` spiegelt sie nach `eval_set`.

### Datenmodell (Tabellen dieses Teilspecs)

`eval_set`: `name`, `version`, `members` (jsonb: `bout_video_id`, Runden, `media_sha256`, `event_id`), `label_version`, `n_videos`, `n_rounds`, `frozen_at`; Primärschlüssel (`name`, `version`).

`eval_report`: `id`, `model_name`, `model_version`, `model_versions` (jsonb, alle Modelle der Kette in diesem Lauf), `pipeline_version`, `eval_sets` (jsonb, Name und Version), `analysis_run_ids` (uuid[]), `metrics` (jsonb je Prüfmenge und Gruppe), `gates` (jsonb je eigener Messlatte: Wert, `ci_low`, `ci_high`, Grenze, Anzahl, Status, Quelle), `chain_gates` (jsonb, gleiche Felder), `gate_summary` (jsonb), `passed` (bool), `baseline_version` (aktive Version zum Zeitpunkt, leer ohne aktive), `baseline_run_ids` (uuid[]), `baseline_metrics` (jsonb), `regressions` (jsonb), `n_unavailable`, `errors` (jsonb), `mlflow_run_id`, `created_at`; Index (`model_name`, `model_version`).

Änderung an Spec 0002 und 0004 (Sammelspec): `analysis_run.mode` erlaubt `eval` mit Check gegen `is_current` und `pinned`; die Stufe `write` schreibt bei `eval` nur Dateien, keine Zeilen.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/models` | GET | | Modelle mit Versionen, aktiv, Datum, Datenversion, Messlattenstatus | angemeldet | |
| `/api/v1/models/{name}/reports` | GET | `version`, `cursor`, `limit` | Berichte mit Messlatten | angemeldet | 404 |
| `/api/v1/models/{name}/reports/{id}` | GET | | ganzer Bericht, Streupunkte, Knockdown Ränge, Vergleich | angemeldet | 404 |
| `/api/v1/eval-sets` | GET | | Prüfmengen mit Version und Größe | angemeldet | |

**Befehle**

| Befehl | Zweck |
|---|---|
| `api eval analyze --models <name>=<v>[,…] --sets <liste> [--wait]` | Läufe mit `mode = eval` anlegen |
| `api eval export --runs <ids> --out <ordner>` | Ereignisse und Runden je Lauf als JSON |
| `api eval import-report <datei>` | Bericht speichern |
| `api eval milestones` | bestandene Messlatten der aktiven Kette |
| `api models activate <name> <version> [--force --reason <text>]` | Version aktivieren |
| `api ml sync-eval-sets` | Prüfmengen spiegeln |
| `uv run eval --model <name> --version <v> [--sets …]`, `uv run eval freeze --set <name>`, `uv run eval tune-impact --set knockdown_tune_v1` | in der Werkbank |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Prüflauf | Videos, Runden | `ml/eval_sets/<name>/v<n>.json` |
| Prüflauf | Modellversionen | Kandidat aus dem Befehl, alle anderen aus `models.toml` |
| Messgrößen | Wahrheit Schläge | `strikes_v2` Dateien der Markierversion aus der Prüfmenge |
| Messgrößen | Rundenzahl | `bout_result.end_round`, geplante Runden (Spec 0003) |
| Schlagzahl | veröffentlicht | `bout_punch_stat` (Spec 0003c) über `api ml export-corpus` |
| Schlagzahl | unsere | Ereignisse des Prüflaufs, Regeln der Kennzahlen Version 2 (Spec 0002c, 0004) |
| Schlagzahl | Ecke zu Kämpfer | `corner_map` des Laufs und aufgelöste Aufstellung |
| Wucht | auslösender Schlag | `kd_cause` in `strikes_v2` |
| Wucht | Rang | `impact_parts.no_stagger` aller gelandeten Schläge des Prüflaufs |
| Messlatten | Grenzen | `ml/configs/gates.yaml` |
| Vergleich | aktive Version | `backend/config/models.toml` zum Zeitpunkt des Prüflaufs |
| Bericht | MLflow Lauf | `mlflow_run_id` aus `model.json` der Version |

### Startwerte in `gates.yaml`

| Modell oder Kette | Messlatte | Grenze | Prüfmenge | ab Version | Quelle |
|---|---|---|---|---|---|
| `strike-spotter` | Erkennung F1 | ab 0,85 | `control` | 2 | Spec 0004b AC-1 |
| `strike-spotter` | Hand richtig | ab 0,90 | `control` | 2 | Spec 0004b AC-1 |
| `strike-spotter` | Technik Makro F1 | ab 0,75 | `control` | 2 | Spec 0004b AC-1 |
| `strike-spotter` | Ziel richtig | ab 0,85 | `control` | 2 | Spec 0004b AC-1 |
| `strike-outcome` | Fläche unter der Kurve gelandet | ab 0,80 | `control` | 1 | Spec 0004b AC-5 |
| `strike-outcome` | Kalibrierfehler | höchstens 0,05 | `control` | 1 | Spec 0004b AC-5 |
| Kette | Schlagzahl gesamt, Jab, Power innerhalb 15 % | ab 80 % | `reference` | | Feature 15, Spec 0004b AC-2 |
| Kette | Knockdown Schlag unter den 5 % wuchtigsten | ab 80 % | `knockdown` | | Feature 15, Spec 0004b AC-8 |
| `bout-state` | Rundenzahl richtig | ab 0,95 | `control` (ganze Kämpfe) | 1 | Spec 0004c AC-1 |

Weitere Messlatten aus Spec 0004 kommen dazu, sobald ihre Markierungen vorliegen. Eine Messlatte der Kette gilt für jeden Bericht; ihr Ergebnis hängt an allen Modellen des Laufs.

### Key invariants

- Ein Lauf mit `mode = eval` wird nie aktuell und fließt in keine Zahl außerhalb des Messstands.
- Eine eingefrorene Prüfmenge ändert sich nie.
- Keine Version wird ohne Bericht aktiv; eine Version mit Rückschritt nur mit Grund im Prüfpfad.

### Security model

Lesen für angemeldete Nutzer; Prüfläufe und Aktivierung nur über Befehle.

### Configuration required

- `ml/configs/gates.yaml`: Messlatten (eingecheckt)
- `ML_DATA_ROOT/eval_runs/`: Ereignisse der Prüfläufe (nicht in DVC, neu erzeugbar)

### Critical test scenarios

- Neue Version von `strike-spotter`: Bericht entsteht ohne Handgriff nach `publish_model.py`, nur `strikes` und spätere Stufen rechnen neu, verifies **AC-2**, **AC-7**.
- Lauf mit `mode = eval` erscheint weder in `stats` noch als aktueller Lauf, verifies **AC-2**.
- Trainingsdatensatz mit einem Event aus `control_v1`: Abbruch `eval_leak`, verifies **AC-1**.
- Schlagzahl: 60 Kämpferrunden, 50 innerhalb 15 %: 83 %, bestanden; 30 Kämpferrunden: Prüfung auf Summen je Kampf, verifies **AC-4**.
- Wucht: 10 Knockdowns, 7 bestanden: gerissen, Aktivierung trotzdem möglich, verifies **AC-5**, **AC-8**.
- Rückschritt: F1 fällt um 0,04 mit Intervall ohne Null: Aktivierung ohne `--force` abgelehnt, verifies **AC-7**, **AC-8**.
- 12.12 zeigt Streudiagramm, Anteil innerhalb 15 %, Knockdown Ränge und Vergleich, verifies **AC-9**.
- Erste Version eines Modells ohne aktive Version: Bericht ohne Vergleich, `regressions` leer, Aktivierung möglich, verifies **AC-7**, **AC-8**.
- 8 % der Prüfläufe scheitern: kein Bericht, `eval_incomplete`, Aktivierung abgelehnt, verifies **AC-2**.
- Video mit 11 erkannten statt 12 veröffentlichten Runden: nur Summe je Kampf verglichen, verifies **AC-4**.
- Gleich hohe Wucht wie der Knockdown Schlag bei mehreren Schlägen: zählt zu seinen Gunsten, verifies **AC-5**.

## Build plan

Slice 3:
1. Migration `eval_set`, `eval_report`, `analysis_run.mode` mit `eval` und Ausschluss in allen Lesewegen; `api eval analyze`, `api eval export`, satisfies **AC-2**
2. `boxinggpt_ml.eval` mit Messgrößen der Schlagerkennung auf `control_v1`, `gates.yaml`, Bericht in MLflow, `api eval import-report`, Aufruf aus `publish_model.py`, satisfies **AC-2**, **AC-3**, **AC-6**, **AC-7**, **AC-10**
3. `eval freeze` für alle vier Prüfmengen, Leckprüfung in `dataset build`, `api ml sync-eval-sets`, satisfies **AC-1**
4. Messlatte Schlagzahl auf `reference_v1` mit Rundenabgleich und Anbieterreihenfolge, `eval tune-impact` auf `knockdown_tune_v1`, Messlatte Wucht auf `knockdown_v1`, satisfies **AC-4**, **AC-5**, **AC-6**
5. Vergleich mit der aktiven Version, `regressions`, `api models activate` mit Sperre, satisfies **AC-7**, **AC-8**
6. Endpunkte und Ansicht 12.12 (Liste, Detail, Streudiagramm, Ränge, Vergleich), `api eval milestones`, satisfies **AC-9**, **AC-10**
