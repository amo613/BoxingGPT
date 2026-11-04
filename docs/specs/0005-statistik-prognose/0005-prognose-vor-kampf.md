# 0005b. Prognosemodell vor dem Kampf

## Summary

Vor jedem Kampf sagt BoxingGPT nicht nur den Sieger voraus, sondern eine vollständige Verteilung: wie wahrscheinlich ein Abbruch in jeder einzelnen Runde ist und durch wen, und wie es ausgeht, wenn der Kampf über die Distanz geht. Alle Märkte wie Sieger, Methode, Runde, über oder unter einer Rundenzahl und „geht über die Distanz“ sind Summen dieser Verteilung und passen deshalb immer zueinander. Die erste Version nutzt kleine logistische Modelle, deren Gründe sich exakt aus dem Modell ablesen lassen; ein Baummodell (LightGBM) kommt erst dazu, wenn es im Rückblick nachweislich besser ist.

## Requirements

**User stories**:
- Als Analyst will ich vor einem Kampf für jeden Ausgang eine Wahrscheinlichkeit sehen, die zu allen anderen passt.
- Als Analyst will ich verstehen, warum die Prognose so ausfällt.
- Als System will ich für einen neuen Kämpfer ohne neues Training eine Prognose rechnen.

**Acceptance criteria**:
- **AC-1**: Für jeden angesetzten Kampf mit zwei Kämpfern gibt es eine gemeinsame Verteilung über die Ausgänge `stop_red_r` und `stop_blue_r` (Abbruch durch Rot beziehungsweise Blau in Runde r, für jede Runde bis `R`), `dec_red`, `dec_blue` (Sieg nach Punkten) und `draw`; die Summe ist 1 (Abweichung höchstens 1e-9). `nc` und `wo` gehören nicht dazu. Rot und Blau sind die Ecken der aufgelösten Aufstellung (ohne Eckenwissen ist Rot der Kämpfer mit der kleineren `fighter.id`, Spec 0002); die Antwort nennt beide Kämpfer und `corners_known`.
- **AC-2**: Alle Märkte sind Summen dieser Verteilung: Sieger (Rot, Blau, Unentschieden), Methode je Kämpfer (Abbruch aufgeteilt in KO, TKO, Aufgabe, Disqualifikation; Punktsieg aufgeteilt in einstimmig, geteilt, mehrheitlich), Runde des Abbruchs, „geht über die Distanz“, über oder unter x,5 Runden für jedes x von 1 bis `R` minus 1.
- **AC-3**: Ein Kämpfer ohne frühere Daten im System bekommt eine Prognose mit Ersatzwerten und Fehlmarken; das Modell rechnet ohne neues Training.
- **AC-4**: Die Prognose ist symmetrisch: Rot und Blau zu tauschen tauscht die Wahrscheinlichkeiten genau.
- **AC-5**: Jede gespeicherte Prognose nennt die fünf Merkmale mit dem größten Beitrag zur Siegwahrscheinlichkeit von Rot, mit Richtung und einem Satz nach fester Vorlage (etwa „Red lands 9 more power punches per round on average“); in Version 1 sind die Beiträge Koeffizient mal Merkmalsunterschied desselben Modells, das die Zahl liefert.
- **AC-6**: Im Rückblick (Prüfstand, zeitlich getrennt, gesamter Prüfzeitraum, nur bei mindestens 500 Kämpfen bewertet) ist der Kalibrierfehler des Siegmarkts höchstens 0,03, der Märkte Methode und Runde höchstens 0,05 (je Klasse gegen alle anderen, gepoolt), und der Log Loss des Siegmarkts kleiner als der der angezeigten Ratingversion allein.
- **AC-7**: Prognosen werden als unveränderliche `prediction` gespeichert (Auslöser im Sammelspec, dazu täglich für Kämpfe der nächsten 14 Tage). Der Auftrag `prediction.close` zum Kampfbeginn setzt `is_closing` auf die letzte Prognose davor; ändert sich das Datum oder wird der Kampf abgesagt, wird die Marke wieder entfernt. `GET /api/v1/bouts/{id}/prediction` liefert die aktuelle Prognose des angezeigten Modells, `?closing=true` die letzte vor Beginn.
- **AC-8**: Eine Prognose rechnet in Rust ohne Python in höchstens 20 ms je Kampf (beide Richtungen, alle Teilmodelle, Gründe).
- **AC-9**: Version 2 (LightGBM, als ONNX über `ort`) ersetzt Version 1 nur, wenn sie im selben Rückblick einen kleineren Log Loss im Siegmarkt hat und AC-6 erfüllt; die Gründe kommen dann weiter aus dem logistischen Modell und sind als Erklärmodell gekennzeichnet.

## Decision

**Chosen option**: Version 1 aus vier multinomialen logistischen Teilmodellen über eine gemeinsame Ausgangsmenge (Abbruch je Runde als diskretes Hazard Modell mit drei Klassen, Ausgang über die Distanz, Art des Punktsiegs, Art des Abbruchs), im Format `logistic_json` in Rust ausgewertet, Gründe exakt aus den Koeffizienten. Version 2 mit LightGBM als ONNX nur nach nachgewiesenem Gewinn.

Kurze Begründung: Die meisten Kämpfe haben nur Ergebnis, Methode und Runde; mit wenigen guten Merkmalen kalibrieren logistische Modelle auf solchen Daten zuverlässig und erklären sich selbst. Das Format `logistic_json` braucht die Rundenwertung ohnehin, ONNX läuft schon über `ort`; ein eigener Baumauswerter entfällt. Das Hazard Modell je Runde bildet die Rundenstruktur direkt ab, alle Märkte folgen aus Summen. Zweitbeste Wahl waren Baummodelle von Anfang an; mehr Code, schwerer zu erklären und auf kleinen Daten nicht sicher besser.

## Feature design

### Gemeinsame Verteilung

Rundenzahl `R`: `bout.scheduled_rounds`; sonst die Rundenzahl des Regelwerks; sonst 6 bei Profis und 3 bei Amateuren mit der Marke `rounds_assumed`.

- Abbruchmodell je Runde r = 1 … R: `h_r = (h_r^none, h_r^red, h_r^blue)`.
- Überleben bis Runde r: `S_r = Π_{k < r} h_k^none`; `P(stop_red_r) = S_r × h_r^red`, `P(stop_blue_r) = S_r × h_r^blue`; `P(distance) = S_{R+1}`.
- Entscheidungsmodell über die Distanz: `(d_red, d_draw, d_blue)`; `P(dec_red) = P(distance) × d_red`, ebenso Blau und Unentschieden.
- Art des Punktsiegs je Sieger (einstimmig, geteilt, mehrheitlich) und Art des Abbruchs je Sieger und Runde (KO, TKO, Aufgabe, Disqualifikation) als Anteile aus den Art Modellen.

**Reihenfolge der Rechnung**: Rohwerte der Teilmodelle in beiden Richtungen → Mittel beider Richtungen (gespiegelt) → Temperatur je Teilmodell → gemeinsame Verteilung → Märkte. Reißt der Siegmarkt im Rückblick die Kalibrierung, kommt eine abschließende isotonische Kalibrierung des Siegmarkts dazu, die alle Ausgänge einer Seite gemeinsam mit demselben Faktor skaliert und danach auf 1 normiert; so bleiben die Märkte zueinander passend.

### Zeilen für das Training

| Ergebnis | Abbruchmodell | Entscheidungsmodell | Art Modelle |
|---|---|---|---|
| `ko`, `tko`, `rsc`, `rsci` in Runde e | Runden 1 bis e minus 1 `none`, Runde e Abbruch durch den Sieger | nein | Abbruchart des Siegers in Runde e (`rsc`, `rsci` zählen als TKO) |
| `rtd` nach Runde e | wie oben (Aufgabe zählt in der Runde, nach der aufgegeben wurde) | nein | Aufgabe |
| `dq` in Runde e | wie oben | nein | Disqualifikation |
| `ud`, `md`, `sd` | alle `R` Runden `none` | Sieger oder Unentschieden | Art des Punktsiegs |
| `pts` | alle `R` Runden `none` | Sieger oder Unentschieden | nicht für die Art (Art unbekannt) |
| `td` in Runde e | Runden 1 bis e `none`, danach zensiert (keine weitere Zeile) | Sieger oder Unentschieden | nicht für die Art |
| `nc`, `wo`, `unknown` | nicht genutzt | nicht genutzt | nicht genutzt |
| Rundenzahl unbekannt und keine Endrunde | nicht genutzt | nicht genutzt | nicht genutzt |

Für Training gilt `R = max(scheduled_rounds, end_round)`. Unentschieden über alle Arten (einstimmig, geteilt, mehrheitlich) zählen nur im Entscheidungsmodell; der Art Markt gilt nur für Siege. Jede Zeile kommt in beiden Richtungen vor (Rot und Blau getauscht). Art Modelle bekommen die Merkmale des Siegers und des Verlierers in fester Reihenfolge und, beim Abbruch, die Runde.

### Merkmale (`feature_set_version` 1)

Für beide Kämpfer und als Differenz; jede Angabe mit Stand zum Kampfbeginn nach diesen Quellen:

| Gruppe | Merkmale | Quelle mit Stand |
|---|---|---|
| Rating | Wert und RD der Ebene, Differenz, Siegwahrscheinlichkeit nach Rating | `rating_snapshot.rating_before` dieses Kampfes |
| Bilanz | Kämpfe, Siege, Niederlagen, Anteil Siege und Niederlagen durch Abbruch, Serie der letzten 5 (gewichtet), mittleres Rating der bisherigen Gegner, `incomplete_history` | gezählte frühere Kämpfe; Gegnerwerte aus `rating_before` jener Kämpfe; ist `record_before` der Aufstellung größer als die gezählten Kämpfe, gilt `record_before` für die Zahlen und `incomplete_history = 1` |
| Aktivität | Tage seit dem letzten Kampf, Kämpfe in den letzten 12 Monaten | gezählte frühere Kämpfe |
| Körper | Alter (Mitte des Geburtszeitraums), Größe, Reichweite, Auslage, Paarung der Auslagen | Geburtszeitraum am Kampftag; Größe, Reichweite, Auslage gelten als zeitlich fest |
| Kampf | Ebene, Altersklasse, Geschlecht, Gewichtsklasse (Rang), `R`, Rundenlänge, Titelkampf, Heimatland | Kampf selbst (`ruleset`, `bout`, `bout_title`), `fighter.nationality` gegen `event.country` |
| Eigene Kennzahlen | Schläge je Minute, gelandete und kassierte Power je Minute, Trefferquote Jab und Power, abgewehrter Anteil, Druckanteil, Abfall über die Runden, Knockdowns je Kampf, Zahl analysierter Kämpfe | frühere Kämpfe mit `corners_confirmed`, gleich wann analysiert |
| Nur Abbruchmodell | Runde r, r geteilt durch `R` | Zustand während des Kampfes (etwa frühere Knockdowns) kommt erst mit Spec G |

`fighter.record` (die aktuelle Bilanz) wird für vergangene Kämpfe nie genutzt, nur für angesetzte. Eigene Kennzahlen früherer Kämpfe stammen aus Analysen, die oft erst später liefen; das ist gewollt (sie beschreiben vergangene Kämpfe und verraten nichts über diesen), und der Bericht nennt den Anteil der Kämpfe mit solchen Werten. Fehlende Werte: Ersatz durch den Median des Trainingszeitraums plus Fehlmarke je Gruppe.

### Gründe

Beitrag eines Merkmals zur Siegwahrscheinlichkeit von Rot: Koeffizient mal (Wert Rot minus Wert Blau) im Entscheidungsmodell und im Abbruchmodell, zusammengefasst nach der Ableitung der Siegwahrscheinlichkeit nach dem linearen Teil (zentrale Differenz). Die fünf größten Beträge erscheinen mit Richtung und einem Satz aus `explain_templates` (Merkmal → englischer und deutscher Satz mit Platzhaltern für die Werte beider Kämpfer).

### Auffrischen, tägliche Rechnung, letzte Prognose

- `prediction.recompute` (je Kampf entdoppelt; schreibt mit jeder neuen Prognose des angezeigten Modells in derselben Transaktion einen `tick` in den Partnerfeed, Spec 0010b) wartet auf die Sperre einer laufenden Ratingneuberechnung, rechnet die Prognose des angezeigten Modells und jedes Modells im Schattenbetrieb und schreibt je Modell eine neue Zeile, wenn sich irgendeine Marktwahrscheinlichkeit um mehr als 0,001 ändert oder die Modellversion neu ist.
- `prediction.daily` reiht täglich um 04:00 UTC `prediction.recompute` für alle angesetzten Kämpfe der nächsten 14 Tage ein (Merkmale wie Tage seit dem letzten Kampf ändern sich täglich).
- `prediction.close` wird beim Anlegen oder Ändern eines angesetzten Kampfes für den Kampfbeginn eingeplant (`event.start_at`, sonst 12:00 Ortszeit des Kampftags); er sperrt den Kampf, rechnet ein letztes Mal und setzt `is_closing` auf die neueste Prognose je Modell in derselben Transaktion.

### Datenmodell (Tabelle dieses Teilspecs)

`prediction` (unveränderlich bis auf `is_closing`)
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid | ja | |
| `bout_id` | uuid | ja | |
| `red_fighter_id`, `blue_fighter_id` | uuid | ja | Aufstellung zum Zeitpunkt der Rechnung; beim Lesen folgt die API `merged_into` |
| `corners_known` | bool | ja | |
| `model_name`, `model_version` | text, int | ja | `prefight_elo` (Teilspec Rating), `prefight_logit`, `prefight_gbm` |
| `feature_set_version`, `rating_version` | int | ja | |
| `as_of` | timestamptz | ja | Zeitpunkt der Rechnung |
| `inputs` | jsonb | ja | Merkmalswerte (für Nachweis und Rückblick) |
| `distribution_kind` | text | ja | `full` (alle Ausgänge) oder `winner_only` (`prefight_elo`) |
| `distribution` | jsonb | ja | gemeinsame Verteilung oder bei `winner_only` nur Sieg Rot, Unentschieden, Sieg Blau |
| `markets` | jsonb | ja | abgeleitete Märkte |
| `explanation` | jsonb | nein | fünf Gründe mit Herkunft (`model` oder `explain_model`) |
| `is_closing` | bool | ja | höchstens eine je Kampf und Modell (Teilindex) |
| `created_at` | timestamptz | ja | |

Index (`bout_id`, `model_name`, `created_at`). Angezeigt wird das Modell `display_prefight_model` aus `prognosis.toml`; die anderen laufen im Schatten mit und dienen dem Rückblick.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/bouts/{id}/prediction` | GET | `closing` (optional), `model` (optional, Standard das angezeigte) | Kämpfer Rot und Blau, `corners_known`, Verteilung, Märkte, Gründe, Modell, Version, Zeitpunkt, Herkunft | angemeldet | 404, 409 (Kampf ohne zwei Kämpfer) |
| `/api/v1/bouts/{id}/predictions` | GET | `model`, `cursor`, `limit` | Verlauf der gespeicherten Prognosen | angemeldet | 404 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Verteilung | `R` | `bout.scheduled_rounds`, sonst Regelwerk, sonst 6 Profi oder 3 Amateur mit `rounds_assumed` |
| Verteilung | Rot und Blau | aufgelöste Aufstellung (Spec 0002) |
| Merkmale | alle | Tabelle oben |
| Gründe | Beiträge | Koeffizienten aus `model.logistic.json`, Merkmalsunterschiede |
| Gründe | Sätze | `explain_templates` (Crate `prognosis`) |
| Kalibrierung | Temperatur, Siegkalibrierer | `calibration` in `model.json` |
| Letzte Prognose | Zeitpunkt | `event.start_at`, sonst 12:00 Ortszeit des Kampftags |
| Angezeigtes Modell | Name | `display_prefight_model` in `prognosis.toml` |

### Key invariants
- Die Verteilung summiert sich zu 1; jeder Markt ist eine Summe ihrer Teile.
- Tauschen von Rot und Blau tauscht die Prognose genau.
- Kein Merkmal nutzt Daten nach Kampfbeginn, außer den ausdrücklich als zeitlich fest genannten Körperwerten.

### Security model
Lesen für angemeldete Nutzer; Schreiben nur über Aufträge und Befehle.

### Critical test scenarios
- Summe und Märkte: zufällige Kämpfe, Verteilung summiert sich zu 1, alle Märkte konsistent, auch nach der Siegkalibrierung, verifies **AC-1**, **AC-2**.
- Neuer Kämpfer: Kämpfer ohne Daten bekommt eine Prognose mit Fehlmarken, verifies **AC-3**.
- Symmetrie: Ecken tauschen, Wahrscheinlichkeiten tauschen genau, verifies **AC-4**.
- Gründe: Summe der Beiträge erklärt die Abweichung der Siegwahrscheinlichkeit von der Grundrate; großer Ratingvorsprung erscheint unter den Gründen, verifies **AC-5**.
- Rückblick: Kalibrierfehler und Log Loss nach AC-6 im Bericht, verifies **AC-6**.
- Letzte Prognose: drei Rechnungen vor dem Kampf, die letzte ist `is_closing`; Verschiebung des Kampfes entfernt die Marke, verifies **AC-7**.
- Tempo: 1.000 Kämpfe in höchstens 20 s, verifies **AC-8**.
- Zeitstand: `fighter.record` mit späteren Kämpfen ändert die Merkmale eines vergangenen Kampfes nicht, verifies **AC-6**.
- Version 2: LightGBM ohne Gewinn im Rückblick bleibt im Schatten, verifies **AC-9**.

## Build plan

Slice 5:
1. Merkmale `feature_set_version` 1 mit Quellen nach Stand, Zeilen für das Training nach der Tabelle, Export als Parquet, satisfies **AC-3**, **AC-6**
2. Training der vier logistischen Teilmodelle mit zeitlicher Aufteilung und Temperatur, Export `logistic_json` mit Referenzwerten, satisfies **AC-6**
3. Auswertung in Rust, gemeinsame Verteilung, Märkte, Symmetrie, Gründe, optionale Siegkalibrierung, satisfies **AC-1**, **AC-2**, **AC-4**, **AC-5**, **AC-8**
4. `prediction` mit `prediction.recompute`, `prediction.daily`, `prediction.close`, Endpunkte, Tab „Forecast“ (12.16), satisfies **AC-7**
5. Bericht im Prüfstand und Umschalten von `prefight_elo` auf `prefight_logit`, wenn AC-6 erfüllt ist, satisfies **AC-6**

Danach: LightGBM Version 2 als ONNX im Schattenbetrieb, Umschalten nach AC-9, satisfies **AC-9**
