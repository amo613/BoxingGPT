# BoxingGPT — Produkt- und Technikkonzept

Version 0.1 · Stand 26.10.2026 · Status: abgestimmter Entwurf, Grundlage für `/scope` → `/architect` → `/audit` → `/develop`

Grundlagen-Recherchen: [Hooper-Teardown](../research/hooper-teardown.md) · [Hooper-Firma](../research/hooper-company.md) · [Boxen: Markt & Machbarkeit](../research/boxing-landscape.md)
Referenz für Live-Pricing: eigenes Projekt `TikTok-Battle-Bet` (`packages/domain/src/rating/elo.ts`, `packages/domain/src/pricing/model.ts`).

Zahlen mit „≈“ oder „Schätzung“ sind nicht gemessen und werden in Phase 0 überprüft.

---

## 0. Zusammenfassung

BoxingGPT macht aus einem ganz normalen Kampfvideo (Upload, Handy-Livestream oder Veranstalter-Kamera) **Kampfdaten auf Schlag-Ebene** für beide Kämpfer und rechnet daraus **kalibrierte Wahrscheinlichkeiten**: wer gewinnt, ob und wann es einen KO gibt, wie der Kampf endet. Und zwar vor dem Kampf und **live während jeder Runde**. Darauf bauen auf:

1. **Kämpferprofile** wie BoxRec, aber mit echten Leistungsdaten (Runden, Stärken, Schwächen, Verlauf).
2. **Events & Streaming** für Veranstalter (Profi und Amateur, Jugend eingeschlossen, Stand 29.10.2026), gratis oder gegen Gebühr.
3. **Ein B2B-Datenfeed** (Statistiken, Wahrscheinlichkeiten, Marktstatus) an einen lizenzierten Wettanbieter.

Reihenfolge: **zuerst das Vision-Modell und die ML-/Prognoseschicht**, offline auf öffentlich verfügbaren Kämpfen trainiert und gemessen. Danach Live-Betrieb, danach Plattform. Boxen zuerst, später Kickboxen, MMA, Bare-Knuckle.

Kernidee der Technik: **Kein LLM im kritischen Pfad.** Wahrnehmung über kleine, effiziente Vision-Modelle (Pose statt schwerer Video-Transformer), Statistik als normaler Code, Prognose mit klassischem, kalibriertem ML und geschlossenen Formeln, die in Mikrosekunden rechnen.

---

## 1. Ziele und Nicht-Ziele

### Ziele
| # | Ziel | Kurzbeschreibung |
|---|---|---|
| Z1 | Automatische Erkennung der Kämpfer | Veranstalter legt Kampf an und wählt die Kämpfer aus der Datenbank. Das System ordnet sie im Video den Ecken zu und verfolgt sie über den ganzen Kampf. |
| Z2 | Volle Kampfstatistik + Prognosen | Schläge (Typ, Hand, Ziel, Ergebnis), Defensive, Ringkontrolle, Runden. Daraus Sieg-, Methoden- und Runden-Wahrscheinlichkeiten, vor und während des Kampfes. |
| Z3 | Wett-Fähigkeit (langfristig) | Kalibrierter Live-Feed (Wahrscheinlichkeiten + Sperrsignale) für einen lizenzierten Wettanbieter. Profi **und** Amateur; Jugendkämpfe ohne eigene Märkte, im Feed nur mit Altersstatus gekennzeichnet (Stand 29.10.2026). |
| Z4 | Kämpferprofile | BoxRec-artige Profile mit echten Statistiken, guten/schlechten Runden, Formkurve, kommenden Kämpfen. |
| Z5 | Events, Streaming, Erlöse | Veranstalter streamen über unsere App (Handykamera) oder RTMP/SRT. Mehrere Einnahmequellen, aufgeteilt zwischen Plattform, Veranstalter und Kämpfern. |

### Nicht-Ziele (bewusst ausgeschlossen)
- **Keine Wetten auf Jugendkämpfe auf der eigenen Plattform** (Stand 29.10.2026, ersetzt den früheren vollständigen Ausschluss). Training, Statistik, Profile, Streaming, API und Feed schließen Jugendkämpfe ein; der Feed gibt den Altersstatus nur als Information mit, ohne Sperre für externe Nutzer.
- **Keine Gesichtserkennung.** Identität kommt aus Kampfkarte + Eckenfarbe + Tracking.
- **Kein LLM im Live- oder Quotenpfad.** LLM-artige Dienste (z. B. TypeSafe „Jev“) höchstens für unscharfe Nebenentscheidungen (Abschnitt 8.6).
- **Keine eigene Kamera-Hardware.** Handy oder vorhandene Veranstalter-Kamera.
- **Die Datenfirma nimmt keine Wetten an.** Das macht der separate Lizenznehmer. Auf der Liveseite der Plattform können Zuschauer trotzdem direkt wetten (Stand 29.10.2026): Quoten und Wettschein erscheinen dort, angenommen wird die Wette vom lizenzierten Wettpartner. Zusätzlich bekommen Wettanbieter Feed und APIs.
- **Wetten werden nie auf unsere CV-Daten abgerechnet**, sondern auf das offizielle Ergebnis. CV-Daten dienen der Statistik und dem Live-Pricing.

---

## 2. Firmen-, Rollen- und Erlösmodell

```
          ┌──────────────────── Datenfirma (BoxingGPT) ─────────────────────┐
Video ──► │ Vision-Pipeline → Ereignisse → Statistik → Rating/Prognose/Feed │ ──► Lizenz/Feed ──► Wettfirma (Panama-Lizenz)
          │ Plattform: Profile · Events · Streaming · Fan-App               │                      nimmt Wetten an, setzt Marge
          └─────────────────────────────────────────────────────────────────┘
               ▲ Kämpfer- & Kampfdaten         ▲ Streams, Kampfkarten
          Kämpfer · Trainer             Veranstalter (Profi/Amateur)
```

| Rolle | Gibt | Bekommt |
|---|---|---|
| Veranstalter | Kampfkarte, Stream/Kamera, Event-Daten | Streaming-Plattform, Ticket/PPV-Erlöse, Gebührenanteil, Highlights, Statistiken |
| Kämpfer | Profil-Pflege, kommende Kämpfe, Verifikation | Profil mit echten Stats, Highlights, Anteil an Streaming-/Datenerlösen |
| Fans | Aufmerksamkeit, PPV, ggf. Abo | Live-Stats, Prognosen, Highlights, Profile |
| Wettfirma | Lizenzgebühr/Umsatzanteil | Live-Feed (Wahrscheinlichkeiten, Sperrsignale, Ereignisse) |
| Plattform (wir) | Technik, Daten, Modelle | Datenlizenzen, Streaming-Anteil, Gebührenanteil, Abos |

**Erlösquellen:** (1) B2B-Datenlizenz/Feed, (2) Streaming (PPV, Abo oder gratis + Werbung), (3) Gebührenanteil aus Wetten (Plattform, Veranstalter), (4) Pro-Abos für Kämpfer/Trainer (Analyse, Exporte), (5) Integritäts-Monitoring als B2B-Produkt.

**Kämpfer-Vergütung:** über Streaming- und Datenerlöse, **nicht** über Einsätze. Ob Kämpfer zusätzlich einen Anteil an den Wettgebühren *ihrer eigenen* Kämpfe erhalten, ist offen (Integritäts-Hinweis in Abschnitt 12).

---

## 3. Leitprinzipien

1. **Worst-Case zuerst.** Die Pipeline muss mit 25/30 fps, starker YouTube-Kompression, schrägen Winkeln, TV-Schnitten, Einblendungen und Zeitlupen-Replays klarkommen. 60 fps verbessern die Ergebnisse, Voraussetzung sind sie nicht.
2. **Ein Modell für offline und live.** Alle Modelle sind *kausal mit festem Vorlauf* (z. B. 0,5–1 s Puffer). Was im Upload funktioniert, funktioniert identisch im Livestream.
3. **Billig zuerst.** Pose-basierte Modelle für den Dauerbetrieb, schwere Bildmodelle nur an Kandidaten-Momenten (Hoopers „Clip Inference“-Prinzip). Große Modelle nur offline als „Lehrer“ zum Vor-Labeln.
4. **Ehrliche Unsicherheit.** Jedes Ereignis trägt eine Konfidenz. Was unsicher ist, wird nicht als „gelandet“ gezählt (Hoopers Prinzip: lieber ausblenden als raten).
5. **Kalibrierung vor Genauigkeit.** Eine 70-%-Prognose muss in 70 % der Fälle eintreten. Gemessen mit Log-Loss, Brier-Score und Kalibrier-Buckets, wie im TikTok-Projekt.
6. **Alles ist nachvollziehbar.** Jede Zahl lässt sich auf Ereignisse und deren Videozeitpunkt zurückführen (wichtig für Streitfälle und Integrität).
7. **Herkunft an jedem Datensatz.** Quelle, Abrufzeit, Lizenzstatus, Verifikationsstufe.
8. **Disziplin-neutral modellieren.** Taxonomie und Regelwerk sind von Anfang an so gebaut, dass Kickboxen, Muay Thai, MMA und Bare-Knuckle ohne Umbau dazukommen.
9. **Lokal zuerst.** Entwicklung und Phase 0/1 laufen auf dem M5 Pro (48 GB). Cloud-GPUs nur für Lastspitzen.

---

## 4. Systemüberblick

```
 QUELLEN                     INGEST / VORVERARBEITUNG              VISION (Python)                         DATEN & MODELLE                      AUSGÄNGE
 ─────────                   ────────────────────────              ───────────────                         ───────────────                      ────────
 Öffentliche Videos ──┐      Decode, Zeitbasis (Sekunden)          Ring-Kalibrierung                       Event-Store (append-only)            Kämpferprofile
 Uploads (VOD)  ──────┼────► Schnitt-/Replay-/Overlay-Erkennung ─► Personen-Detektion + Tracking ────────► Statistik-Schicht (Code) ──────────► Event-/Fight-Seiten
 Handy-App (Live) ────┤      „Live-Ringansicht?“-Filter            Ecken-Zuordnung (rot/blau)              Rating (Elo/Glicko)                  Live-Stats-Overlay
 RTMP / SRT (Live) ───┘      Setup-Check (nur App)                 Pose (2D)                               Pre-Fight-Modell                     B2B-Feed (WS/API)
                             │                                     Schlag-Spotting                         In-Play-Modell (µs pro Event)        Integritäts-Monitor
                             └─► Zuschauer-Auslieferung (CDN)      Treffer-Bewertung (nur Kandidaten)      Kalibrierung / Backtests             Highlights
                                                                   Kampfereignisse (Runde, KD, Clinch)
```

Live und offline teilen sich Vision, Event-Store, Statistik und Modelle. Im Live-Fall wird das Kamerasignal **beim Eingang** abgegriffen (vor der CDN-Verteilung), damit unsere Daten schneller sind als der Zuschauer-Stream.

---

## 5. Vision-Pipeline

### 5.0 Eingangsqualität und Setup-Check

| Quelle | Typisch | Besonderheiten |
|---|---|---|
| TV-Übertragung / offizielle Uploads (Profi) | 25–60 fps, 720p–1080p, mehrere Kameras | Schnitte, Replays (Zeitlupe!), Grafiken, Nahaufnahmen, Publikum |
| Amateur-Uploads (Verbände, Vereine) | 25–30 fps, oft eine feste Kamera, schwankende Qualität | Kamera manchmal handgeführt, Zoom, schlechtes Licht |
| Unsere Handy-App | 1080p, 30 oder 60 fps, fester Standpunkt | Wir können das Setup erzwingen |
| Veranstalter-Kamera via RTMP/SRT | wie TV, oft eine Hauptkamera | Live, Latenz zählt |

**Setup-Check in unserer App** (Lehre aus Hooper: ein winziges On-Device-Modell erzwingt gute Eingangsdaten):
- Kleiner Detektor (Ringpfosten, Seile, Ringboden) live auf dem Handy.
- Prüft: ganzer Ring bzw. Kampfbereich im Bild, Kamerahöhe/-winkel (über Ringpfosten-Geometrie), Querformat, Auflösung/fps, Akku, Speicher, Gerät ruhig (Gyroskop).
- Startknopf erst aktiv, wenn alles grün ist. Empfehlung: 1080p60, erhöhte Position an einer neutralen Ecke bzw. Ringseite.

### 5.1 Vorverarbeitung
- **Zeitbasis in Sekunden** (Presentation Timestamps), nicht in Frames. Variable Bildraten und 25/30/50/60 fps laufen so durch dieselben Modelle.
- **Schnitterkennung** (Shot Boundaries): jeder Kamerawechsel startet ein neues Segment, Tracking und Ring-Kalibrierung werden dort neu verankert.
- **Replay-Erkennung**: Zeitlupe, eingeblendete Replay-Wipes und doppelte Inhalte erkennen und ausschließen (sonst werden Schläge doppelt gezählt).
- **Ansichts-Klassifikator** „Live-Ringansicht ja/nein“: Publikum, Interviews, Nahaufnahmen und Grafiken fließen nicht in die Statistik.
- **Overlay-Masken**: Scoreboard, Uhr, Senderlogo. Die eingeblendete Rundenuhr ist zusätzlich ein nützliches Signal (Text erkennen).
- **Audio-Spur** wird separat verarbeitet: Gong (Rundenbeginn/-ende), Aufprallgeräusche (Hinweis auf Kontakt), Ringrichter-Zählen.

### 5.2 Ring-Kalibrierung
- Erkennen der 4 Ringpfosten bzw. Seilecken und der Ringbodenkanten → **Homographie** Bild ↔ Ringboden.
- Bei bewegter Kamera pro Segment neu bzw. fortlaufend nachgeführt.
- Ergebnis: Positionen der Kämpfer im Ring (Mitte, Seile, Ecke), Distanz, Vorwärts-/Rückwärtsbewegung, „Ringkontrolle“.

### 5.3 Personen-Detektion und Tracking
- Detektor für Personen im Ring mit Rollen: **Kämpfer**, **Ringrichter**, **Sonstige** (Sekundanten in der Pause, Ringarzt, Ringsprecher, Ring-Girl).
- Tracker (ByteTrack/BoT-SORT) mit Wiedererkennung nach Verdeckung und nach Schnitten (Erscheinungsmerkmale: Hosen-/Handschuhfarbe, Statur).
- Ringrichter-Erkennung über Kleidung (meist Hemd + Fliege bzw. Uniform) und Verhalten (trennt, zählt).

### 5.4 Ecken-Zuordnung und Kämpfer-Identität (Z1)
1. Veranstalter legt den Kampf an: **Rot = Kämpfer X, Blau = Kämpfer Y** (Auswahl aus unserer Datenbank).
2. Das System ordnet die zwei Kämpfer-Tracks den Ecken zu über: Farbe von Handschuhen/Hose/Trikot (Amateur: rot/blau vorgeschrieben), Startecke bei Rundenbeginn, Auslage (Rechts-/Linksausleger) und Statur als Zusatzsignal.
3. Bestätigung durch den Operator mit einem Klick („Ist Rot dieser Kämpfer?“). Bei Uploads optional, im Live-Betrieb Pflicht.
4. **Keine Gesichtserkennung, keine biometrische Datenbank.** Über Kämpfe hinweg wird die Identität über das Profil verknüpft, nicht über das Gesicht.

### 5.5 Pose
- 2D-Pose pro Kämpfer: RTMPose/RTMO (Apache-2.0), 17 Körper-Keypoints + abgeleitete Handschuh-Zentren (Handgelenk + Unterarm-Richtung), später optional Hand-/Handschuh-Keypoints.
- Zeitliche Glättung, Verdeckungs-Handling (unsichere Keypoints werden markiert, nicht geraten).
- Optional später: 3D-Lifting für Schlagwinkel und Reichweite.

### 5.6 Schlag-Erkennung (Spotting)
- **Eingabe:** Pose-Sequenzen beider Kämpfer (relativ zueinander), Handschuh-Trajektorien, optional kleine Bildausschnitte um die Handschuhe.
- **Ausgabe pro Schlag:** Zeitpunkt (Beginn, Streckung/Kontaktmoment, Ende), Kämpfer, Hand (Führhand/Schlaghand), **Technik** (Jab, Cross, Hook, Uppercut, Overhand), **Ziel** (Kopf/Körper), Konfidenz.
- **Modellfamilie:** zeitliche Faltungsnetze bzw. Graph-Netze auf Pose-Sequenzen (ST-GCN/PoseC3D-Stil) mit Spotting-Kopf (E2E-Spot/ActionFormer-Stil), kausal mit festem Vorlauf.
- **Robust gegen 30 fps:** Training auf gemischten Bildraten, zeitliche Augmentierung (Frames weglassen, Geschwindigkeit ändern). Ein Schlag dauert ≈ 150–300 ms, also 4–9 Frames bei 30 fps. Das reicht für „geworfen + Typ“.

### 5.7 Treffer-Bewertung (nur an Kandidaten)
- Läuft nur dort, wo 5.6 einen Schlag gefunden hat. Das spart > 90 % Rechenzeit (Schätzung).
- **Merkmale:** Bildausschnitt um den Kontaktmoment (wenige Frames davor/danach), Pose-Reaktion des Getroffenen (Kopf schnellt zurück, Rumpf dreht, Schritt zurück), Handschuh-zu-Kopf/Körper-Abstand über die Zeit, Deckungshaltung, **Audio-Aufprall**.
- **Ausgabe:** `landed_clean` · `landed_partial` · `blocked` · `parried` · `slipped/missed` · `unknown`, jeweils mit Wahrscheinlichkeiten.
- Bei 30 fps fällt der Kontaktmoment (20–30 ms) meist zwischen zwei Frames. Das Modell bewertet deshalb die **Folgen** des Schlags, wie ein Mensch am Fernseher.
- Unsicher (`unknown` oder Konfidenz unter Schwelle) → zählt als **geworfen**, nicht als gelandet. Statistiken zeigen gelandete Schläge als Erwartungswert ± Unsicherheit.

### 5.8 Defensive, Bewegung, Ringkontrolle
- Ausweichen (Slip, Duck, Roll, Pull-back), Blocken, Kontern (Schlag innerhalb kurzer Zeit nach gegnerischem Schlag).
- Vorwärts-/Rückwärtsanteil, Zeit an den Seilen/in der Ecke, Ringmitte, Distanz, Druck-Index.
- Auslage und Auslagewechsel.

### 5.9 Kampfereignisse
| Ereignis | Signale | Live-Bestätigung |
|---|---|---|
| Rundenbeginn / -ende | Gong (Audio), Kämpfer verlassen/erreichen Ecken, eingeblendete Uhr | Operator |
| Knockdown | Körper berührt Boden mit mehr als den Füßen, Ringrichter zählt | Operator (sperrt Markt sofort automatisch) |
| Anzählen (Standing Count, Amateur) | Ringrichter-Haltung/Gesten, Kämpfer steht | Operator |
| Clinch / Break | Überlappende Körper, Arme umschlungen, Ringrichter trennt | – |
| Ringrichter-Unterbrechung | Ringrichter tritt zwischen die Kämpfer | Operator |
| Punktabzug / Verwarnung | schwer visuell erkennbar | Operator-Eingabe |
| Cut / Ringarzt | Arzt im Ring, Unterbrechung | Operator |
| Kampfende (KO, TKO, Aufgabe, Abbruch) | Ringrichter winkt ab, Ecke wirft Handtuch, Kämpfer bleibt liegen | Operator + offizielles Ergebnis |

Offizielle Ereignisse (Knockdown, Abzug, Kampfende) werden im Live-Betrieb **vom Operator bestätigt**. Die CV-Erkennung löst die Marktsperre sofort aus, die Bestätigung gibt den Markt wieder frei.

### 5.10 Ausgabe: Event-Stream
Jedes Ereignis ist ein unveränderlicher Datensatz mit Video-Zeitpunkt, Konfidenz und Modellversion. Beispiel (Schema-Entwurf):

```json
{
  "id": "evt_01J...",
  "bout_id": "bout_8812",
  "seq": 1842,
  "type": "strike",
  "t_video_s": 431.27,
  "round": 3,
  "t_round_s": 71.4,
  "actor": "red",
  "limb": "rear_hand",
  "technique": "hook",
  "target": "head",
  "outcome": { "landed_clean": 0.62, "landed_partial": 0.18, "blocked": 0.11, "missed": 0.09 },
  "confidence": 0.91,
  "source": { "kind": "model", "model": "strike-spotter@0.3.1", "pipeline_run": "run_77" },
  "evidence": { "segment_id": "seg_19", "frames": [12938, 12946] }
}
```

### 5.11 Bausteine und Lizenzen

| Aufgabe | Kandidaten (kommerziell nutzbar) | Lizenz |
|---|---|---|
| Personen-Detektion | RT-DETR, D-FINE, YOLOX | Apache-2.0 |
| Pose | RTMPose / RTMO (MMPose), rtmlib (ONNX-Laufzeit), ViTPose | Apache-2.0 |
| Tracking | ByteTrack, BoT-SORT | MIT |
| Aktionserkennung auf Pose | PoseC3D / ST-GCN (MMAction2) | Apache-2.0 |
| Zeitliche Lokalisierung | ActionFormer, TriDet | MIT |
| Spotting | E2E-Spot | BSD-3 |
| Annotation | CVAT / Label Studio | MIT / Apache-2.0 |

**Lizenzfallen:** Ultralytics YOLO (AGPL-3.0 ohne gekaufte Lizenz), AlphaPose, Meta Sapiens, originales VideoMAE (nicht-kommerziell), Olympic-Boxing-Datensatz auf Kaggle (nicht-kommerziell). Vor jeder Übernahme Lizenz der **Gewichte** prüfen, nicht nur des Codes.

### 5.12 Rechenbudget (Schätzungen, in Phase 0 zu messen)
- Detektion + Pose für 2–3 Personen: M5 Pro ≈ 30–100 fps; eine Cloud-GPU (L4-Klasse) schafft mehrere Livestreams parallel.
- Schlag-Spotting auf Pose: vernachlässigbar (kleine Netze auf Keypoint-Folgen).
- Treffer-Bewertung: nur an Kandidaten, ≈ 100–150 Schläge pro Profi-Runde (beide Kämpfer).
- Ziel: **deutlich unter 1 € Rechenkosten pro Kampfstunde** im Cloud-Betrieb.

---

## 6. Ereignis-Taxonomie und Datenmodell

### 6.1 Technik-Hierarchie (disziplin-neutral)
```
Strike
├─ limb: lead_hand | rear_hand | lead_leg | rear_leg | lead_knee | rear_knee | lead_elbow | rear_elbow | head
├─ technique (Boxen): jab | cross | hook | uppercut | overhand        (später: Kicks, Knie, Ellbogen, Spinning …)
├─ target: head | body | (später: leg)
├─ outcome: landed_clean | landed_partial | blocked | parried | missed | unknown   (Wahrscheinlichkeiten)
├─ context: lead | counter | combo_position | in_clinch | on_ropes
└─ rollup: jab | power   (CompuBox-kompatibel: alles außer Jab = Power)
```

### 6.2 Kernentitäten
| Entität | Wichtige Felder |
|---|---|
| **Fighter** | Name, Aliase, Geburtsdatum (Ü18-Prüfung), Nationalität, Auslage, Größe, Reichweite, Gewichtsklassen, Status (Profi/Amateur), Verein/Gym, externe IDs (Wikidata, Verbände, ggf. BoxRec), Verifikationsstufe |
| **Organization** | Veranstalter, Verband, Kommission, Gym |
| **Event** | Datum, Ort, Veranstalter, Stream(s), Status (geplant/live/beendet) |
| **Bout** | Event, Rot/Blau-Kämpfer, Ruleset, Gewichtsklasse, Titel, geplante Runden, Status, offizielles Ergebnis (Methode, Runde, Zeit) |
| **Ruleset** (versioniert) | Disziplin, Profi/Amateur, Rundenzahl/-länge, Pausenlänge, Wertungssystem (10-Punkte-Must), Anzahl Punktrichter, 10-10 erlaubt?, Standing Count, 3-Knockdown-Regel, offene Wertung, Verband/Kommission |
| **VideoAsset / Stream** | Quelle, URL/Ingest, fps, Auflösung, Herkunft & Lizenzstatus, Segmente |
| **Track / Participant** | Rolle (rot/blau/Ringrichter/Sonstige), Zuordnung zum Fighter, Bestätigung |
| **Event-Typen** | StrikeEvent, DefenseEvent, ClinchSegment, KnockdownEvent, RefereeAction, RoundBoundary, BoutEnd |
| **RoundStats** | abgeleitet: Zahlen pro Runde und Kämpfer (versionierte Metrik-Definitionen) |
| **Scorecard** | offiziell (Punktrichter, je Runde) und von uns vorhergesagt |
| **Rating** | Wert, Unsicherheit, Historie pro Kämpfer (getrennt/gekoppelt Amateur ↔ Profi) |
| **Prediction / MarketSnapshot** | Zeitpunkt, `seq` (wie `tick_id` im TikTok-Projekt), Wahrscheinlichkeiten je Markt, Status (offen/gesperrt/geschlossen), Modellversion |
| **Provenance** | Quelle, Abrufzeit, Lizenz, Verifikationsstufe, Bearbeiter, an jedem Stammdatensatz |

---

## 7. Statistik-Schicht

Normaler, getesteter Code auf dem Event-Store. Kein ML. Jede Metrik hat eine versionierte Definition.

**Pro Runde und Kämpfer:** Schläge geworfen/gelandet (gesamt, Jab, Power, je Technik, Kopf/Körper), Trefferquote, Plus/Minus (gelandet − kassiert), Schläge pro Minute, Kombinationen (Länge, Häufigkeit), Konter, Defensive (ausgewichen, geblockt, Treffer kassiert pro gegnerischem Schlag), Ringkontrolle (Zeit in Ringmitte/an den Seilen), Distanz, Druck-Index, Clinch-Zeit, Knockdowns.

**Pro Kampf:** Summen, Verlauf über die Runden (Output-Abfall = Kondition), stärkste/schwächste Runde, Schlüsselmomente.

**Karriere (Profil):** Durchschnitte und Trends, Form der letzten N Kämpfe, Stärken/Schwächen relativ zur Gewichtsklasse (Perzentile), Leistung nach Rundennummer („wann ist er am besten“), Splits (gegen Rechts- vs. Linksausleger, gegen Drucker vs. Konterboxer, Profi vs. Amateur), Schadensbilanz (kassierte Power-Treffer zum Kopf über die Karriere).

---

## 8. Prognose- und Quotenmodelle

### 8.1 Kämpfer-Rating
- Ausgangspunkt: Elo mit Margen-Multiplikator wie in `TikTok-Battle-Bet` (`updateElo`, `marginMultiplier`). Fürs Boxen erweitert um **Unsicherheit** (Glicko-2-Stil):
  - Marge aus Methode (KO/TKO > einstimmig > geteilt/mehrheitlich > Unentschieden) und Punkteabstand.
  - Unsicherheit steigt bei Inaktivität, Gewichtsklassenwechsel, Wechsel Amateur → Profi.
  - Getrennte Skalen für Amateur und Profi mit gelerntem Übergang.
  - Kaltstart für Kämpfer mit wenig Kämpfen über Prioren (Alter, Kampfzahl, Verein/Verband, Gewichtsklasse, Amateurbilanz).
- Später zusätzliche Dimensionen (z. B. Schlagkraft-Rating, Defensiv-Rating), analog zur geplanten zweiten Dimension im TikTok-Projekt.

### 8.2 Pre-Fight-Modell
**Märkte:** Sieger (inkl. Unentschieden), Methode (KO/TKO, Punktsieg einstimmig/geteilt/mehrheitlich, Unentschieden, DQ/No Contest), Runde des Abbruchs, Über/Unter Runden, „geht über die Distanz“.

**Merkmale:** Rating-Differenz + Unsicherheiten, unsere CV-Statistiken (Output, Trefferquote, Defensive, Power-Anteil, Abfall über die Runden, kassierte Treffer), Physis (Alter, Größe, Reichweite, Auslage), Aktivität (Pause seit letztem Kampf), Gewichtsklasse, Ruleset/Rundenzahl, Stil-Matchup (z. B. Druck vs. Konter), Heimvorteil/Ort.

**Modelle:**
- Sieger und Methode: Gradient Boosting (LightGBM/CatBoost) mit Kalibrierung (z. B. isotonische Regression auf Holdout).
- **KO-Runde:** diskretes Hazard-Modell: Wahrscheinlichkeit eines Abbruchs *in* Runde r, gegeben der Kampf läuft bis dahin. Getrieben von Schlagkraft-Proxys, Schadensanfälligkeit, Konditionskurven und Rundennummer.
- Alle Märkte werden aus einer **gemeinsamen Verteilung** abgeleitet, damit sie konsistent sind (z. B. P(Distanz) = 1 − Σ P(Abbruch in r)).

### 8.3 In-Play-Modell (live, auch während der Runde)
Aufbau nach dem Muster des TikTok-Modells (Prior aus Rating, geschlossene Formel, kalibrierter Sockel), erweitert um zwei Boxen-Eigenheiten: **verdeckte Punktzettel** und **abruptes Kampfende**.

**Zustand** (wird bei jedem Ereignis aktualisiert): Rundennummer, Restzeit in der Runde und im Kampf, erwartete Rundenwertungen der abgeschlossenen Runden (pro Punktrichter-Modell), laufende Rundenbilanz (gewichtete gelandete Schläge, Power-Treffer, Druck, Ringkontrolle), Knockdowns, Abzüge, Schadensakkumulation je Kämpfer, Ermüdungsindikatoren (Output-Abfall).

**Zwei Bausteine:**
1. **Punkte-Teil:** Rundenwertungs-Modell (trainiert auf offiziellen Punktzetteln + Rundenstatistiken) gibt P(Rot gewinnt Runde r) fortlaufend auch *innerhalb* der laufenden Runde. Der erwartete Endstand der Zettel = abgeschlossene Runden + laufende Runde + Restrunden (aus Prior/Rating und aktueller Dominanz). Punktrichter-Rauschen und Mehrheitsentscheidung (3 bzw. 5 Richter) werden modelliert (geschlossene Näherung oder kleine Monte-Carlo-Simulation, beides im Millisekundenbereich).
2. **Abbruch-Teil:** Hazard-Raten h_rot(t), h_blau(t) pro Sekunde, abhängig von Schadensakkumulation (Power-Treffer zum Kopf, Knockdowns), Ermüdung, Rundennummer, Kämpferprofil (Schlagkraft, Nehmerqualitäten).

**Kombination:**
```
S(t)          = exp(−∫ₜᵀ (h_rot + h_blau) ds)                 Wahrscheinlichkeit, dass kein Abbruch mehr passiert
P(Rot stoppt) = ∫ₜᵀ h_rot(s) · exp(−∫ₜˢ (h_rot + h_blau) du) ds
P(Rot gewinnt)= P(Rot stoppt) + S(t) · P(Rot gewinnt nach Punkten | Zustand)
P(Unentschieden) = S(t) · P(Unentschieden nach Punkten | Zustand)
```
Der Rating-Prior geht wie im TikTok-Modell als Drift ein (`muFromPrior`) und verblasst mit Kampffortschritt. Die „Puncher's Chance“ ist der Abbruch-Teil. Sie übernimmt die Rolle des Comeback-Sockels aus dem TikTok-Modell, ist aber zustandsabhängig statt fest.

**Verrauschte Eingaben:** CV-Ereignisse gehen mit ihrer Wahrscheinlichkeit ein (Erwartungswerte statt harter Zählung), zusätzlich geglättet. Ein einzelner unsicherer Schlag bewegt die Quote kaum, eine klare Serie schon.

**Marktsperren** (wie beim Tor im Fußball, technisch wie „kein Handel auf veraltetem Preis“ mit `seq`/`tick_id`):
| Auslöser | Sperre | Wiederöffnung |
|---|---|---|
| Knockdown erkannt | sofort automatisch | nach Operator-Bestätigung + Neuberechnung |
| Ringrichter unterbricht / Ringarzt / Cut-Check | sofort | Kampf läuft wieder |
| Starke Treffer-Serie, Kämpfer schwer angeschlagen (Hazard springt) | automatisch kurz | nach Stabilisierung |
| Punktabzug | Operator | nach Neuberechnung |
| Stream-/Datenausfall, Pipeline-Konfidenz fällt | sofort | Daten wieder stabil |
| Rundenende / Rundenpause | optional (andere Märkte) | Rundenbeginn |
| Kampfende | Markt geschlossen | Abrechnung auf offizielles Ergebnis |

**Stand 04.11.2026 ([Spec 0007](../specs/0007-liveprognose/index.md)):** Sperren nur bei harten Auslösern (Knockdown, Unterbrechung durch den Ringrichter, keine verlässlichen Daten, von Hand, Kampfende); sie heben sich automatisch auf, ohne Bestätigung. Keine Sperren für Trefferserien, Rundenpausen bleiben offen. Schnelle vorläufige Signale (Kämpfer am Boden, Kampf steht still) sperren, bevor Knockdown oder Abbruch zugesagt sind. Jede Quote läuft nach 2 s ohne frische Daten ab.

**Latenzbudget (Ziel, Live):** Kamera → Ingest → Vision-Ereignis ≤ 1–2 s, Ereignis → neue Wahrscheinlichkeit < 10 ms, Feed → Wettanbieter < 200 ms. Zuschauer-Stream liegt typischerweise 3–30 s dahinter. Gegen Zuschauer in der Halle schützen Sperren + kurze Annahmeverzögerung beim Wettanbieter.

### 8.4 Kalibrierung und Validierung
- Wie im TikTok-Projekt: Ereignis-Mitschnitte (JSONL) je Kampf, Kalibrier-Skript, Holdout nach Zeit (nie zufällig über Kämpfe desselben Abends mischen).
- Metriken: Log-Loss, Brier-Score, Kalibrier-Buckets (10/30/50/70/90 %) je Kampfphase, Schärfe.
- Backtests gegen öffentliche Schlussquoten (wo verfügbar) und gegen Basismodelle (nur Rating, nur Bilanz).
- Laufende Drift-Überwachung (neue Gewichtsklassen, neue Regeln, Kameraquellen).

### 8.5 Rundenwertungs-Modell
- Training auf offiziellen Punktzetteln (öffentlich für viele Profi-Kämpfe) + unseren Rundenstatistiken (und CompuBox-Rundenzahlen, wo vorhanden).
- Ruleset-spezifisch (Profi 10-Punkte-Must mit 3 Richtern, Amateur mit 5 Richtern und ohne 10-10 usw.).
- Liefert zugleich ein Produkt-Feature: „Unsere Wertung“ pro Runde und Abgleich mit den Punktrichtern.

### 8.6 Wo kein ML nötig ist, und wo TypeSafe „Jev“ passen könnte
- Statistik, Feed, Sperrlogik, Abrechnung: deterministischer Code.
- **Jev** (TypeSafe System One Model: Text/strukturierte Daten → typisierte, kalibrierte Entscheidungen in 70–500 ms, noch Early Access, keine Bilder): Kandidat für unscharfe Nebenaufgaben:
  - Kämpfer quellenübergreifend abgleichen (Namensvarianten, „derselbe Kämpfer?“),
  - Widersprüche zwischen Veranstalter-, Kämpfer- und öffentlichen Angaben vorsortieren,
  - Freitext-Eingaben (Event-Beschreibungen, Ergebnisse) strukturieren,
  - Integritäts-Verdachtsfälle triagieren.
- Nicht für Vision und nicht im Live-Quotenpfad (externe Abhängigkeit, Latenz, Nachvollziehbarkeit).

---

## 9. Daten

### 9.1 Video-Korpus aus öffentlichen Kämpfen (Phase 0–2)
- **Quellen:** offizielle Kanäle von Veranstaltern und Sendern (Profi), Verbände und Turnier-Streams (Amateur: nationale Meisterschaften, internationale Turniere), Vereinsuploads.
- **Auswahl:** Profis, Elite und Jugend (Jugendkämpfe gekennzeichnet, Stand 29.10.2026), Mischung aus Gewichtsklassen, Auslagen, Kamerawinkeln, Bildraten (25/30/50/60), Qualitätsstufen. Bevorzugt Kämpfe, zu denen öffentliche Vergleichsdaten existieren (Abschnitt 9.3).
- **Herkunft pro Video:** URL, Kanal, Abrufdatum, Dauer, fps, Auflösung, Rechteinhaber, Lizenz-/Widerspruchsstatus. Löschung auf Anfrage muss jederzeit möglich sein.
- **Rechtlicher Rahmen (Training):** In Deutschland/EU greift für das Erstellen von Trainingskopien die Text-und-Data-Mining-Ausnahme (§ 44b UrhG, auch kommerziell), wenn das Material rechtmäßig zugänglich ist und der Rechteinhaber nicht maschinenlesbar widersprochen hat. Kopien löschen, wenn sie nicht mehr gebraucht werden. Plattform-AGB (z. B. YouTube-Download-Verbot) sind ein zusätzliches Vertragsrisiko. **Videomaterial wird nie weiterverbreitet**, nur daraus abgeleitete Daten.
- **Speicher:** ≈ 1–3 GB pro Stunde 1080p. 300 h ≈ 0,5–1 TB, also eine externe SSD. Pose- und Event-Daten sind klein (MB pro Kampf).

### 9.2 Labels
- **Annotations-Leitfaden** zuerst: Was ist ein Schlag, wann ist er „clean“ gelandet vs. teilweise vs. geblockt, wie wird bei Verdeckung gelabelt. Ohne Leitfaden keine konsistenten Labels (selbst Experten sind sich bei „signifikanten Treffern“ oft uneinig).
- **Startset (Seed):** ≈ 200–500 Runden mit Zeitstempel pro Schlag (Kämpfer, Hand, Technik, Ziel, Ergebnis), gemischt Profi/Amateur und Qualitätsstufen.
- **Doppelt labeln** für einen Teil (≈ 20 %) → Übereinstimmung messen (Krippendorff's α/Cohen's κ). Das ist zugleich die Obergrenze, die ein Modell sinnvoll erreichen kann.
- **Werkzeug:** CVAT oder Label Studio mit Zeitlupe, Tastenkürzeln je Schlagtyp, Vor-Labeling durch das aktuelle Modell (Mensch korrigiert nur).
- **Stand 30.10.2026 ([Spec 0006](../specs/0006-videokorpus-training/index.md)):** Claude markiert zuerst alles mit Sicherheit je Merkmal; der Projektinhaber prüft in Label Studio die unsicheren Stellen und eine verdeckte Stichprobe der sicheren als kurze Clips mit Vorschlag. Kontrollmenge 20 Runden, Startpaket 300 Runden.
- **Aktives Lernen:** Nur die Stellen labeln, an denen das Modell unsicher ist.
- **Pseudo-Labeling** auf dem großen ungelabelten Korpus, optional mit einem großen „Lehrer“-Modell offline.

### 9.3 Öffentliche Vergleichsdaten (schwache Labels und Benchmarks)
| Quelle | Was | Nutzen |
|---|---|---|
| CompuBox-Statistiken (in Kampfberichten veröffentlicht, oft pro Runde) | Jab/Power geworfen/gelandet | Benchmark für unsere Zählung; schwache Labels (Summen pro Runde). Wird ebenfalls von Menschen gezählt, ist also Vergleichswert, nicht Wahrheit. |
| Offizielle Punktzettel | Rundenwertungen je Richter | Training Rundenwertungs-Modell, Validierung In-Play |
| Ergebnisse mit Runde + Zeit des Abbruchs | Methode, Runde, Zeit | Exzellente Labels für Knockdown-/Abbruch-Erkennung und Hazard-Modell |
| Knockdowns in Kampfberichten | Runde, teils Zeit | Labels für Knockdown-Erkennung |
| Schlussquoten (wo öffentlich) | Markteinschätzung | Backtest des Pre-Fight-Modells |

### 9.4 Kämpfer- und Kampf-Stammdaten
- **Quellen:** Wikidata/Wikipedia (frei lizenziert, viele Profis mit vollständiger Kampfbilanz), Weltverbände und Kommissionen (Ergebnislisten), nationale Amateurverbände (Turnierergebnisse), Veranstalter (eigene Kampfkarten), Kämpfer (Profilpflege).
- **BoxRec:** Status offen. Optionen: (a) Datenlizenz anfragen, (b) Alternativen aus den obigen Quellen, (c) manuelles Gegenprüfen bei Widersprüchen. Keine Massen-Extraktion ohne geklärte Rechtslage: Die Datenbank als Ganzes ist in EU/UK durch das Datenbank-Herstellerrecht geschützt, die AGB verbieten automatisierten Zugriff, und für eine B2B-Datenfirma ist die Datenherkunft Prüfpunkt bei Kunden.
- **Stand 29.10.2026 (Spec 0003):** BoxingGPT holt alle erreichbaren Quellen selbst, auch BoxRec (Entscheidung des Projektinhabers, Risiko bewusst getragen), langsam und ohne Umgehung von Schutzmaßnahmen; dazu Wikidata, Verbände (DBV, World Boxing), Kommissionen (Nevada) und weitere. Herkunft wird gespeichert, aber nie in Oberfläche, API oder Feed gezeigt.
- **Entity Resolution:** Kämpfer über Quellen hinweg zusammenführen (Name, Geburtsdatum, Nationalität, Gewichtsklasse, Gegner-Überschneidung). Jev-Kandidat (8.6).
- **Verifikationsstufen:** `self_reported` → `promoter_confirmed` → `public_source_verified` → `official` (Kommission/Verband). Konflikte: höhere Stufe gewinnt, Widersprüche gehen in eine Prüfliste.

### 9.4a Befund: Deutschland-Datensatz (Stand 28.10.2026)
- 493 Profis (170 mit Kampfdaten), 794 Amateure (597 mit Kampfdaten), 5.538 Kämpfe gesamt. 50 Einträge mit Ergebnis `VS` = angesetzte Kämpfe (Startmaterial für „kommende Kämpfe“).
- **Geburtsdatum fehlt bei allen** (Alter nur bei ≈ 22 % der Profis / 17 % der Amateure) → Ü18-Prüfung braucht eine zusätzliche Quelle.
- **Gegner nur als ID + Bilanz-Text** → für Ratings werden auch die Kampfhistorien der (oft ausländischen) Gegner benötigt.
- Rohtext-Felder zu normalisieren: Größe („5′ 10½″ / 179cm“), Runden („2/6“), Gewicht („172lb“), Rankings („#1473 / 1,909“), Quote („0%“).
- Ergebniscodes Profi (`W-KO`, `W-TKO`, `W-RTD`, `W-UD/MD/SD/PTS`, `D-*`, `VS`) und Amateur (`UD`, `SD`, `MD`, `PTS`, `RSC`, `RSCI`, `RET`, `WO`) auf ein gemeinsames Ergebnis-Schema abbilden.
- Geschlecht nur `male` oder leer → Frauen fehlen im Datensatz.
- Ringrichter bei Profikämpfen meist vorhanden (Merkmal für spätere Modelle).

### 9.5 Validierung mit eigenen Aufnahmen (ab Phase 2/5)
- Sparring und Kämpfe in Partner-Gyms mit Hauptkamera (unser Setup) + 1–3 Referenzkameras aus anderen Winkeln → deutlich sicherere Labels für „gelandet vs. geblockt“.
- Optional Sensor-Bandagen als automatischer Zeitstempel-Geber für Schläge (als Messgerät für Kraft ungeeignet, als Zähler/Taktgeber brauchbar).
- Zweck: Prüfen, ob das auf öffentlichen Videos trainierte Modell auf unseren eigenen Quellen hält, was es verspricht.

---

## 10. Live-Betrieb und Streaming

### 10.1 Signalweg
```
Handy-App (unsere Kamera-App) ─┐                                   ┌─► Vision-Worker (GPU) ─► Event-Store ─► In-Play-Modell ─► B2B-Feed
Veranstalter-Kamera (OBS) ──────┼─► Ingest-Server (RTMP/SRT/WHIP) ─┤
                                │                                   ├─► Transcoding ─► CDN (LL-HLS) ─► Zuschauer (App/Web)
                                │                                   └─► Aufzeichnung (VOD, Highlights, Re-Processing)
```
- **Ingest:** RTMP und SRT (robuster bei schlechtem Netz), optional WebRTC/WHIP. Kandidat: MediaMTX (MIT) oder Managed-Dienst. Entscheidung in `/architect`.
- **Stand 04.11.2026 ([Spec 0008](../specs/0008-livebetrieb/index.md)):** eigener Eingang mit MediaMTX auf einem kleinen Server (WHIP, RTMP, SRT), Weiterleitung an Cloudflare Stream nur für Zuschauer (HLS, 10 bis 30 s Verzögerung, Aufzeichnung), der Liveworker auf dem Mac holt das Signal per SRT als Erster ab und schreibt die Analyseaufnahme selbst.
- **Vision greift das Eingangssignal ab**, nicht den Zuschauer-Stream. Unsere Ereignisse sind dadurch schneller als jeder Online-Zuschauer.
- **Zuschauer-Auslieferung:** LL-HLS/CDN (eigener Aufbau oder Managed-Dienst), PPV/Abo/gratis pro Event.
- **Aufzeichnung** aller Streams für VOD, Highlights, Neuberechnung mit neueren Modellen und Streitfälle.

### 10.2 Kamera-App (Veranstalter / Gym)
- Setup-Check (5.0), Livestream senden, lokale Sicherungsaufnahme, Hintergrund-Upload der Aufnahme nach dem Event, Akku-/Netz-Überwachung.
- **Stand 04.11.2026 (Spec 0008):** zuerst als Kameraseite im Handybrowser (QR Code, WebRTC, Sicherung über MediaRecorder), Einrichtungsprüfung am Stream auf dem Mac; eine eigene App nur, wenn Testevents zeigen, dass 60 Bilder je Sekunde oder Senden bei gesperrtem Bildschirm nötig sind.
- Lehren aus Hooper: Upload-Zuverlässigkeit ist ein eigenes Engineering-Thema (Resume, Speedtest, „nur WLAN“).

### 10.3 Operator-Konsole (live)
- Kampfkarte, Ecken-Bestätigung, Rundenstart/-ende bestätigen, Knockdowns/Abzüge/Abbruch bestätigen oder eintragen, Marktstatus sehen und manuell sperren.
- Bedient vom Veranstalter-Personal (geschult) oder von unserem Operator. Stand 04.11.2026 (Spec 0007): ein bestätigender Mensch ist nicht Pflicht; Sperren laufen automatisch, Sperren von Hand bleiben möglich.

### 10.4 Ausfallsicherheit
- Stream-Abbruch, Kamerawechsel auf Publikum, Pipeline-Konfidenz unter Schwelle → Markt automatisch sperren.
- Heartbeats zwischen Ingest, Vision und Feed. Ein fehlender Heartbeat sperrt ebenfalls.

---

## 11. Plattform und Produkt (nach dem ML-Kern)

**Kämpferprofile:** Bilanz, Rating + Verlauf, Karriere-Statistiken, beste/schlechteste Runden, Leistung nach Rundennummer, Stärken/Schwächen (Perzentile in der Gewichtsklasse), Splits, Highlights (automatisch geschnitten, vertikal + horizontal), kommende Kämpfe. Kämpfer können ihr Profil beanspruchen und verifizieren.

**Events & Kampfansetzungen:** Veranstalter und Kämpfer tragen Events und Kämpfe ein; Verifikationsstufen wie in 9.4. Event-Seiten mit Kampfkarte, Live-Stats, Prognosen, Ergebnissen.

**Streaming:** Veranstalter streamen über unsere App oder RTMP/SRT; Preis frei wählbar (gratis, PPV, Abo); Live-Stats-Overlay für Zuschauer.

**Fans:** Live-Statistiken, Prognosen (ohne Wettfunktion in der Datenfirma), Highlights, Folgen von Kämpfern/Veranstaltern.

**Trainer/Gyms (später):** Hooper-artige Analyse für Sparring und Training (Upload, Statistiken pro Runde, Clips), Pro-Abo.

**B2B:** Datenfeed/API (Ereignisse, Statistiken, Wahrscheinlichkeiten, Marktstatus mit `seq`), Integritäts-Monitoring, historische Daten.

**Stand 04.11.2026 ([Spec 0009](../specs/0009-plattform/index.md)):** Anmeldung ohne Passwort (Google, Apple, Code per Mail); Kämpfer und Veranstalter werden per Nachweis, Social Media Code oder Einladung eines Veranstalters bestätigt; Veranstalter legen Events, Karten und neue Kämpfer an, Kämpfer bestätigen ihre Teilnahme; öffentliche Profile und Events auf Deutsch und Englisch ohne interne Quellen; Nutzungszahlen zählen wir selbst, nur mit Zustimmung.

Übernahmen aus Hooper (siehe Teardown): Setup-Erzwingung am Gerät, „lieber ausblenden als raten“, Mensch-bestätigt-Schritt, Highlights vertikal/horizontal, Rating mit Kalibrierungsphase, Queue-Transparenz, Outage-Flags.

---

## 12. Wett-Integration und Integrität

### 12.1 Schnittstelle zum Wettanbieter
- Wir liefern **faire Wahrscheinlichkeiten** pro Markt + **Marktstatus** (offen/gesperrt/geschlossen) + Ereignisse, jeweils mit fortlaufender `seq` und Zeitstempel.
- Der Wettanbieter setzt Marge, Limits und Annahmeverzögerung, nimmt Wetten an und rechnet auf das **offizielle Ergebnis** ab.
- Optional später: Market-Making-Mechanik aus dem TikTok-Projekt (CPMM mit abnehmender Tiefe, Gebührenrampe) als Referenz für ein eigenes Pricing-Produkt.
- **Stand 04.11.2026 ([Spec 0010](../specs/0010-geld-wetten/index.md)):** Das Wettsystem der eigenen Firma ist ein eigenes Projekt auf der Solana Blockchain mit USDC (Vault oder Orderbuch auf Basis unseres Feeds). BoxingGPT liefert Feed (lückenlos, Sperre vor Quote, Abrechnung nur auf das offizielle Ergebnis), eine eigene Partnerschnittstelle und den Wettschein in der App; Streaming wird über Stripe bezahlt, Erlöse werden monatlich mit Rechenweg über Stripe Connect aufgeteilt, der Veranstalter wählt den Anteil der Kämpfer innerhalb vorgegebener Grenzen.

### 12.2 Integrität (beschlossen bzw. vorgesehen)
- **Keine Märkte auf Jugendkämpfe** auf der eigenen Plattform (Stand 29.10.2026); API und Feed liefern den Altersstatus als Information, ohne Sperre.
- **Kämpfer verdienen nicht an Einsätzen**, sondern an Streaming- und Datenerlösen. Offen: Gebührenanteil aus Wetten auf den *eigenen* Kampf. Das wäre ebenfalls eine finanzielle Beteiligung an Wetten auf den eigenen Kampf und widerspricht üblichen Integritätsregeln im Sport.
- **Integritäts-Monitor:** Abweichungen zwischen erwartetem und tatsächlichem Kampfverlauf (z. B. plötzlicher Output-Einbruch, untypisches Verhalten vor einem Abbruch) im Abgleich mit Wettbewegungen. Auch ein B2B-Produkt.
- **Prüfpfad:** Jede Quote ist auf Ereignisse und Videozeitpunkte zurückführbar. Aufzeichnungen bleiben für Streitfälle erhalten.

### 12.3 Rechtliche Punkte (Stand der Entscheidungen)
- Rechtsstruktur Datenfirma ↔ Lizenznehmer (Panama): vom Projektinhaber geklärt.
- Geo-Strategie: Entscheidung des Betreibers. Hinweis: Das Risiko liegt beim Betreiber (Aufsicht, Banken/Zahlungsanbieter) und kann auch die Datenfirma als Lieferant treffen.
- Verträge mit Veranstaltern: Bild-, Stream- und Datenrechte, Einwilligung der Kämpfer (DSGVO, Videoaufnahmen identifizierbarer Personen).
- Trainingsdaten-Herkunft: 9.1. Stammdaten/BoxRec: 9.4.

---

## 13. Technologie (Vorschlag, Entscheidung in `/architect`)

**Festgelegt (28.10.2026):** Backend + Pricing-/Rating-Domain in Rust, Frontend in TypeScript, Python nur für ML-Training bzw. wo Bibliotheken es erzwingen, Streaming über einen Managed-Dienst. Die Tabelle unten ist entsprechend zu lesen: Python-Zeilen gelten für Training; Inferenz und Dienste laufen möglichst in Rust.

| Bereich | Vorschlag | Begründung |
|---|---|---|
| Vision / ML | Python, PyTorch (MPS lokal, CUDA in der Cloud), ONNX Runtime + CoreML für Inferenz, rtmlib/RTMPose, ByteTrack | läuft lokal auf Apple Silicon und in der Cloud |
| Experiment-Tracking | MLflow (lokal) oder Weights & Biases | Modellversionen ↔ Ergebnisse |
| Video | FFmpeg/PyAV, ggf. GStreamer für Live | Standard |
| Labeling | CVAT oder Label Studio (selbst gehostet) | Zeitlupe, Vor-Labeling |
| Daten | Postgres (Stammdaten, Events), Parquet für Features/Pose, Objektspeicher (lokal → S3/R2/GCS) | Event-Store append-only |
| Pricing-/Rating-Domain | TypeScript-Domain-Paket nach Vorbild `TikTok-Battle-Bet/packages/domain` oder Python | vorhandenes, getestetes Muster (Elo, Φ/Φ⁻¹, Kalibrierung) |
| Live-Ingest | MediaMTX (RTMP/SRT/WebRTC) oder Managed-Dienst | Open Source, MIT |
| Zuschauer-Streaming | LL-HLS über CDN (eigen oder Managed) | Skalierung |
| App | React Native (wie Hooper) + VisionCamera für den Setup-Check | ein Codebase für iOS/Android |
| Feed | WebSocket + REST, signierte Nachrichten, `seq` | wie Engine im TikTok-Projekt |

---

## 14. Hardware und Budget (Schätzungen)

**Lokal (M5 Pro, 48 GB Unified Memory) reicht für Phase 0 und 1:**
- Detektion + Pose: ≈ 30–100 fps → 1 h Video ≈ 0,3–1 h Rechenzeit; 300 h Korpus ≈ einige Tage Dauerbetrieb.
- Training der Pose-basierten Schlag-Modelle: lokal problemlos. Detektor-Feintuning: lokal möglich, langsamer als auf NVIDIA.
- Rating, Prognose, Kalibrierung: CPU, Sekunden.
- Einschränkung: Manche CV-Bibliotheken haben reine CUDA-Teile → Modelle mit ONNX/CoreML-Export bevorzugen.

**Kosten Phase 0/1:**
| Posten | Schätzung |
|---|---|
| Cloud-GPU für Lastspitzen (Korpus-Vorverarbeitung, größere Trainingsläufe) | 0–500 € (GPU-Stunde ≈ 0,6–2 €) |
| Speicher (externe SSD 1–2 TB) | ≈ 100–200 € |
| Label-Arbeit Startset (≈ 300 Runden, 20 % doppelt) | ≈ 100–150 h eigene Zeit oder ≈ 2–4 k€ ausgelagert |

**Ab Live-Betrieb:** GPU-Worker pro gleichzeitigem Event (Ziel: < 1 €/Kampfstunde), Streaming-/CDN-Kosten pro Zuschauerstunde, Hosting für Plattform und Feed. Wird in `/architect` beziffert.

---

## 15. Phasen und Meilensteine

Zielwerte sind **Vorschläge** und werden nach der Baseline in Phase 0 festgezurrt.

### Phase 0 — Fundament und Machbarkeit
- Taxonomie (6.1) und Ruleset-Modell festlegen, Annotations-Leitfaden schreiben.
- Korpus v0: ≈ 50–100 Kämpfe (Profi + Amateur Ü18, gemischte Qualität), Herkunft erfasst.
- Vergleichsdaten sammeln: CompuBox-Zahlen, Punktzettel, Ergebnisse (Runde/Zeit) für diese Kämpfe.
- Startset labeln (erste ≈ 100 Runden).
- Baseline-Pipeline aus fertigen Bausteinen: Vorverarbeitung (Schnitt/Replay/Ansicht), Detektion, Tracking, Ecken-Zuordnung, Pose; einfacher Schlag-Detektor.
- **Messen:** Anteil korrekt erkannter Live-Ringansicht, Ecken-Zuordnung über den Kampf (Ziel ≥ 98 % der Zeit korrekt), Pose-Qualität bei Verdeckung, Schlag-Erkennung (Precision/Recall gegen Seed-Labels), Schlagzahl pro Runde vs. CompuBox, Rechenzeit pro Kampfstunde auf dem M5 Pro, Einfluss 30 vs. 60 fps.
- **Gate:** Schlagzahl pro Runde und Kämpfer liegt in der Mehrheit der Runden nahe an CompuBox (Vorschlag: ±15 % in ≥ 80 % der Runden).

### Phase 1 — Offline-Statistik v1
- Schlag-Spotting mit Technik/Hand/Ziel, Runden-Erkennung, Knockdowns, Clinch, Ringposition.
- Statistik-Schicht (Abschnitt 7) + interne Kampf- und Profilansicht.
- Korpus ausbauen (Hunderte Kämpfe), aktives Lernen.
- Kämpfer-Stammdaten v1 aus offenen Quellen + Entity Resolution. BoxRec-Entscheidung.

### Phase 2 — Treffer-Modell, Rating, Pre-Fight
- Treffer-Bewertung (5.7) inkl. Audio, Konfidenzen.
- Kämpfer-Rating (8.1) über historische Ergebnisse.
- Pre-Fight-Modell (8.2) + Rundenwertungs-Modell (8.5), Backtests und Kalibrierung.
- Erste eigene Validierungsaufnahmen in Gyms (9.5).

### Phase 3 — Live-Pipeline und In-Play-Modell
- Ingest (RTMP/SRT), Live-Vision mit festem Vorlauf, Operator-Konsole, Marktsperren.
- In-Play-Modell (8.3) im **Schattenbetrieb**: Quoten werden live gerechnet und aufgezeichnet, aber nicht angeboten. Vergleich mit Ergebnis und Marktquoten.
- Latenz- und Ausfalltests.

### Phase 4 — Plattform und B2B
- Kämpferprofile, Events, Kampfansetzungen, Streaming mit PPV/gratis, Kamera-App.
- B2B-Feed und Integritäts-Monitor, Anbindung an den Wett-Lizenznehmer.

### Phase 5 — Weitere Disziplinen
- Kickboxen/Muay Thai (Kicks, Knie, Clinch-Wertung), dann MMA (Takedowns, Bodenkampf, Kontrollzeit), Bare-Knuckle. Taxonomie und Rulesets sind dafür vorbereitet.

---

## 16. Risiken und Gegenmaßnahmen

| Risiko | Auswirkung | Gegenmaßnahme |
|---|---|---|
| „Gelandet vs. geblockt“ aus einer Kamera zu ungenau | Statistiken und Live-Quoten unscharf | Erwartungswerte + Unsicherheit statt harter Zahlen; Audio; Referenzkameras für Labels; Modelle nutzen „geworfen“-Daten, wo „gelandet“ unsicher ist |
| TV-Material (Schnitte, Replays) verfälscht Zählung | Doppelzählungen | Schnitt-/Replay-/Ansichts-Erkennung als Phase-0-Pflicht |
| Label-Uneinigkeit | Modell lernt Rauschen | Leitfaden, Doppel-Labeling, Übereinstimmung messen |
| Rechtliche Angriffe wegen Trainingsmaterial | Löschpflichten, Streit | Herkunftsregister, § 44b-Rahmen, keine Weiterverbreitung, Löschprozess |
| Stammdaten ohne BoxRec lückenhaft | schwächere Ratings/Profile | Mehrquellen-Strategie, Lizenzanfrage, Veranstalter/Kämpfer-Pflege |
| Latenzvorteil von Zuschauern in der Halle | Verluste beim Wettanbieter | Eingangssignal abgreifen, Sperren, Annahmeverzögerung |
| Manipulation (vor allem Amateur) | Integritätsschaden | Ü18, keine Einsatzbeteiligung, Integritäts-Monitor, Prüfpfad |
| Konkurrenz zieht nach (Jabbr, Built Different AI mit Multi-Sport-Engine) | Zeitdruck | Fokus auf Lücke: ein Handy, zwei Kämpfer, Amateur + Profi, Live-Quoten |
| Rechenkosten im Live-Betrieb | Marge | Pose-first, Kandidaten-Prinzip, Batching, Messung ab Phase 0 |

---

## 17. Entscheidungen und offene Punkte (Stand 28.10.2026)

| # | Thema | Stand |
|---|---|---|
| 1 | Stammdaten / BoxRec | **Entschieden (29.10.2026, [Spec 0003](../specs/0003-kaempferdaten/index.md)):** Deutschlanddatei zuerst, danach eigener Abruf von BoxRec, Wikidata, Verbänden und Kommissionen; Gegner bis Stufe 2; USA über denselben Weg. Herkunft je Angabe nur intern. Befund siehe 9.4a. |
| 2 | Kämpfer-Anteil an Wetten | **Entschieden:** variabler Anteil an den Wettgebühren (abhängig von Wettvolumen und Plattform-Erlös), anders benannt und vermarktet. Hinweis bleibt: Für Aufsichten zählt die Sache, nicht der Name (12.2). |
| 3 | Sprachen | **Entschieden:** Backend und Pricing-/Rating-Domain in **Rust**, Frontend **TypeScript**, **Python nur, wo Bibliotheken es erzwingen** (vor allem ML-Training). Inferenz der exportierten Modelle (ONNX) möglichst ebenfalls aus Rust (`ort`). |
| 4 | Streaming | **Entschieden (04.11.2026, [Spec 0008](../specs/0008-livebetrieb/index.md)):** Cloudflare Stream für Zuschauer und deren Aufzeichnung; davor ein eigener Eingang mit MediaMTX, der an Cloudflare weiterleitet und dem Mac das Signal zuerst gibt. |
| 5 | Labeling-Werkzeug | **Entschieden (30.10.2026, [Spec 0006](../specs/0006-videokorpus-training/index.md)):** Label Studio lokal; Claude markiert zuerst, der Projektinhaber prüft unsichere Stellen und eine verdeckte Stichprobe; bei Schwäche erst Leitfaden schärfen, dann mehr menschliche Prüfung. |
| 6 | Gate-Zielwerte | **Entschieden (30.10.2026, [Spec 0006](../specs/0006-videokorpus-training/index.md)):** Startwerte aus Feature 15 und Spec 0004 in `ml/configs/gates.yaml`; Messlatten markieren Meilensteine, ein Rückschritt gegenüber der aktiven Version sperrt die Aktivierung. |
| 7 | Operator-Konsole live | **Teilweise entschieden (04.11.2026, [Spec 0007](../specs/0007-liveprognose/index.md)):** kein bestätigender Mensch nötig, Sperren automatisch, Sperren von Hand möglich. Bedienung und Aufbau der Livekontrolle folgen mit Spec H. |
| 8 | Korpus-Fokus | **Entschieden:** Profi und Amateur gleichberechtigt im Modell; am Anfang voraussichtlich Schwerpunkt Amateur. |

---

## Anhang A: Zuordnung Hooper → BoxingGPT

| Hooper | BoxingGPT |
|---|---|
| Shot (Wurfversuch), Make/Miss | StrikeEvent, Outcome (gelandet/geblockt/verfehlt) |
| Hoop-Detection, Court-Keypoints | Ring-Kalibrierung (Pfosten, Seile, Boden) |
| Spieler-Cluster, Trikotnummer | Ecken-Zuordnung (rot/blau), Kampfkarte |
| Nutzer taggt sich selbst | Operator/Veranstalter bestätigt Ecken und offizielle Ereignisse |
| Action Recognition → Clip Inference | Schlag-Spotting (Pose) → Treffer-Bewertung (nur Kandidaten) |
| On-Device-Hoop-Modell zur Setup-Erzwingung | On-Device-Ring-Check vor Aufnahmestart |
| Box Score, Shot-Chart | Rundenstatistik, Treffer-Karte (Kopf/Körper), Ring-Heatmap |
| Skill Ratings (NBA-2K-Stil) | Kämpfer-Rating + Attribut-Ratings (Power, Output, Defensive …) |
| Mixtapes, vertikale Highlights | Highlights (beste Kombinationen, Knockdowns) |
| API + Webhooks + MCP | B2B-Feed (WebSocket/REST), später MCP |

## Anhang B: Zuordnung TikTok-Battle-Bet → In-Play-Modell

| TikTok-Battle-Bet | BoxingGPT |
|---|---|
| `expectedA`, `updateElo`, `marginMultiplier` | Kämpfer-Rating mit Marge (KO/Punkte) + Unsicherheit |
| `priorFromRatings` (p₀, geklammert) | Pre-Fight-Prior als Startpunkt des In-Play-Modells |
| `pModel`: Brownsche Bewegung auf Score-Differenz | Punkte-Teil: erwarteter Zettel-Abstand + Unsicherheit der Restrunden + Richter-Rauschen |
| Comeback-Sockel f(τ) | Abbruch-Teil (Puncher's Chance), zustandsabhängig |
| `muFromPrior` (Prior verblasst) | identisches Prinzip |
| `tick_id` / kein Handel auf veraltetem Preis | `seq` + Marktsperren bei Knockdown, Unterbrechung, Ausfall |
| JSONL-Mitschnitte + `calibrate.ts` (Log-Loss, Buckets) | Ereignis-Mitschnitte je Kampf + Kalibrier-Pipeline |
