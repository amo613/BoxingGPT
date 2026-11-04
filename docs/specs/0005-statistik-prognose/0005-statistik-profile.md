# 0005d. Kampfstatistik und interne Profile

## Summary

Aus den Ereignissen eines Kampfes entstehen Kennzahlen je Runde und Kampf; aus allen analysierten Kämpfen eines Kämpfers sein Profil: Karrierewerte, Form, Entwicklung, Leistung nach Rundennummer, beste und schlechteste Runden, Vergleiche gegen Rechts und Linksausleger und der Vergleich zur eigenen Gewichtsklasse als Perzentil. Jede Kennzahl hat eine feste, versionierte Definition. Gerechnet wird beim Lesen; nur die Vergleichswerte je Gewichtsklasse werden nachts vorberechnet.

## Requirements

**User stories**:
- Als Analyst will ich für jeden analysierten Kämpfer eine Profilseite mit Karrierewerten, Rundenverlauf und Vergleich zur Gewichtsklasse.
- Als Analyst will ich die besten und schlechtesten Runden eines Kämpfers anspringen.
- Als Prognosemodell will ich Karrierewerte mit festen Definitionen.

**Acceptance criteria**:
- **AC-1**: `GET /api/v1/bouts/{id}/summary` liefert für einen analysierten Kampf Summen je Kämpfer, den Verlauf je Runde, den Abfall der Schlagzahl über die Runden (Steigung), die beste und schlechteste Runde je Kämpfer und Schlüsselmomente (Knockdowns, fünf wuchtigste Schläge, größter Umschwung zwischen zwei Runden), jeweils mit Sprungzeit ins Video.
- **AC-2**: `GET /api/v1/fighters/{id}/profile` liefert für einen Kämpfer mit mindestens einem analysierten Kampf die Karrierewerte des Registers (Tabelle unten), die Form der letzten 5 analysierten Kämpfe gegen die Karriere, die Entwicklung (Steigung über die Kämpfe nach Datum), die Leistung nach Rundennummer, die Vergleiche (gegen `orthodox` und `southpaw`, gegen Gegner mit viel Druck, Profi und Amateur), die Schadensbilanz und die besten und schlechtesten Runden der Karriere mit Sprung ins Video.
- **AC-3**: Jede Karrierekennzahl hat einen Code im Register `profile_metric_version` 1 (Crate `domain`); die Antwort nennt die Version, und eine geänderte Definition ergibt eine neue Version.
- **AC-4**: Perzentile zur Gewichtsklasse kommen aus `class_reference` derselben Ebene, desselben Geschlechts und derselben Gewichtsklasse; hat diese Gruppe weniger als 20 Kämpfer mit mindestens 3 analysierten Kämpfen, wird die Gruppe auf Ebene und Geschlecht erweitert und als `widened` markiert; ist auch die zu klein, gibt es kein Perzentil. Jede Kennzahl hat im Register eine Richtung (`higher_is_better`); das Perzentil heißt immer „besser als x % der Gruppe“. Kämpfer mit weniger als 5 analysierten Kämpfen tragen `low_sample`.
- **AC-5**: In Profile und Vergleichswerte fließen nur aktuelle Läufe von Hauptvideos mit `corners_confirmed`; Kämpfe ohne Analyse erscheinen in der Kampfliste des Profils, aber nicht in den Kennzahlen.
- **AC-6**: Beste und schlechteste Runde: Rang nach der Wahrscheinlichkeit, dass die Richtermehrheit die Runde dem Kämpfer gibt (Teilspec Rundenwertung); solange es keine Rundenwertung gibt, nach gelandeten minus kassierten Schlägen je Minute.
- **AC-7**: Die Profilseite (12.6) lädt für einen Kämpfer mit 30 analysierten Kämpfen in höchstens 500 ms.

## Decision

**Chosen option**: Karrierewerte beim Lesen aus den Kampfkennzahlen (Spec 0002c), ein festes Register der Karrierekennzahlen mit Version, eine einzige vorberechnete Tabelle für die Verteilungen je Vergleichsgruppe.

Kurze Begründung: Kampfkennzahlen ändern sich mit jeder Korrektur; gespeicherte Karrierewerte würden veralten (Grundsatz aus Spec 0002). Für Perzentile müsste man dagegen bei jedem Aufruf alle Kämpfer einer Klasse rechnen; dort lohnt die nächtliche Vorberechnung, weil ein Perzentil einen Tag alt sein darf. Zweitbeste Wahl wäre eine vollständige nächtliche Profiltabelle gewesen; sie zeigt nach einer Korrektur bis zum nächsten Tag falsche Werte.

## Feature design

### Register der Karrierekennzahlen (`profile_metric_version` 1)

Alle Werte aus den Kennzahlen Version 2 über die analysierten Runden; Mengen je Minute als Summe der Menge durch Summe der Minuten, Quoten als Summe des Zählers durch Summe des Nenners (nie Mittel von Quoten):

| Code | Bedeutung |
|---|---|
| `thrown_pm`, `landed_pm` | geworfene und gelandete Schläge je Minute (höher besser) |
| `jab_accuracy`, `power_accuracy` | gelandet durch geworfen, Jab und Power |
| `absorbed_pm`, `absorbed_power_head_pm` | kassierte Schläge je Minute, kassierte Power zum Kopf (niedriger besser) |
| `plus_minus_pm` | gelandet minus kassiert je Minute |
| `defended_share` | abgewehrter Anteil gegnerischer Schläge |
| `counters_pm` | Konter je Minute |
| `pressure_share`, `center_share`, `ropes_share` | Druckanteil, Anteil Ringmitte, Anteil Seile |
| `knockdowns_scored_pb`, `knockdowns_suffered_pb` | Knockdowns je Kampf |
| `output_drop` | mittlere Steigung der Schläge je Minute über die Runden eines Kampfes |
| `impact_mean_landed` | mittlere Wucht gelandeter Schläge |
| `damage_total` | Summe kassierter Power zum Kopf über die Karriere (gelandet nach `p_landed`) |

- **Form**: dieselben Werte über die letzten 5 analysierten Kämpfe, mit Abstand zur Karriere.
- **Entwicklung**: Steigung je Kennzahl über die analysierten Kämpfe nach Datum (lineare Regression).
- **Rundennummer**: Wert je Kennzahl für Runde 1, 2, 3 … über alle Kämpfe; eine Rundennummer mit weniger als 5 Kämpfen wird nicht gezeigt.
- **Vergleiche**: gegen Gegner mit Auslage `orthodox` beziehungsweise `southpaw`; gegen Gegner, deren `pressure_share` im Kampf über dem Median aller analysierten Kämpfe derselben Ebene lag; Profi gegen Amateur.
- Die Richtung jeder Kennzahl (`higher_is_better`) steht im Register; `damage_total`, `absorbed_*`, `knockdowns_suffered_pb` und `output_drop` (stärkerer Abfall) sind niedriger besser.

### Vergleichswerte (`class_reference`)

`class_reference.rebuild` (nachts und nach einer neuen Kennzahlversion): je Gruppe (Ebene, Geschlecht, Gewichtsklasse, Register Version, Kennzahl) die Werte aller Kämpfer mit mindestens 3 analysierten Kämpfen; gespeichert werden die Perzentilgrenzen 1 bis 99 (lineare Interpolation) und die Zahl der Kämpfer. Gewichtsklasse eines Kämpfers ist die seines letzten analysierten Kampfes; bei einem Vertragsgewicht die kleinste Klasse, deren Grenze das Gewicht einschließt.

`class_reference`: `profile_metric_version`, `level`, `sex`, `weight_class_id` (für die erweiterte Gruppe der Platzhalter `00000000-0000-0000-0000-000000000000`), `metric`, `quantiles` (jsonb, 99 Werte), `n_fighters`, `built_at`; Primärschlüssel (`profile_metric_version`, `level`, `sex`, `weight_class_id`, `metric`).

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/bouts/{id}/summary` | GET | | Summen, Verlauf, Abfall, beste und schlechteste Runde, Schlüsselmomente, Sprungzeiten | angemeldet | 404, 409 `no_current_run` |
| `/api/v1/fighters/{id}/profile` | GET | `level` (optional) | Karrierewerte mit Perzentil und Gruppe, Form, Entwicklung, Rundennummer, Vergleiche, Schadensbilanz, beste und schlechteste Runden, Zahl analysierter Kämpfe, Rating (Teilspec Rating), `profile_metric_version` | angemeldet | 404 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Kampfsummen | Kennzahlen | `GET /api/v1/bouts/{id}/stats` (Spec 0002c, Version 2) |
| Schlüsselmomente | Knockdowns, wuchtigste Schläge | gültige Ereignisse (Spec 0002c, 0004c) |
| Beste Runde | Rang | Mehrheitswahrscheinlichkeit (Teilspec Rundenwertung), sonst Plus Minus je Minute |
| Profil | Kämpfe | aktuelle Läufe von Hauptvideos mit `corners_confirmed` und dem Kämpfer in der Aufstellung |
| Vergleich | Auslage des Gegners | Auslage der Gruppe im Lauf (Spec 0004a), sonst `fighter.stance` |
| Perzentil | Gruppe | `fighter.sex`, Ebene, Gewichtsklasse des letzten analysierten Kampfes |
| Perzentil | Verteilung | `class_reference` |

### Key invariants
- Jede Karrierekennzahl ist eine feste Funktion der Kampfkennzahlen ihrer Version.
- Ein Perzentil nennt immer seine Gruppe und ob sie erweitert wurde.

### Security model
Lesen für angemeldete Nutzer (intern); öffentliche Profile regelt Spec I.

### Critical test scenarios
- Kampf: Summen gleich der Summe der Runden; beste Runde springt ins Video, verifies **AC-1**, **AC-6**.
- Profil: Kämpfer mit 6 analysierten Kämpfen zeigt Form, Entwicklung und Rundennummer, verifies **AC-2**.
- Version: geänderte Definition einer Kennzahl ergibt Version 2, alte Antworten bleiben nachvollziehbar, verifies **AC-3**.
- Kleine Gruppe: Klasse mit 8 Kämpfern nutzt die erweiterte Gruppe und markiert `widened`, verifies **AC-4**.
- Unbestätigte Ecken: Kampf ohne Bestätigung fehlt in den Kennzahlen, verifies **AC-5**.
- Tempo: Profil mit 30 Kämpfen in höchstens 500 ms, verifies **AC-7**.

## Build plan

Slice 4:
1. Register der Karrierekennzahlen und Kampfzusammenfassung mit Endpunkt, satisfies **AC-1**, **AC-3**, **AC-6**
2. Profil beim Lesen mit Form, Entwicklung, Rundennummer, Vergleichen, Schadensbilanz; Endpunkt; Profilseite 12.6, satisfies **AC-2**, **AC-5**, **AC-7**
3. Migration `class_reference`, Auftrag `class_reference.rebuild`, Perzentile mit Erweiterung, satisfies **AC-4**
