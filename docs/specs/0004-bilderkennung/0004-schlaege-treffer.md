# 0004c. Schläge, Treffer und Wucht

## Summary

Das volle Schlagmodell erkennt jeden Schlag mit Zeitpunkt, Hand, Technik (Jab, Cross, Haken, Aufwärtshaken, Überhand) und Ziel (Kopf oder Körper). Ein zweites Modell schätzt für jeden Schlag, ob er sauber trifft, teilweise trifft, geblockt, abgelenkt oder verfehlt wird, und gibt dafür Wahrscheinlichkeiten. Die Wucht entsteht zuerst aus einer nachvollziehbaren Formel (Handgeschwindigkeit, Reaktion des Getroffenen, Aufprallgeräusch), später aus einem gelernten Modell. Unsicheres zählt nur als geworfen, und Upload und Livebetrieb liefern dieselben Ergebnisse.

## Requirements

**User stories**:
- Als Analyst will ich für jeden Schlag Technik, Ziel, Ergebnis und Wucht sehen und die stärksten Schläge eines Kampfes anspringen.
- Als Prognosemodell will ich gelandete Schläge als Erwartungswert mit Unsicherheit bekommen, nie geraten.
- Als Livebetrieb will ich exakt dieselben Ereignisse wie beim Upload, nur später.

**Acceptance criteria**:
- **AC-1**: `strike-spotter` Version 2 liefert je Schlag Zeitpunkt, Hand (`lead_hand`, `rear_hand`), Technik und Ziel mit Sicherheit. Auf der Kontrollmenge (Spec F): Erkennung F1 ab 0,85 (Treffer gilt bei gleicher Ecke und Hand innerhalb 0,2 s), Hand richtig in mindestens 90 %, Technik Makro F1 ab 0,75, Ziel richtig in mindestens 85 %.
- **AC-2**: Die Messlatte für Schlagzahlen aus Feature 15 ist erfüllt: Die Zahl geworfener Schläge je Runde liegt in mindestens 8 von 10 Runden höchstens 15 % neben veröffentlichten Zahlen (gesamt, Jab und Power getrennt verglichen, wo vorhanden).
- **AC-3**: Ein simulierter Livebetrieb (die Arbeitskopie in Echtzeit Bild für Bild eingespeist) ergibt dieselben Ereignisse in derselben `seq` Reihenfolge wie der Upload; auf der CPU ausgeführt sind sie identisch, mit CoreML liegen Zeiten innerhalb eines Analysebildes und Wahrscheinlichkeiten und Wucht innerhalb 0,02.
- **AC-4**: Wird ein Video bei einer Zeit `c` abgeschnitten, ändern sich alle Ereignisse mit `t_video_s` höchstens `c` minus `L` ihrer Art nicht (Nachweis, dass keine Stufe weiter in die Zukunft schaut, als ihre Zusagezeit erlaubt).
- **AC-5**: `strike-outcome` liefert je Schlag Wahrscheinlichkeiten für `landed_clean`, `landed_partial`, `blocked`, `parried`, `missed`, `unknown` (Summe 1) und `p_landed`. Auf der Kontrollmenge: Fläche unter der Kurve für gelandet oder nicht ab 0,80, Kalibrierfehler (10 Stufen) höchstens 0,05 nach Temperaturskalierung.
- **AC-6**: Ein Schlag gilt in den Kennzahlen Version 2 nur dann für `landed_*`, wenn sein wahrscheinlichstes Ergebnis nicht `unknown` ist und diese höchste Wahrscheinlichkeit mindestens 0,40 beträgt; sonst zählt er nur als geworfen.
- **AC-7**: Jeder Schlag, dessen wahrscheinlichstes Ergebnis `landed_clean` oder `landed_partial` ist, bekommt eine Wucht von 0 bis 1 nach `impact_formula_v1` und die Stufe nach Spec 0002a; die Teilwerte stehen in `context.impact_parts`. Sonst bleibt die Wucht leer.
- **AC-8**: Die Wucht Messlatte aus Feature 15 ist erfüllt: Der auslösende Schlag eines Knockdowns (der letzte gelandete Schlag des Schlagenden in den 3 s davor) gehört in mindestens 8 von 10 Knockdowns zu den 5 % Schlägen mit der höchsten Wucht des Kampfes. Gemessen wird mit der Wucht ohne den Teil `stagger` (`impact_parts.no_stagger`) und auf anderen Knockdowns als denen, an denen die Gewichte eingestellt wurden.
- **AC-9**: Das gelernte Modell `impact` ersetzt die Formel erst, wenn es auf der Messlatte aus AC-8 mindestens gleich gut ist und auf zurückgehaltenen Wuchtbewertungen von Claude eine Rangkorrelation (Spearman) ab 0,6 erreicht.
- **AC-10**: `GET /api/v1/bouts/{id}/events?type=strike&order=impact_desc&limit=10` liefert die stärksten Schläge für den Tab „Strikes“ (Ansicht 12.13).
- **AC-11**: Die volle Kette ab Slice 4 (alle Stufen außer Abendaufnahmen) bleibt auf dem M5 Pro auf den drei Referenzvideos aus dem Teilspec Ablauf bei höchstens 1,0 mal ihrer Dauer.

## Decision

**Chosen option**: Ein Netz auf Körperpunkten für Erkennung, Hand, Technik und Ziel; ein getrenntes Treffermodell nur an erkannten Schlägen, das Körperpunkte, kleine Bildausschnitte und Ton nutzt; Wucht zuerst als Formel mit gespeicherten Teilwerten.

Kurze Begründung: Alle Merkmale sind relativ zum eigenen Körper oder zum Gegner und damit unabhängig von Schwenks und Zooms der Kamera. Technik und Ziel ergeben sich aus der Bahn der Hand relativ zum Gegner, dafür reichen Körperpunkte. Ob ein Schlag trifft, sieht man bei 30 fps selten im Kontaktbild selbst, sondern an den Folgen (Kopf schnellt weg, Ausschnitt um Kopf und Rumpf, Aufprallgeräusch); deshalb bekommt nur das Treffermodell Bildausschnitte und läuft nur an Kandidaten, was Rechenzeit spart. Die Formel macht Wucht sofort erklärbar und liefert die Merkmale, aus denen das spätere Modell lernt. Zweitbeste Wahl wäre ein gemeinsames Modell auf Bildausschnitten für alles gewesen; es braucht deutlich mehr Markierungen und Rechenzeit.

## Feature design

### Schlagmodell Version 2

- Gleiche Grundform wie Version 1 (Teilspec Ablauf), zusätzlich: Bahn beider Handgelenke relativ zu Kopf und Rumpf des Gegners in den 0,4 s nach Beginn, Ellbogenwinkel, Schulterdrehung.
- Ausgänge: Beginn je Kämpfer und Hand wie Version 1; am erkannten Beginn Technik (5 Klassen) und Ziel (2 Klassen) als Wahrscheinlichkeiten. Technik und Ziel des Ereignisses sind die wahrscheinlichsten; ihre Wahrscheinlichkeiten stehen in `context.technique_probs` und `context.target_probs`.
- Abgrenzungen nach Spec 0002a (etwa Aufwärtshaken gegenüber Haken bei 30 Grad zur Senkrechten).
- Training auf den Markierungen aus Spec F plus Startmarkierungen; reicht die Technik nicht an AC-1, kommt in Version 3 ein kleiner Zweig mit Ausschnitten um die Handschuhe dazu.
- Serien: `context.combo_index` zählt Schläge desselben Kämpfers mit Abständen unter 0,6 s (1, 2, 3 …); berechnet in `write` über die endgültige Schlagliste.

### Treffermodell (`strike-outcome`, Stufe `outcome`)

- Fenster: 0,3 s vor bis 0,6 s nach Beginn. Kontakt ist der Zeitpunkt des kleinsten Abstands vom Handgelenk zum Ziel (Kopfpunkte oder Rumpfmitte des Gegners) im Fenster.
- Eingänge: Körperpunkte beider Kämpfer (30 Hz), kleinster Abstand zum Ziel, Reaktion des Getroffenen (Verschiebung und Geschwindigkeit der Kopfpunkte relativ zu den Schultern), Deckungshaltung (Handgelenke vor dem Gesicht), vier Ausschnitte zu 96 Pixeln um Kopf und Rumpf des Gegners von Kontakt bis 0,3 s danach (kleines Bildnetz MobileNetV3 Small), Lautstärkespitze am Kontakt.
- Ausgang: sechs Wahrscheinlichkeiten nach Temperaturskalierung (Wert in `model.json`); `p_landed` = `landed_clean` plus `landed_partial`.
- Bilder: Im ersten Lauf entstehen die Ausschnitte im Strom; bei einem Neulauf ab `outcome` dekodiert die Stufe nur die Fenster 0,3 s vor bis 0,9 s nach jedem Schlagbeginn neu.
- Fehlt der Gegner im Bild oder hat er im Fenster keine brauchbare Haltung, ist `unknown` das Ergebnis mit Wahrscheinlichkeit 1.
- Das Modell lernt `unknown` aus Markierungen, die der Markierer als nicht entscheidbar gekennzeichnet hat (verdeckt, Rücken zur Kamera).

### Wuchtformel `impact_formula_v1` (Crate `domain`)

Nur für Schläge mit wahrscheinlichstem Ergebnis `landed_clean` oder `landed_partial`. Längen in Rumpflängen des Getroffenen, Zeiten ab Kontakt, alle Bewegungen relativ zum eigenen Körper oder zum Gegner (unabhängig von der Kamera).

| Teil | Berechnung |
|---|---|
| `speed` | Logistische Funktion von (Spitzengeschwindigkeit des Handgelenks relativ zur eigenen Hüfte in den 0,3 s nach Beginn minus laufender Median dieses Kämpfers) geteilt durch seine laufende mittlere absolute Abweichung |
| `head` | größte Verschiebung der Kopfpunkte relativ zur Schultermitte in 0 bis 0,3 s, geteilt durch 0,35, höchstens 1 |
| `body` | Zunahme des Abstands der Hüftmitte des Getroffenen zur Hüftmitte des Schlagenden in 0 bis 0,6 s, geteilt durch 0,5, höchstens 1 |
| `stagger` | 1, wenn in 0 bis 1,0 s die Hüfte relativ zu den Knöcheln um mehr als 0,25 absinkt oder ein Knie oder eine Hand den Boden berührt (aus `pose`); sonst 0 |
| `audio` | Logistische Funktion des Abstands der Lautstärkespitze am Kontakt vom laufenden Median der letzten 60 s in Standardabweichungen; 0 ohne Ton |

`roh = 0,30 × speed + 0,30 × head + 0,15 × body + 0,15 × stagger + 0,10 × audio`

`wucht = min(1, roh × w_technik × w_ziel × w_ergebnis)` mit `w_technik` 0,7 für `jab`, sonst 1,0; `w_ziel` 1,0 für Kopf, 0,85 für Körper; `w_ergebnis = (p_clean × 1,0 + p_partial × 0,6) ÷ (p_clean + p_partial)`.

Zusätzlich wird `no_stagger` (dieselbe Rechnung mit `stagger` = 0, Gewichte neu auf Summe 1 verteilt) gespeichert; daran wird AC-8 gemessen. Die Gewichte werden einmal an einem eigenen Satz von mindestens 10 Knockdowns eingestellt und an mindestens 10 anderen geprüft; jede Änderung ergibt eine neue Version (`impact_formula_v2` …), die im Ereignis unter `context.impact_formula` steht. Alle Fenster enden spätestens 1,6 s nach Beginn und bleiben in der Zusagezeit von 2,5 s. Die Wucht steht mit der Zusage des Schlags fest und ändert sich danach nicht.

### Gelernte Wucht (nach Slice 4)

Claude bewertet gelandete Schläge in drei Stufen (leicht, mittel, schwer); Knockdowns und Abbrüche geben starke Beispiele. Das Modell `impact` bekommt die Teilwerte der Formel plus die Ausschnitte und lernt eine Zahl von 0 bis 1. Es ersetzt die Formel nach AC-9; bis dahin läuft es nur zum Vergleich mit.

### Gleichheit von Upload und live

Alle Stufen sind als Folge von Verarbeitungsschritten mit begrenztem Puffer gebaut, die Bild für Bild weiterrücken und ein Ergebnis zur Zeit `t` erst festlegen, wenn `t + L` seiner Art erreicht ist (Sammelspec). Der Upload liest dieselben Schritte nur ohne Warten. Ein Prüfstand speist die Arbeitskopie im Echtzeittakt ein und vergleicht mit dem Upload (AC-3); ein zweiter schneidet Videos ab (AC-4).

### Datenmodell

Keine neuen Tabellen. Felder an `bout_event` (Spec 0002): `technique`, `target`, `outcome_probs`, `p_landed`, `impact`, `context` (`technique_probs`, `target_probs`, `combo_index`, `impact_parts`, `impact_formula`).

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/bouts/{id}/events` (Spec 0002) | GET | zusätzlich `order` (`time` Standard, `impact_desc`) | gültige Ereignisse | angemeldet | 404, 422 (unbekannte Ordnung) |
| `/api/v1/bouts/{id}/stats` (Spec 0002) | GET | | Kennzahlen Version 2 mit `landed_*` nach AC-6 | angemeldet | 404, 409 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Schlag | Technik, Ziel | wahrscheinlichste Klasse von `strike-spotter` |
| Schlag | Hand | Kanal des Beginns plus Auslage (Teilspec Ablauf) |
| Treffer | Kontakt | kleinster Abstand Handgelenk zu Ziel im Fenster |
| Treffer | Temperatur | `model.json` von `strike-outcome` |
| Wucht | Teilwerte | Körperpunkte (Stufe `pose`), Ton (Stufe `audio`) |
| Wucht | Kämpfermedian | laufend über die bisherigen Schläge dieses Kämpfers im Lauf bis zur Zusage |
| Kennzahl | gelandet zählbar | höchste Wahrscheinlichkeit und ihre Klasse |
| Stärkste Schläge | Reihenfolge | `impact` absteigend, dann `t_video_s` |

Hinweis zum Kämpfermedian: Median und mittlere Abweichung kommen aus den `n` bisherigen Schlägen dieses Kämpfers plus `max(0, 20 minus n)` Ersatzwerten aus der Verteilung der Kontrollmenge (in `analysis.toml`); so sind Upload und live gleich.

### Key invariants
- `outcome_probs` summieren sich zu 1; `p_landed` ist ihre Summe für gelandet.
- Wucht nur bei gelandetem wahrscheinlichstem Ergebnis; sonst leer.
- Kein Wert eines Ereignisses hängt von Daten nach `t + L` seiner Art ab.

### Security model
Keine neuen Endpunkte mit Schreibzugriff; Lesen wie in Spec 0002.

### Critical test scenarios
- Kontrollmenge: Erkennung, Hand, Technik, Ziel erreichen die Werte aus AC-1; Bericht vom Messstand (Spec F), verifies **AC-1**.
- Öffentliche Zahlen: 10 Runden mit CompuBox Werten, mindestens 8 innerhalb 15 %, verifies **AC-2**.
- Livevergleich: ein Fernsehkampf im Echtzeittakt gegen Upload, gleiche Ereignisse, verifies **AC-3**.
- Abschneiden: Video bei mehreren Zeiten abschneiden, Ereignisse davor unverändert, verifies **AC-4**.
- Treffer: Kalibrierkurve und Fläche unter der Kurve auf der Kontrollmenge, verifies **AC-5**.
- Unsicher: Schlag mit höchster Wahrscheinlichkeit 0,35 zählt geworfen, nicht gelandet, verifies **AC-6**.
- Wucht: Schlag mit `missed` hat keine Wucht; gelandeter Schlag hat Teilwerte in `context`, verifies **AC-7**.
- Knockdowns: 10 Knockdowns außerhalb des Einstellsatzes, mindestens 8 auslösende Schläge mit `no_stagger` in den oberen 5 %, verifies **AC-8**.
- Kamera: derselbe Schlag in einem Schwenk und ohne Schwenk ergibt Wucht innerhalb 0,05, verifies **AC-7**.
- Stärkste Schläge: Reihenfolge nach Wucht, verifies **AC-10**.

## Build plan

Slice 4:
1. `strike-spotter` Version 2 mit Technik und Ziel auf den Markierungen aus Spec F; Export, Messung nach AC-1 und AC-2, satisfies **AC-1**, **AC-2**
2. Stufe `outcome` mit `strike-outcome`, Temperaturskalierung, Kennzahlen Version 2 für gelandet, satisfies **AC-5**, **AC-6**
3. `impact_formula_v1` im Crate `domain` mit Teilwerten, Einstellung an den Knockdowns der Kontrollmenge, satisfies **AC-7**, **AC-8**
4. Prüfstände für Livevergleich und Abschneiden; Tempomessung der vollen Kette, satisfies **AC-3**, **AC-4**, **AC-11**
5. Ordnung `impact_desc` am Ereignisendpunkt und Tab „Strikes“ (12.13), satisfies **AC-10**

Danach: Wuchtbewertungen durch Claude sammeln, Modell `impact` trainieren und nach AC-9 entscheiden, satisfies **AC-9**
