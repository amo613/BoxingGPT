# 0005e. Kalibrierung und Rückblicktests

## Summary

Der Prüfstand misst jede Prognoseversion, bevor sie angezeigt wird: Stimmt eine Vorhersage von 70 % auch in 70 % der Fälle, wie gut ist sie gegenüber Zufall, reiner Bilanz und reinem Rating, und, wo Schlussquoten vorliegen, gegenüber dem Markt? Getestet wird immer zeitlich vorwärts: Ein Modell sieht nur Kämpfe vor dem Testzeitraum, und Kämpfe eines Abends werden nie getrennt. Jede Version bekommt einen Bericht mit allen Zielwerten als bestanden oder gerissen.

## Requirements

**User stories**:
- Als Entwickler will ich für jede Modellversion einen Bericht, der zeigt, ob sie besser und kalibriert ist.
- Als Betreiber will ich sicher sein, dass kein Rückblick Daten aus seiner eigenen Zukunft nutzt.

**Acceptance criteria**:
- **AC-1**: `backtest.run` (Auftrag) oder `api prognosis backtest` prüft ein Modell zeitlich vorwärts: Fenster von je 3 Monaten über den gewählten Zeitraum; für jedes Fenster nutzt er die neueste registrierte Version, deren `calibrated_until` vor dem Fensterbeginn liegt, und bricht mit `no_qualifying_version` ab, wenn es keine gibt (der Prüfstand trainiert nie selbst). Ein Event liegt immer ganz in einem Fenster. Ohne Angabe ist der Zeitraum das letzte Jahr. Konstanten (etwa Margenfaktoren) werden auf einem Zeitraum vor dem ersten Fenster eingestellt, der im Bericht steht.
- **AC-2**: Der Bericht enthält je Markt Log Loss, Brier Score, Kalibrierfehler (10 gleich breite Stufen, bei Märkten mit mehr als zwei Ausgängen je Ausgang gegen alle anderen, gepoolt), Kalibrierstufen bei 10, 30, 50, 70 und 90 %, Schärfe (mittlere Abweichung von der Grundrate) und die Zahl der Kämpfe; für den ganzen Prüfzeitraum und getrennt nach Ebene, nach „mit eigenen Kennzahlen“ (beide Kämpfer mit mindestens einem analysierten Kampf) und „ohne“, und nach Kampfphase (vor dem Kampf; während des Kampfes die Gruppen aus Spec 0007a AC-10: Beginn Runde 1, Runden 1 bis 3, Runden 4 bis 6, ab Runde 7, nach einem Knockdown). Gruppen unter 200 Kämpfen werden berichtet, aber nicht bewertet.
- **AC-3**: Jeder Bericht vergleicht mit Basismodellen, die nur auf Daten vor dem jeweiligen Fenster beruhen: Zufall (für jeden Markt die Grundraten der Ausgänge; im Siegmarkt Rot und Blau gleich, Unentschieden nach Grundrate), Bilanz (nur Siegmarkt: logistisches Modell auf der Differenz der Siegquoten, Kämpfer ohne Bilanz mit Siegquote 0,5), Rating (Siegmarkt der angezeigten Ratingversion) und, für Kämpfe mit `bout_closing_odds` (Spec 0003c), die Schlussquoten: je Anbieter die letzte Zeile vor Kampfbeginn, Marge durch Normieren entfernt, mehrere Anbieter gemittelt; ohne Unentschieden in den Quoten wird auf zwei Ausgänge verglichen (Modell bedingt auf „kein Unentschieden“). Alle Modelle werden für diesen Vergleich auf genau denselben Kämpfen gemessen.
- **AC-4**: Der Bericht prüft die Zielwerte der Teilspecs automatisch (Rating AC-6 und AC-10, Prognose AC-6 und AC-9, Rundenwertung AC-3 und AC-4) auf dem ganzen Prüfzeitraum und markiert jeden als bestanden, gerissen oder `insufficient` (zu wenige Kämpfe); ein Modell wird nur angezeigt (`display_*` in `prognosis.toml`), wenn alle seine Zielwerte bestanden sind. `prefight_elo` braucht dafür nur Rating AC-6.
- **AC-5**: Ein Lecktest stellt sicher, dass kein Merkmal Daten nach Kampfbeginn nutzt: Für 100 zufällige Kämpfe werden die Merkmale einmal mit dem vollen Datenbestand und einmal mit einem Bestand gerechnet, aus dem alle Kämpfe ab Kampfbeginn entfernt sind; sie müssen gleich sein (außer den als zeitlich fest genannten Körperwerten). Zusätzlich prüft er für jede genutzte Version, dass keine Trainingszeile ein Datum ab `train_until` hat.
- **AC-6**: Berichte stehen in `backtest_report` und als Artefakt im MLflow Lauf; Ansicht 12.12 zeigt sie mit Kalibrierkurven und Vergleich zur Vorversion.
- **AC-7**: Sobald mindestens 200 Kämpfe mit gespeicherten letzten Prognosen (`is_closing`) abgeschlossen sind, bewertet jeder Bericht zusätzlich diese tatsächlich vorher gemachten Prognosen (`live_record`), getrennt vom nachgerechneten Rückblick.

## Decision

**Chosen option**: Zeitlich vorwärts laufende Fenster von 3 Monaten mit Training nur auf der Vergangenheit, feste Messgrößen und Basismodelle, Lecktest über abgeschnittene Datenbestände, Zielwerte als Bedingung für die Anzeige.

Kurze Begründung: Zufällige Aufteilungen überschätzen Prognosen im Sport, weil sich Kämpfer und Abende über Training und Test verteilen; nur ein Test, der die Zeit respektiert, zeigt, was live passieren würde. Der Lecktest prüft die Regel „Stand zum Kampfbeginn“ maschinell, statt ihr nur zu vertrauen. Zweitbeste Wahl wäre ein einziger fester Testzeitraum gewesen; einfacher, aber anfällig für einen zufällig leichten oder schweren Zeitraum.

## Feature design

### Ablauf

1. Zeitraum in Fenster zu 3 Monaten teilen; Events nach `event.date` zuordnen.
2. Je Fenster: Merkmale mit Stand zum Kampfbeginn (Crate `prognosis`), Ratings aus `rating_snapshot` vor dem Kampf; Teilmodelle der Version, deren `calibrated_until` vor dem Fenster liegt (die ML Werkbank erzeugt je Quartal eine solche Version mit `uv run train --until`).
3. Vorhersagen aller Märkte und Basismodelle; Messgrößen je Markt und Gruppe; Zielwerte prüfen.

### Messgrößen

| Messgröße | Definition |
|---|---|
| Log Loss | mittleres minus log der Wahrscheinlichkeit des eingetretenen Ausgangs |
| Brier Score | mittlere quadrierte Abweichung über alle Ausgänge |
| Kalibrierfehler | Mittel über 10 Stufen vom Betrag (Anteil eingetreten minus mittlere Vorhersage), gewichtet nach Zahl |
| Schärfe | mittlerer Abstand der Vorhersagen von der Grundrate |

### Datenmodell (Tabelle dieses Teilspecs)

`backtest_report`: `id`, `model_name`, `model_version`, `rating_version`, `feature_set_version`, `period_from`, `period_to`, `window_months`, `metrics` (jsonb je Markt und Gruppe), `baselines` (jsonb), `gates` (jsonb: je Zielwert Wert, Grenze, bestanden), `passed` (bool), `mlflow_run_id`, `created_at`.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/models/{name}/reports` | GET | `version`, `cursor`, `limit` | Berichte mit Zielwerten (derselbe Endpunkt liefert für Bildmodelle `eval_report`, Spec 0006c) | angemeldet | 404 |
| `/api/v1/models/{name}/reports/{id}` | GET | | Bericht mit Kalibrierstufen je Markt und Gruppe | angemeldet | 404 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Fenster | Zuordnung | `event.date` (ganzer Abend in einem Fenster) |
| Merkmale | Stand | Regel „Stand zum Kampfbeginn“ im Sammelspec |
| Quotenvergleich | Schlussquoten | `bout_closing_odds` (Spec 0003c), Marge durch Normieren entfernt |
| Zielwerte | Grenzen | Teilspecs Rating, Prognose, Rundenwertung |
| Anzeige | aktive Version | `prognosis.toml`, nur bei `passed` |

### Key invariants
- Kein Testfenster sieht ein Modell, das auf Kämpfen ab seinem Beginn trainiert wurde.
- Ein Event liegt nie in zwei Fenstern.

### Security model
Lesen für angemeldete Nutzer; Start nur über Auftrag oder Befehl.

### Critical test scenarios
- Fenster: Kampfabend über Mitternacht bleibt in einem Fenster, verifies **AC-1**.
- Bericht: alle Messgrößen je Markt und Gruppe vorhanden, verifies **AC-2**.
- Basismodelle: Zufall, Bilanz, Rating im Bericht; Quotenvergleich nur für Kämpfe mit Quoten, verifies **AC-3**.
- Zielwerte: eine Version mit gerissenem Kalibrierfehler wird nicht angezeigt, verifies **AC-4**.
- Leck: absichtlich eingebautes Merkmal aus der Zukunft lässt den Lecktest scheitern, verifies **AC-5**.
- Anzeige: Bericht in 12.12 mit Kalibrierkurve, verifies **AC-6**.

## Build plan

Slice 1 (Grundumfang):
1. Migration `backtest_report`; Fenster, Messgrößen Log Loss, Brier, Kalibrierfehler für den Siegmarkt; Basismodelle Zufall und Bilanz; Befehl und Auftrag, satisfies **AC-1**, **AC-2**, **AC-3**
2. Lecktest für die Merkmale der Version 1, satisfies **AC-5**

Slice 5:
3. Alle Märkte und Gruppen, Basismodell Rating, Quotenvergleich, automatische Zielwerte und Anzeige nur bei bestanden, satisfies **AC-2**, **AC-3**, **AC-4**
4. Endpunkte und Ansicht 12.12 (Kalibrierkurven, Vergleich zur Vorversion); Bewertung der gespeicherten letzten Prognosen, sobald genug vorliegen, satisfies **AC-6**, **AC-7**
