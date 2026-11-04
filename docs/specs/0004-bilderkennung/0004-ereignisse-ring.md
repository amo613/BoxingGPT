# 0004d. Kampfereignisse, Defensive und Ringkontrolle

## Summary

Neben den Schlägen erkennt BoxingGPT, was im Kampf passiert: Rundenbeginn und Rundenende, Knockdown, Anzählen, Clinch, Trennen und Unterbrechen durch den Ringrichter, Auslagewechsel und das Kampfende. Dazu findet ein Modell die Ringecken, damit die Position beider Kämpfer im Ring bekannt ist: Mitte, Seile oder Ecke, Abstand, wer vorwärts geht und Druck macht. Aus den Ergebnissen der Schläge entstehen Abwehrereignisse (Ausweichen, Blocken, Ablenken) und Konter. Für jede Runde und jeden Kämpfer gibt es feste Kennzahlen mit Videostellen als Beleg.

## Requirements

**User stories**:
- Als Analyst will ich Runden, Knockdowns und das Kampfende automatisch und richtig haben.
- Als Analyst will ich je Runde sehen, wer den Ring kontrolliert, wer Druck macht und wie gut jeder verteidigt, mit Sprung zu den Stellen.
- Als Prognosemodell will ich Knockdowns und Kampfzustand früh und verlässlich bekommen.

**Acceptance criteria**:
- **AC-1**: `bout-state` ordnet jede Sekunde einem Zustand zu (`fighting`, `break`, `paused`, `stoppage`, `other`); daraus entstehen `round_start`, `round_end` und `round_segment`, gestützt auf Gongzeiten und die geplante Rundenlänge. Die Rundenzahl stimmt in mindestens 95 % der Vergleichskämpfe mit dem offiziellen Ergebnis überein (Vergleich mit `bout_result.end_round` und den geplanten Runden aus Spec 0003; Vergleichskämpfe sind die Kämpfe der Kontrollmenge aus Spec F).
- **AC-2**: Ein `knockdown` entsteht, wenn beim Getroffenen mehr als die Füße den Boden berühren (Knie, Hand, Gesäß, Rücken) und das mindestens 1 s anhält oder der Ringrichter zu zählen beginnt; `t_video_s` ist der erste Bodenkontakt, `target_corner` der Niedergeschlagene, `actor_corner` der Gegner, wenn er in den 2 s davor einen Schlag geworfen hat, sonst leer. Mindestens 90 % der Knockdowns aus `bout_knockdown` (Spec 0003c) und der Kontrollmenge werden gefunden, mindestens 80 % der gemeldeten sind echt.
- **AC-3**: `standing_count` (Anzählen im Stand), `clinch` (Zeitspanne), `referee_break` und `referee_pause` (Zeitspanne mit Grund `other`, `doctor`, wenn eine zusätzliche Person den Getroffenen untersucht) werden erkannt; `stance_switch` entsteht, wenn sich die Auslage mindestens 3 s lang ändert. `warning` und `point_deduction` erkennt das Video nicht; sie kommen aus Handeingaben oder Quellen.
- **AC-4**: `bout_end` entsteht mit Runde und Zeit: bei Abbruch zum Beginn des Zustands `stoppage`, sonst am Ende der letzten Runde; die Methode kommt aus dem aufgelösten Ergebnis (Spec 0002), solange keines vorliegt `unknown`. Runde stimmt und Zeit liegt höchstens 5 s neben dem offiziellen Wert.
- **AC-5**: `ring-keypoints` findet die vier Ringecken (Pfostenköpfe oder Seilecken); daraus entsteht je Abschnitt eine Abbildung vom Bild auf den Ringboden. `ring_track` speichert für beide Kämpfer fünfmal je Sekunde die Position im Ring (0 bis 1 je Achse) und die Zone (`center`, `mid`, `ropes`, `corner`); ohne mindestens vier sichtbare Ecken in einem Abschnitt bleibt die Position leer statt geschätzt. Auf markierten Bildern stimmt die Zone in mindestens 85 %. Im Fernsehen sind selten alle vier Ecken im Bild; dort ist eine niedrige Abdeckung (`position_coverage`) zu erwarten und wird ausgewiesen, nicht ergänzt.
- **AC-6**: Für jeden gegnerischen Schlag entsteht ein `defense` Ereignis, wenn das wahrscheinlichste Ergebnis `blocked` oder `parried` ist (Art `block` oder `parry`) oder wenn bei `missed` der Kopf des Abwehrenden in den 0,3 s nach Beginn deutlich aus der Bahn geht (Art `slip`, `duck`, `roll`, `pull_back` nach Richtung); `responds_to` zeigt auf den Schlag. Ein Schlag eines Kämpfers innerhalb 1,0 s nach einem verfehlten, geblockten oder abgelenkten gegnerischen Schlag trägt `context.counter = true`.
- **AC-7**: Je Runde und Kämpfer liefert `GET /api/v1/bouts/{id}/stats` die Kennzahlen Version 2 dieses Teilspecs; `GET /api/v1/bouts/{id}/stats/lineage` zeigt für jede die Ereignisse oder Zeitspannen aus `ring_track`, aus denen sie entsteht, mit Sprungzeit ins Video.
- **AC-8**: Schläge im Clinch tragen `context.in_clinch = true`, Schläge an den Seilen `context.on_ropes = true` (Zone des Schlagenden oder des Getroffenen `ropes` oder `corner`).

## Decision

**Chosen option**: Ein Zustandsmodell je Sekunde für Runden und Unterbrechungen, Regeln auf Körperpunkten für Knockdown, Clinch und Ringrichter, ein kleines Ereignismodell für das Anzählen, ein Ringeckenmodell mit Abbildung auf den Boden für Positionen, Abwehr aus den Treffermodellergebnissen.

Kurze Begründung: Runden und Pausen sind über Sekunden stabil und lassen sich aus Personenzahl, Haltung und Ton sicher ablesen; Knockdown und Clinch sind körperlich klar beschrieben und brauchen kein eigenes Netz. Nur das Anzählen und Ringrichtergesten sind zu vielfältig für Regeln. Abwehr folgt fast vollständig aus dem Ergebnis des gegnerischen Schlags, so entsteht keine zweite, widersprüchliche Bewertung. Zweitbeste Wahl wäre ein gemeinsames Ereignismodell für alles gewesen; es braucht viele seltene Beispiele (Knockdowns) und wäre schwer zu prüfen.

## Feature design

### Kampfzustand (`bout-state`, ab Slice 4 in der Stufe `rounds`)

Eingang je Sekunde: Zahl der Personen im Ring, Abstand und Bewegung der Kämpfer, ob einer sitzt (Hüfte tief, Knie gebeugt, nahe einer Ecke, sofern die Ringabbildung da ist), Haltung des Ringrichters, Anteil der Abschnittsarten, Gongwert. Kleines Zeitfaltungsnetz mit 2 s Vorlauf, danach ein Vorwärtsfilter über ein Zustandsmodell (Hidden Markov Model) mit festen Übergängen und fester Verzögerung von 3 s; ein Rundenende ohne Gong braucht zusätzlich 20 s Pausenzustand (Zusagezeiten im Sammelspec). Runden: `fighting` Phasen zwischen zwei `break` Phasen; Grenzen rasten auf Gong (plus oder minus 3 s) und geplante Länge (plus oder minus 15 s). `round_override` (Teilspec Ablauf) geht immer vor.

### Knockdown, Clinch, Ringrichter

- **Bodenhöhe** je Abschnitt: aus der Ringabbildung, sonst als Linie unter den Knöcheln stehender Personen (laufend über die letzten 5 s). Alle Schwellen dieses Abschnitts stehen in `analysis.toml` und werden auf der Kontrollmenge eingestellt.
- **Sicherheit** regelbasierter Ereignisse: mittlerer Wert der beteiligten Körperpunkte im Fenster.
- **Knockdown**: Knie, Handgelenk, Hüfte oder Schulter des Kämpfers innerhalb 0,15 Rumpflängen über dem Boden für mindestens 1 s, oder Beginn des Zählens durch den Ringrichter (Ereignismodell); Ausrutscher ohne Zählen und ohne vorherigen Schlag in 2 s sind kein Knockdown.
- **Anzählen** (`event-classifier`): Ringrichter in höchstens 1,5 m vor einem stehenden Kämpfer, Arm bewegt sich im Takt, der Gegner ist weiter weg; Ereignis bei mindestens 3 s.
- **Clinch**: Boxen beider Kämpfer überlappen mit mindestens 0,3 (Schnittmenge durch Vereinigung) und ein Handgelenk liegt hinter dem Rumpf des Gegners, mindestens 1,0 s; Ende, wenn das 0,5 s nicht mehr gilt.
- **Trennen**: Ringrichter tritt während eines Clinch zwischen die Hüften beider Kämpfer.
- **Unterbrechung**: Zustand `paused` innerhalb einer Runde für mindestens 5 s.
- **Auslagewechsel**: Auslage (Teilspec Ablauf) wechselt und bleibt mindestens 3 s.
- **Kontext der Schläge**: Die Stufe `write` setzt `in_clinch` aus den `clinch` Spannen und `on_ropes` aus den Zonen in `ring_track`; beide sind spätestens 2 s nach dem Schlag bekannt.

### Ring und Positionen (Stufe `ring`)

- `ring-keypoints`: Heatmap Netz für vier Ringecken je Bild, trainiert auf 300 bis 500 Bildern aus verschiedenen Hallen (Claude markiert); Werte je Ecke.
- Abbildung: aus vier Ecken mit Wert ab 0,5; innerhalb eines Abschnitts geglättet und bei verdeckten Ecken aus dem letzten Bild fortgeführt; ein neuer Abschnitt beginnt neu.
- Position eines Kämpfers: Mitte zwischen beiden Knöcheln, sonst Mitte der Boxunterkante, abgebildet auf den Ringboden (0 bis 1 je Achse).
- Positionen werden kausal über 1 s gemittelt, bevor Zonen und Bewegungen bestimmt werden.
- Zonen: `corner` innerhalb 0,2 einer Ecke in beiden Achsen; `ropes` innerhalb 0,12 einer Seite; `center` im inneren Quadrat 0,3 bis 0,7; sonst `mid`.
- Abstände und Bewegungen messen die Kennzahlen in Rumpflängen der Kämpfer, nicht in Metern; so hängen sie weder von der Ringgröße noch von der Kamera ab.
- Eckpolster: Mit der Abbildung prüft `identity` ab Slice 4 zusätzlich, welche Gruppe zu Rundenbeginn in der roten Ecke steht (Methode `corner_pad`).

### Abwehr und Konter (Stufe `defense`)

- Abwehrart bei `missed`: Kopfweg relativ zur Schulterlinie und zur Schlagbahn in 0 bis 0,3 s: seitlich `slip`, nach unten `duck`, nach unten und seitlich `roll`, nach hinten `pull_back`; Mindestweg 0,15 Rumpflängen. Art und Bezug stehen in `context.defense_kind` und `context.responds_to` (Spec 0002a).
- Konter nach AC-6; der Konterschlag selbst ist ein normaler `strike` mit `context.counter`, gesetzt in `write` über die endgültige Schlagliste und die Ergebnisse.

### Kennzahlen Version 2 (Prädikate im Crate `domain`, `metric_version` 2)

Je Runde und Ecke, zusätzlich zu den Kennzahlen aus Spec 0002 und dem Teilspec Schläge:

| Kennzahl | Berechnung |
|---|---|
| `time_center_s`, `time_mid_s`, `time_ropes_s`, `time_corner_s` | Zeit in der Zone aus `ring_track` in `live_ring` Abschnitten |
| `position_coverage` | Anteil der Rundenzeit mit bekannter Position |
| `distance_mean_torso` | mittlerer Abstand der Hüftmitten in Rumpflängen |
| `in_range_share` | Anteil der Zeit mit Abstand höchstens 2,5 Rumpflängen |
| `forward_share`, `backward_share` | Anteil der Zeit, in der der Kämpfer den Abstand mit mehr als 0,4 Rumpflängen je Sekunde verkürzt beziehungsweise vergrößert und sich selbst bewegt (relativ zum Ringrichter oder Boden) |
| `pressure_share` | Anteil der Zeit, in der der Kämpfer vorwärts geht und der Gegner näher an den Seilen ist als er |
| `defended_share` | gegnerische Schläge mit `defense` Ereignis geteilt durch gegnerische Schläge |
| `evasions` | `defense` der Arten `slip`, `duck`, `roll`, `pull_back` |
| `blocks` | `defense` der Arten `block`, `parry` |
| `counters` | eigene Schläge mit `context.counter` |
| `clinch_s` | Summe der `clinch` Spannen |

Zonen und Druck beziehen sich auf die Zeit mit bekannter Position; ist `position_coverage` unter 0,5, liefern sie leer statt einer Zahl. Abstand und Bewegung brauchen keine Ringabbildung. Herkunft (Lineage): aufeinanderfolgende Positionen gleicher Zone mit Lücken bis 0,4 s bilden eine Zeitspanne mit Sprungzeit.

### Datenmodell (Tabelle dieses Teilspecs)

`ring_track`: `analysis_run_id`, `corner`, `t_video_s`, `x`, `y` (0 bis 1), `zone`, `confidence`; Primärschlüssel (`analysis_run_id`, `corner`, `t_video_s`). Nur Zeilen mit bekannter Position; unveränderlich wie Ereignisse. Etwa 36.000 Zeilen je Kampfstunde.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/bouts/{id}/stats` (Spec 0002) | GET | `round` | zusätzlich die Kennzahlen Version 2 | angemeldet | 404, 409 |
| `/api/v1/bouts/{id}/stats/lineage` (Spec 0002) | GET | `metric`, `corner`, `round` | zusätzlich Zeitspannen aus `ring_track` | angemeldet | 404, 422 |
| `/api/v1/bouts/{id}/ring-track` | GET | `round`, `step_s` (Standard 1,0, nächstgelegene Probe) | Positionen beider Kämpfer für die Ringkarte (12.14) | angemeldet | 404, 409 `no_current_run` |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Runden | Grenzen | `bout-state`, Gongzeiten, `bout.scheduled_round_length_s`, `round_override` |
| Knockdown | Bodenhöhe | Ringabbildung oder Knöchellinie |
| Knockdown | `actor_corner` | Gegner mit Schlag in den 2 s davor |
| Kampfende | Methode | aufgelöstes `bout_result` (Spec 0002), sonst `unknown` |
| Position | Ringkoordinaten | Abbildung aus `ring-keypoints` |
| Abstände | Maßstab | Rumpflänge der Kämpfer aus `pose` |
| Abwehr | Art | Ergebnis des gegnerischen Schlags oder Kopfweg |
| Kennzahlen | Zeitbasis | `round_segment`, `live_ring` Abschnitte, `ring_track` |

### Key invariants
- Positionen nur mit Abbildung aus mindestens vier Ecken; nie geschätzt.
- Jede Abwehr zeigt auf genau einen gegnerischen Schlag (Ausnahme nach Spec 0002a: Block ohne erkannten Schlag).
- `warning` und `point_deduction` entstehen nie aus dem Video.

### Security model
Lesen wie in Spec 0002; keine neuen Schreibwege außer über die Stufen.

### Critical test scenarios
- Runden: 20 Vergleichskämpfe, Rundenzahl in mindestens 19 richtig, verifies **AC-1**.
- Knockdown: 10 offizielle Knockdowns, mindestens 9 gefunden, Ausrutscher ohne Zählen kein Knockdown, verifies **AC-2**.
- Anzählen: Amateurkampf mit zwei Anzählungen, beide gefunden, verifies **AC-3**.
- Kampfende: Abbruch in Runde 3 bei 1:34, erkannt innerhalb 5 s, verifies **AC-4**.
- Ring: markierte Bilder aus drei Hallen, Zone in mindestens 85 % richtig; Abschnitt mit nur zwei sichtbaren Ecken liefert keine Position, verifies **AC-5**.
- Abwehr: geblockter Schlag ergibt `block` mit `responds_to`; Schlag 0,8 s danach trägt `counter`, verifies **AC-6**.
- Kennzahlen: Runde mit bekannter Position liefert alle Werte, Herkunft zeigt Zeitspannen; Runde mit Abdeckung 0,3 liefert leere Positionswerte, verifies **AC-7**.
- Kontext: Schlag im Clinch trägt `in_clinch`, verifies **AC-8**.

## Build plan

Slice 4:
1. `bout-state` mit Zustandsglättung, Runden aus dem Zustand, Kampfende, satisfies **AC-1**, **AC-4**
2. Knockdown, Clinch, Trennen, Unterbrechung, Auslagewechsel nach Regeln; `event-classifier` für das Anzählen, satisfies **AC-2**, **AC-3**, **AC-8**
3. `ring-keypoints`, Abbildung, Migration `ring_track`, Zonen, Eckpolster für `identity`, Endpunkt für die Ringkarte, satisfies **AC-5**, **AC-8**
4. Stufe `defense` mit Abwehr und Konter, satisfies **AC-6**
5. Kennzahlen Version 2 mit Herkunft, Tab „Ring“ (12.14), satisfies **AC-7**
