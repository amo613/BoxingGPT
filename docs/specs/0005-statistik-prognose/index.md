# 0005. Statistik und Prognose: Kennzahlen, Rating, Prognose vor dem Kampf, Rundenwertung, Prüfstand

**Date**: 2026-10-30
**Status**: Proposed

## Summary

Dieses Spec legt fest, wie BoxingGPT aus Kampfdaten Zahlen und Vorhersagen macht. Es gibt Kennzahlen je Runde, Kampf und Karriere mit fester Version, ein Rating je Kämpfer als Zahl um 1500 mit Spanne (getrennt für Amateure und Profis), eine Prognose vor jedem Kampf für Sieger, Methode und Runde aus einer gemeinsamen Verteilung, eine eigene Rundenwertung wie von Punktrichtern und einen Prüfstand, der jede Modellversion zeitlich sauber gegen einfache Vergleichsmodelle misst. Die Modelle lernen Zusammenhänge, nicht einzelne Kämpfer: Ein neuer Kämpfer bekommt sofort ein Rating und eine Prognose, ohne neues Training.

## Structure

Ein Sammelspec für sechs Scope Features (Spec E im Scope). Jedes Teilspec ist für sich baubar.

| Teilspec | Feature im Scope | Inhalt |
|---|---|---|
| [0005-rating.md](0005-rating.md) | 10 Erste Prognose vor dem Kampf, 23 Kämpferrating mit Unsicherheit | Elo mit Margenfaktor (Slice 1), Glicko 2 mit Unsicherheit, Inaktivität, Klassenwechsel und Übergang Amateur zu Profi (Slice 5), erste Siegwahrscheinlichkeit |
| [0005-prognose-vor-kampf.md](0005-prognose-vor-kampf.md) | 24 Prognosemodell vor dem Kampf | gemeinsame Verteilung aus Abbruch je Runde und Entscheidung (zuerst logistisch, LightGBM nur nach nachgewiesenem Gewinn), Märkte, Merkmale mit Stand, Gründe, Auffrischen und letzte Prognose vor Kampfbeginn |
| [0005-rundenwertung.md](0005-rundenwertung.md) | 25 Rundenwertung | Rundenmodell, simulierte Punktrichter, Punkte je Regelwerk, Vergleich mit offiziellen Zetteln |
| [0005-statistik-profile.md](0005-statistik-profile.md) | 22 Kampfstatistik und interne Profile | Kennzahlen je Kampf und Karriere, beste und schlechteste Runden, Leistung nach Rundennummer, Vergleich zur Gewichtsklasse |
| [0005-pruefstand.md](0005-pruefstand.md) | 27 Kalibrierung und Rückblicktests | zeitlich vorwärts laufende Rückblicktests, Messgrößen, Basismodelle, Berichte und Prüfung der Zielwerte |

**Reihenfolge beim Bauen**: Slice 1: Elo, erste Siegwahrscheinlichkeit für jeden Kampf, Prüfstand im Grundumfang. Slice 4: Statistik und Profile (sobald Treffer und Ring da sind). Slice 5: Glicko 2, Prognosemodell, Rundenwertung, voller Prüfstand.

## Gemeinsame Verträge (gelten für alle Teilspecs)

**Stand zum Kampfbeginn**: Jedes Merkmal eines Kampfes nutzt nur, was vor seinem Beginn feststand: Kämpfe mit früherem Datum (bei gleichem Tag die frühere Position auf der Karte), Ratings vor dem Kampf, Kennzahlen nur aus früheren analysierten Kämpfen. Beginn ist `event.start_at`, sonst 00:00 des Kampftags in der Zeitzone des Events (Spec 0002). Diese Regel gilt für Training, Rückblick und die gespeicherte Prognose gleich.

**Ebene**: Profi oder Amateur kommt aus dem Regelwerk des Kampfes (`ruleset.level`). Jeder Kämpfer hat je Ebene ein eigenes Rating.

**Daten**: Gelernt und bewertet wird auf allen abgeschlossenen Kämpfen mit aufgelöstem Ergebnis und zwei aufgelösten Kämpfern, Jugendkämpfe eingeschlossen. Ergebnisse nennen den Sieger als Kämpfer (Spec 0002), deshalb spielen unbestätigte Ecken für Ratings und Prognosen keine Rolle; Kennzahlen aus Videos fließen nur aus Kämpfen mit `corners_confirmed` ein.

**Merkmale an einer Stelle**: Alle Merkmale rechnet das Crate `prognosis` in Rust, für die Prognose und für den Export der Trainingsdaten (`api prognosis export`), damit Training und Betrieb dieselben Werte sehen. Jedes Merkmalsset hat eine Version (`feature_set_version`), die im Modell steht.

**Modelle**: Trainiert wird in der ML Werkbank (Spec 0001b). Version 1 der Prognose und die Rundenwertung sind kleine logistische Modelle im Format `logistic_json` (Koeffizienten, Temperatur), die das Crate `prognosis` direkt auswertet und deren Gründe sich exakt ablesen lassen; ein späteres LightGBM Modell läuft als ONNX über `ort` (Spec 0001). `ModelManifest` bekommt das Feld `format` (`onnx`, `logistic_json`) und `calibration` (Temperatur je Ausgang oder isotonische Tabelle). Jede Modellversion hat wie bisher Referenzwerte (`golden.npz`), die der Lader beim Start nachrechnet.

**Training je Prüffenster**: `uv run train --model <name> --until <datum>` in der ML Werkbank erzeugt je Quartal eine registrierte Version mit `train_until` und `calibrated_until` (6 Monate Kalibrierung danach) in `model.json`. Der Prüfstand trainiert nie selbst; er wählt je Fenster die neueste Version, deren `calibrated_until` vor dem Fenster liegt, und bricht ab, wenn es keine gibt.

**Wem welche Tabelle gehört (Ergänzung zu Spec 0002)**

| Spec | Tabellen |
|---|---|
| E (dieses Spec) | `rating_snapshot`, `fighter_rating`, `prediction`, `class_reference`, `backtest_report` |

Alle Tabellen von Spec E sind abgeleitet und lassen sich aus Spec B Daten neu berechnen; nur `prediction` ist zusätzlich ein Nachweis, was wann vorhergesagt wurde, und wird nie geändert.

**Aufträge** (im Datenworker `worker --role data`, Spec 0003): `rating.update` (neue Ergebnisse am Ende der Zeitachse), `rating.rebuild` (vollständige Neuberechnung, wenn sich ein älteres Ergebnis ändert, gebündelt höchstens alle 10 Minuten, und nachts), `prediction.recompute` (aus Spec 0002, je Kampf entdoppelt), `prediction.daily`, `prediction.close` (Teilspec Prognose), `class_reference.rebuild` (nachts), `backtest.run` (je neuer Modellversion und auf Befehl, nur Auswertung).

**Auslöser für neue Prognosen**: Ein neues oder geändertes Ergebnis, eine geänderte Aufstellung, ein neuer aktueller Analyselauf, eine Korrektur oder eine neue Modellversion reihen `prediction.recompute` für alle angesetzten Kämpfe der betroffenen Kämpfer ein; nach einer Ratingneuberechnung für alle angesetzten Kämpfe der nächsten 60 Tage; dazu täglich `prediction.daily` (Teilspec Prognose). `prediction.recompute` wartet auf die Sperre einer laufenden Ratingneuberechnung.

**Befehle für Claude** (Unterbefehle von `api`)

| Befehl | Zweck |
|---|---|
| `api prognosis export --set <name> --until <datum> --out <pfad>` | Trainingsdaten als Parquet mit Stand zum Kampfbeginn |
| `api prognosis rating-rebuild [--version <n>]` | Ratings neu berechnen |
| `api prognosis predict <bout_id>` | Prognose jetzt berechnen und speichern |
| `api prognosis backtest --model <name>@<version> [--from <datum>] [--to <datum>]` | Rückblicktest mit Bericht |

**Konfiguration**: keine Geheimnisse; alle Konstanten (Startwerte, Faktoren, Schwellen) in `backend/config/prognosis.toml`, eingecheckt.

**Änderungen an Spec 0002** (dort eingetragen, mit Datum 30.10.2026): Tabellen von Spec E in der Eigentümerliste; der Follow-up Punkt zu gespeicherten Karrierekennzahlen ist erledigt (nur `class_reference` wird gespeichert, alles andere beim Lesen); `GET /api/v1/fighters` bekommt `sort=rating` mit `level`.

**Änderungen an Spec 0001**: `ModelManifest` bekommt `format` und `calibration` (oben); der Modelllader prüft je Format die Prüfsumme und Referenzwerte wie bei ONNX.

## Decision

**Chosen option**: Option 1: Rating als Elo mit Margenfaktor im Durchstich, danach Glicko 2; Prognose als gemeinsame Verteilung aus einem diskreten Abbruchmodell je Runde und einem Entscheidungsmodell, zuerst als kleine logistische Modelle in Rust mit exakten Gründen, LightGBM als ONNX nur nach nachgewiesenem Gewinn; Rundenwertung als logistisches Modell mit Richterrauschen; zeitlich vorwärts laufender Prüfstand mit vorher trainierten Versionen je Quartal (Details in [rationale.md](rationale.md)).

**Implementation skills**: `xgboost-lightgbm` (`tondevrel/scientific-agent-skills`, `~/.claude/skills/xgboost-lightgbm/`) · `shap` (`k-dense-ai/scientific-agent-skills`, `~/.claude/skills/shap/`) · `scikit-survival` (`k-dense-ai/scientific-agent-skills`, `~/.claude/skills/scikit-survival/`) · `polars` (`k-dense-ai/scientific-agent-skills`, `~/.claude/skills/polars/`) · `probability-calibration`, `elo-engineering`, `backtesting` (`sports-data-hq/hockey-skills`, `~/.claude/skills/<name>/`) · `mlflow-docs` (`mlflow/skills`, `~/.claude/skills/mlflow-docs/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`)

## Consequences

**Positive**:
- Jeder Kampf in der Datenbank hat ab dem Durchstich eine Siegwahrscheinlichkeit; neue Kämpfer funktionieren sofort.
- Alle Märkte passen zueinander, weil sie aus einer Verteilung stammen.
- Gleiche Merkmale in Training und Betrieb; kein Auseinanderlaufen.
- Jede Modellversion hat einen Bericht mit Zielwerten, bevor sie live geht.

**Negative / tradeoffs**:
- Die meisten Kämpfe haben kein Video; die Prognose stützt sich dort auf Bilanz und Rating, und der Vorteil aus eigenen Kennzahlen zeigt sich erst mit mehr analysierten Kämpfen.
- Logistische Modelle erfassen Wechselwirkungen nur, wenn sie als Merkmal angelegt sind; ein Baummodell kann später mehr herausholen, muss das aber im Rückblick beweisen.
- Ein geändertes älteres Ergebnis zwingt zur vollständigen Neuberechnung der Ratings (schnell, aber alle Prognosen danach ändern sich).
- Der Vergleich mit Wettquoten bleibt lückenhaft, bis ein bezahlter Zugang kommt (deine Entscheidung: später).

**Neutral**:
- Die Rundenwertung ist zugleich Eingang für beste und schlechteste Runden und später für die Liveprognose (Spec G).

## Follow-up

- [x] Spec 0002 und Spec 0001 an den oben genannten Stellen angepasst (Änderungsvermerke dort).
- [ ] Spec G nutzt Rating, Abbruchmodell, Rundenwertung und Prüfstand für die Liveprognose.
- [ ] Bezahlter Zugang zu historischen Quoten (The Odds API), sobald Prognosen für Wettpartner relevant werden (Spec G, J).
- [ ] Neue Skills (`xgboost-lightgbm`, `shap`, `scikit-survival`, `polars`, `probability-calibration`, `elo-engineering`, `backtesting`) im `## Agent skills` Abschnitt von `AGENTS.md` eintragen (`/audit` oder `/sync`), verschachtelt unter `ml/` und `crates/prognosis`.

## Rationale

Begründung, Optionen und Belege: siehe [rationale.md](rationale.md).
