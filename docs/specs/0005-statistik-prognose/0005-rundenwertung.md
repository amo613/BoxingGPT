# 0005c. Rundenwertung

## Summary

BoxingGPT schätzt für jede analysierte Runde, wie Punktrichter sie werten würden: mit welcher Wahrscheinlichkeit ein Richter sie Rot, Blau oder (bei Profis) unentschieden gibt, wie die Mehrheit von drei Profi oder fünf Amateurrichtern ausfällt, und welche Punkte (10 zu 9, 10 zu 8) am wahrscheinlichsten sind. Neben den offiziellen Punktzetteln zeigt das sofort, wo unsere Wertung abweicht. Dieselbe Rundenwertung bestimmt die besten und schlechtesten Runden eines Kämpfers und dient später der Liveprognose als Punkteteil.

## Requirements

**User stories**:
- Als Analyst will ich je Runde unsere Wertung neben den offiziellen Punktzetteln sehen.
- Als Prognose will ich für jede Runde die Wahrscheinlichkeit kennen, dass die Richtermehrheit sie einem Kämpfer gibt.

**Acceptance criteria**:
- **AC-1**: Für jede Runde eines analysierten Kampfes mit bestätigten Ecken liefert `GET /api/v1/bouts/{id}/round-scores` je Runde die Wahrscheinlichkeiten eines einzelnen Richters (Rot, unentschieden, Blau; bei Amateuren ohne unentschieden), die Wahrscheinlichkeiten der Mehrheit (3 Richter Profi, 5 Amateur, laut Regelwerk), die wahrscheinlichsten Punkte je Richter und die offiziellen Punkte je Richterplatz, soweit vorhanden.
- **AC-2**: Punkte folgen dem Regelwerk des Kampfes, in Version 1 nur aus erkannten Ereignissen: Profi Sieger 10, Verlierer 9, je erlittenem Knockdown einen Punkt weniger, unentschieden 10 zu 10 erlaubt; Amateur 10 zu 9, 10 zu 8 bei Knockdown oder Anzählen, kein 10 zu 10. Ein 10 zu 8 nur aus Überlegenheit ohne Knockdown sagt Version 1 nicht voraus. Punktabzüge (`point_deduction`) ziehen danach ab.
- **AC-3**: Auf zurückgehaltenen Kämpfen (die zeitlich letzten 25 % der Kämpfe, mindestens 100 Runden je Ebene) stimmt die wahrscheinlichste Mehrheit mit der offiziellen Mehrheit in mindestens 75 % der Profirunden und 70 % der Amateurrunden überein. Mehrheit heißt: die Wertung, die die meisten Richter gaben; bei drei Profirichtern mit je einer anderen Wertung (Rot, unentschieden, Blau) gibt es keine Mehrheit, solche Runden zählen getrennt und nicht gegen den Wert. Die Profiwertung kommt zuerst; ein eigenes Amateurmodell entsteht erst ab 400 Amateurrunden mit offiziellen Punkten, bis dahin nutzen Amateure das Profimodell ohne Unentschieden und sind als `unvalidated` markiert.
- **AC-4**: Die Rundenwertung ist kalibriert: Der Kalibrierfehler der Wahrscheinlichkeit, dass ein einzelner Richter Rot wählt, liegt auf den zurückgehaltenen Runden bei höchstens 0,05.
- **AC-5**: Ohne Video oder ohne bestätigte Ecken gibt es keine Rundenwertung (Antwort 409 `no_confirmed_analysis`).

## Decision

**Chosen option**: Ein ordinales logistisches Modell auf den Unterschieden der Rundenkennzahlen für den einzelnen Richter, dazu ein gemeinsamer Rundenrauschterm und ein Richterrauschterm für die Mehrheit, ausgewertet mit fester Quadratur; Punkte nach Regeln des Regelwerks.

Kurze Begründung: Offizielle Punktzettel zu analysierten Runden sind selten; ein kleines Modell mit wenigen gut begründeten Merkmalen lernt daraus zuverlässiger als ein Baummodell. Richter sehen dieselbe Runde, ihre Urteile hängen zusammen; ein gemeinsamer Rauschterm je Runde bildet das ab, statt Unabhängigkeit vorzutäuschen. Zweitbeste Wahl wäre eine Simulation mit Zufallszahlen gewesen; die feste Quadratur liefert dasselbe ohne Streuung und ist eindeutig.

## Feature design

### Modell

- Merkmale je Runde als Unterschied Rot minus Blau, je Minute der tatsächlichen Rundenzeit aus `round_segment` (auch bei Abbruch mitten in der Runde): gelandete Power, gelandete Jabs, geworfene Schläge, gelandete Power zum Kopf, Summe der Wucht gelandeter Schläge, Knockdowns (als Zahl, nicht je Minute), Anzählen (Amateur), abgewehrter Anteil, Druckanteil, Anteil Zeit in der Ringmitte; dazu Ebene. Fehlen Ring oder Wuchtwerte, stehen sie auf 0 und die Merkmale `ring_known` beziehungsweise `impact_known` auf 0, sonst auf 1.
- Einzelner Richter: latenter Wert `z = w · x + u + e` mit Rundenrauschen `u ~ N(0, σ_u²)` und Richterrauschen `e ~ N(0, σ_e²)`; Rot, wenn `z > θ`, Blau, wenn `z < minus θ`, sonst unentschieden (bei Amateuren `θ = 0`).
- Mehrheit: über `u` wird mit 20 Punkten Gauß Hermite Quadratur integriert; gegeben `u` sind die Richter unabhängig, die Wahrscheinlichkeit der Mehrheit folgt aus der Binomialverteilung über 3 beziehungsweise 5 Richter.
- Training: Maximum Likelihood auf allen Richterzetteln je Runde (jeder Richter eine Beobachtung, Runden mit gemeinsamem `u`), Regularisierung L2; Ausgabe als `logistic_json` mit `w`, `θ`, `σ_u`, `σ_e`.

### Punkte

Wahrscheinlichste Punkte je Richter: Sieger der Runde nach dem Modell, Punkte nach AC-2 aus den erkannten Knockdowns und Anzählungen; die Summe über alle Runden ergibt unsere Gesamtwertung je Richter.

### Daten

Runden aus analysierten Kämpfen mit bestätigten Ecken, für die offizielle Punkte je Richter und Runde vorliegen (Spec 0003c, `scorecard_round`). Ein Modell je Ebene entsteht erst ab 400 solchen Runden (Training plus mindestens 100 zurückgehaltene); offizielle Rundenpunkte gibt es vor allem für Profikämpfe, deshalb kommt die Profiwertung zuerst.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/bouts/{id}/round-scores` | GET | | je Runde: Einzelrichter, Mehrheit, wahrscheinlichste Punkte, offizielle Punkte je Platz, offizielle Mehrheit, Übereinstimmung; Summen | angemeldet | 404, 409 `no_confirmed_analysis` |

Berechnet beim Lesen aus den Kennzahlen (Spec 0002c, 0004) und dem Modell; nichts wird gespeichert.

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Rundenwertung | Merkmale | Kennzahlen Version 2 je Runde und Ecke (`GET /api/v1/bouts/{id}/stats`) |
| Rundenwertung | Zahl der Richter | `ruleset` des Kampfes (3 Profi, 5 Amateur) |
| Rundenwertung | Regeln für Punkte | `ruleset` (10 zu 10 erlaubt, Knockdown Abzug) |
| Rundenwertung | Abzüge | `point_deduction` Ereignisse (Hand oder Quelle) |
| Vergleich | offizielle Punkte | `scorecard_round` je Richterplatz (Spec 0002) |
| Ecken | Kämpfer | aufgelöste Aufstellung |

### Key invariants
- Die drei Wahrscheinlichkeiten eines Richters summieren sich zu 1; bei Amateuren ist unentschieden 0.
- Keine Rundenwertung ohne bestätigte Ecken.

### Security model
Lesen für angemeldete Nutzer.

### Critical test scenarios
- Profirunde mit Knockdown: Wertung 10 zu 8 für den Schlagenden, verifies **AC-2**.
- Amateurrunde: kein 10 zu 10, verifies **AC-2**.
- Zurückgehaltene Kämpfe: Übereinstimmung mindestens 75 % Profi, 70 % Amateur, verifies **AC-3**.
- Kalibrierung: Kalibrierfehler höchstens 0,05, verifies **AC-4**.
- Ohne bestätigte Ecken: 409, verifies **AC-5**.

## Build plan

Slice 5:
1. Merkmale je Runde und Trainingsdaten (Runden mit offiziellen Punkten) als Export, satisfies **AC-3**
2. Training des Modells mit Rauschtermen, Export als `logistic_json`, satisfies **AC-3**, **AC-4**
3. Auswertung in Rust mit Quadratur und Punkteregeln, Endpunkt und Ansicht 12.18, satisfies **AC-1**, **AC-2**, **AC-5**
4. Bericht im Prüfstand mit Übereinstimmung und Kalibrierung, satisfies **AC-3**, **AC-4**
