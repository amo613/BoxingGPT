# 0004. Bilderkennung: vom Video zu Ereignissen

**Date**: 2026-10-30
**Status**: In Progress

## Summary

Dieses Spec legt fest, wie BoxingGPT aus einem Kampfvideo Ereignisse macht: Abschnitte des Videos sortieren (echte Ringansicht, Wiederholung, Publikum), Personen finden und verfolgen, Kämpfer den Ecken zuordnen, Körperhaltung lesen, Runden, Schläge, Treffer, Wucht, Kampfereignisse, Defensive und Ringposition erkennen und am Ende ganze Abende in einzelne Kämpfe teilen. Alles läuft im Rust Worker über ONNX Runtime, schneller als Echtzeit auf deinem M5 Pro, und jede Ereignisart hat eine feste Zusagezeit (Schläge 2,5 Sekunden), damit dieselben Modelle später live gleiche Ergebnisse liefern. Der Durchstich (Slice 1) kann schon Fernseh und Amateurvideos und zählt Schläge mit einem kleinen Modell, das auf 20 von Claude markierten Runden lernt.

## Structure

Ein Sammelspec für sieben Scope Features (Spec D im Scope). Jedes Teilspec ist für sich baubar.

| Teilspec | Feature im Scope | Inhalt |
|---|---|---|
| [0004-ablauf-durchstich.md](0004-ablauf-durchstich.md) | 9 Kampfanalyse Durchstich | Analyseauftrag, Stufen, Zwischenspeicher, Dekodieren, Personen, Tracking, Ecken, Körperhaltung, Runden, Startmarkierungen, erstes Schlagmodell, Kampfseite |
| [0004-vorverarbeitung.md](0004-vorverarbeitung.md) | 16 Videovorverarbeitung | Schnitte, Abschnittsarten, Wiederholungen und Zeitlupe, Einblendungen, Ton, Bildraten |
| [0004-schlaege-treffer.md](0004-schlaege-treffer.md) | 17 Schlagerkennung vollständig, 18 Treffer und Wucht | volles Schlagmodell mit Technik und Ziel, Treffermodell, Wuchtformel und gelernte Wucht, Gleichheit von Upload und live |
| [0004-ereignisse-ring.md](0004-ereignisse-ring.md) | 19 Kampfereignisse, 20 Defensive und Ringkontrolle | Kampfzustand, Runden, Knockdown, Anzählen, Clinch, Ringrichter, Kampfende, Ringerkennung, Positionen, Defensive, Kennzahlen |
| [0004-abendaufnahmen.md](0004-abendaufnahmen.md) | 28 Abend in Kämpfe zerlegen | ganze Abende in Kämpfe teilen und der Kampfkarte zuordnen |

**Reihenfolge beim Bauen**: Slice 1: Ablauf und Durchstich samt Grundteil der Vorverarbeitung (deine Entscheidung: Fernseh und Amateurvideos von Anfang an). Slice 4: volle Vorverarbeitung, Schläge und Treffer, Ereignisse und Ring. Slice 6: Abendaufnahmen.

## Gemeinsame Verträge (gelten für alle Teilspecs)

**Stufen eines Analyselaufs** (ein Abhängigkeitsplan, keine Kette: jede Stufe nennt ihre Eingänge, und nur diese gehen in ihren Schlüssel)

| Stufe | Braucht | Liefert | Zwischenspeicher | ab Slice |
|---|---|---|---|---|
| `decode` | Arbeitskopie, Fenster des Videos | Bilder in Analyserate, Ton Mono 16 kHz (beides nur als Strom) | nein | 1 |
| `shots` | Bilder | Schnitte | ja | 1 |
| `detect` | Bilder | Personenboxen auf jedem Analysebild | ja | 1 |
| `track` | `detect`, `shots` | Spuren | ja | 1 |
| `pose` | Bilder, `track` | 17 Körperpunkte für bis zu vier Personen je Bild, Bewegung der Kamera je Bild | ja | 1 |
| `segments` | `shots`, Vorschaubilder, `detect`, `pose`, `segment_override` | `video_segment` | ja | 1 |
| `groups` | `track`, `pose`, Bilder (Farben), `segments` | Rollen, Kämpfergruppen A und B je Bild, Farbwerte, Auslage | ja | 1 |
| `audio` | Ton | Tonmerkmale, Gongkandidaten | ja | 1 |
| `ring` | Bilder, `segments` | Ringabbildung, Positionen je Gruppe | ja | 4 |
| `rounds` | `groups`, `pose`, `segments`, `audio`, `ring` (ab Slice 4), `round_override`, geplante Runden des Kampfes | Runden | nein (billig, liest die Datenbank) | 1 |
| `strikes` | `pose`, `groups`, `segments` | Schläge je Gruppe und Hand | ja | 1 |
| `events` | `pose`, `track`, `groups`, `segments`, `ring`, `rounds` | Ereignisse je Gruppe | ja (Schlüssel enthält das Ergebnis von `rounds`) | 4 |
| `outcome` | `strikes`, `pose`, Bildfenster, `audio` | Ergebnis und Wucht je Schlag | ja | 4 |
| `defense` | `outcome`, `strikes`, `pose` | Abwehr | ja | 4 |
| `corners` | `groups`, `rounds` und `ring` (Eckpolster ab Slice 4), Aufstellung, `corner_override` | Ecke je Gruppe mit Methode und Sicherheit | nein (billig, liest die Datenbank) | 1 |
| `signals` | `pose`, `track`, `groups`, `segments` | vorläufige Signale `down_suspect`, `action_stopped`, `view_lost` nur für Marktsperren (Spec 0007b), keine Ereignisse | ja (`signals.json`) | 5 |
| `write` | alles | Runden, Ereignisse mit Ecken, Kontextfelder, `ring_track` in einer Transaktion; bei `mode = eval` stattdessen nur `events.json` und `rounds.json` im Ordner des Laufs (Spec 0006) | nein | 1 |

Stufen vor ihrem Slice fehlen im Lauf; `from_stage` nimmt nur Stufen an, die es gibt (sonst 422 `stage_unavailable`).

**Zeit**: `t_video_s` wie in Spec 0001 aus dem ursprünglichen Bildindex. Analyserate: die Bildrate des Videos bis 30 fps, darüber jedes zweite Bild (50 → 25, 60 → 30). Zeitliche Modelle bekommen Körperpunkte auf feste 30 Hz umgerechnet (lineare Interpolation, ein Bild Vorlauf). Abstände in der Zeit stehen immer in Sekunden.

**Tempo**: Die Kette des Durchstichs braucht auf dem M5 Pro höchstens 0,8 mal die Videodauer, die volle Kette ab Slice 4 höchstens 1,0 mal (gemessen auf drei Referenzvideos, das einmalige Übersetzen der Modelle für CoreML liegt im Modellspeicher und zählt nicht).

**Zusagezeit je Ereignisart**: Ein Ergebnis zur Zeit `t` steht fest, sobald alle Bilder und der Ton bis `t + L` verarbeitet sind; `L` hängt von der Art ab (Konstante `COMMIT_LATENCY_S` im Crate `domain`). Kein Fenster einer Stufe reicht über `L` der Ereignisse hinaus, die es beeinflusst.

| Ergebnis | `L` | Längstes Fenster dahinter |
|---|---|---|
| Abschnittsart zur Zeit `t` | 2,0 s | Schnitterkennung, 50 Bilder Vorlauf |
| `strike` (mit Ergebnis und Wucht) | 2,5 s | Wucht: Kontakt (höchstens 0,6 s nach Beginn) plus 1,0 s |
| `defense` | 3,0 s | Schlag des Gegners plus 0,3 s Kopfweg |
| `clinch`, `referee_break` | 1,0 s nach dem Ende | |
| `knockdown` | 3,0 s | 1 s Bodenkontakt oder Beginn des Zählens |
| `stance_switch` | 3,5 s | 3 s neue Auslage |
| `standing_count` | 4,0 s | 3 s Zählen |
| `referee_pause` | 6,0 s | 5 s Unterbrechung |
| `round_start`, `round_end` | 5,0 s mit Gong, sonst 25,0 s | Gong plus oder minus 3 s, sonst 20 s Pausenzustand |
| `bout_end` | 10,0 s | Abbruchzustand |

`seq` eines Ereignisses folgt dem Zeitpunkt seiner Zusage (`t_video_s + L`), bei Gleichstand `t_video_s`, dann der Reihenfolge der Arten in dieser Tabelle; der Upload bildet diese Reihenfolge genau nach.

**Upload und live gleich**: Jede Stufe ist ein Baustein mit `push` (nächstes Stück Eingang) und `flush` (Ende); Zustand nur aus der Vergangenheit und dem erlaubten Vorlauf. Der Upload treibt dieselben Bausteine Stück für Stück (je 2 s) und speichert ihre Ausgänge als Zwischenspeicher; live treibt sie im Takt der Bilder. Modelle werden in beiden Fällen mit denselben festen Fenstergrößen aufgerufen. Alles, was sonst über das ganze Video rechnen würde, läuft laufend: Gruppen über eingefrorene und laufend nachgeführte Mittelpunkte, Mediane als laufende Mediane mit Startwert, Zustandsglättung als Vorwärtsfilter mit fester Verzögerung innerhalb von `L`. Nur die Abendaufnahmen, das Training und das Aufräumen des Zwischenspeichers laufen ausschließlich offline.

**Ecken**: Alle Stufen rechnen mit den Gruppen A und B. Erst `corners` legt fest, welche Gruppe rot und welche blau ist, und erst `write` schreibt die Ecken in `actor_corner` und `target_corner`; die Zuordnung steht in `analysis_run.corner_map`. Ein Tausch der Ecken rechnet deshalb nur `corners` und `write` neu. `corners_confirmed` ist wahr, wenn der aktuelle Lauf die Methode `override` hat (Bestätigung), oder wenn die aufgelöste Aufstellung `corners_known = true` hat und die Farbmethode mit Sicherheit ab 0,9 zur selben Zuordnung kommt. Solange es falsch ist, zählen die Kennzahlen nur je Ecke: `GET /api/v1/bouts/{id}/stats` trägt `corners_confirmed = false`, und Kämpferprofile, Ratings und Trainingsdaten je Kämpfer nutzen den Kampf nicht. Ein Lauf mit offener Bestätigung wird trotzdem aktuell und trägt `needs_corner_confirmation`.

**Zwischenspeicher**: Schlüssel einer Stufe = `sha256` über ihre Codeversion, ihre Eingänge (Schlüssel der Eingangsstufen, Inhalt der genutzten Überschreibungen, Fenster des Videos), die Prüfsumme der Arbeitskopie, ihre Modellversionen samt ONNX Runtime Version und Ausführungsart (CPU oder CoreML) und den Abschnitt der Stufe in `backend/config/analysis.toml` (alle Schwellen und Gewichte stehen dort, nicht im Code). Dateien liegen unter `analysis/<schlüssel>/`, werden erst unter einem vorläufigen Namen geschrieben und dann umbenannt, und eine `manifest.json` nennt Dateien und Prüfsummen. Bilder selbst werden nie gespeichert; eine Stufe, die Bilder braucht und neu rechnet, dekodiert nur ihre Fenster neu (ffmpeg mit genauer Suche, überlappende Fenster zusammengelegt). Ein Auftrag `media.gc` löscht Einträge, auf die seit 30 Tagen kein Lauf mehr zeigt. Dateien sind NPZ (in Rust und Python lesbar) oder JSON; der Lauf nennt sie in `analysis_run.artifacts`.

**Neu rechnen**: Abschnittskorrektur → neuer Lauf ab `segments` (Erkennung, Spuren und Haltung bleiben); Rundenkorrektur → ab `rounds`; Eckenbestätigung → ab `corners`. Basis ist der aktuelle Lauf, sonst `base_run_id`. Ein abgestürzter Worker setzt denselben Lauf nach der Wiederaufnahme des Auftrags (Spec 0001) ab der ersten nicht fertigen Stufe fort; ein neuer Lauf entsteht nur durch einen neuen Start.

**Modelle** (Namen in `backend/config/models.toml`, Format nach Spec 0001b)

| Name | Aufgabe | Herkunft | ab Slice |
|---|---|---|---|
| `person-detector` | Personen finden | D-FINE S, vortrainiert auf COCO, später auf Boxbilder nachtrainiert | 1 |
| `pose` | 17 Körperpunkte | RTMPose m (256 × 192), später nachtrainiert; RTMO (ein Schritt für alle Personen) als Ersatz, falls der Tempotest es verlangt | 1 |
| `shot-boundary` | Schnitte | TransNetV2 | 1 |
| `segment-classifier` | Art eines Abschnitts | eigenes Modell | 1 |
| `gong-detector` | Gong im Ton | eigenes Modell | 1 |
| `strike-spotter` | Schläge finden | eigenes Modell (Version 1 auf 20 Runden, Version 2 voll) | 1 |
| `strike-outcome` | Ergebnis je Schlag | eigenes Modell | 4 |
| `ring-keypoints` | Ringecken | eigenes Modell | 4 |
| `bout-state` | Kampfzustand je Sekunde | eigenes Modell | 4 |
| `event-classifier` | Anzählen, Ringrichterhandlungen | eigenes Modell | 4 |
| `impact` | gelernte Wucht | eigenes Modell | nach Slice 4 |
| `evening-state` | Zustand je Sekunde in Abendaufnahmen | eigenes Modell | 6 |

Eigene Modelle entstehen in der ML Werkbank (Spec 0001b) und verlassen sie als ONNX. Die Wuchtformel ist kein Modell, sondern versionierter Code im Crate `domain` (`impact_formula_v1`). Der erste Bauschritt ist ein Tempotest von `person-detector` und `pose` mit CoreML auf dem M5 Pro; reicht er nicht, läuft die Erkennung auf jedem zweiten Analysebild mit Fortschreibung durch den Tracker, oder `pose` wechselt auf RTMO.

**Trainingsdaten je eigenem Modell** (Markierer ist Claude, Kontrollmenge nach Spec F: `control_v1` in [Spec 0006b](../0006-videokorpus-training/0006-markieren.md))

| Modell | Daten | Menge | Aufteilung | Slice |
|---|---|---|---|---|
| `segment-classifier` | Abschnitte mit Art | 1: alle Abschnitte der 10 Fernseh Startvideos; 4: mindestens 30 Fernsehkämpfe, 10 Amateurvideos | nach Video getrennt | 1, 4 |
| `gong-detector` | Gongzeiten | alle Gongs der 20 Startvideos plus Gegenbeispiele | nach Video getrennt | 1 |
| `strike-spotter` | Schlagbeginn, Ecke, Hand (Version 2 zusätzlich Technik, Ziel) | 1: 20 Runden; 2: Markierungen aus Spec F | Kreuzvalidierung nach Video (1), Kontrollmenge (2) | 1, 4 |
| `strike-outcome` | Ergebnis je Schlag | Markierungen aus Spec F | Kontrollmenge | 4 |
| `ring-keypoints` | vier Ringecken je Bild | 300 bis 500 Bilder aus mindestens 15 Hallen | nach Halle getrennt | 4 |
| `bout-state` | Zustand je Sekunde | 40 Kämpfe | nach Video getrennt | 4 |
| `event-classifier` | Anzählen, Trennen | alle Vorkommen in 60 Amateurkämpfen | nach Video getrennt | 4 |
| `impact` | Wucht in drei Stufen, Knockdowns | gelandete Schläge der Kontrollmenge und der Markierungen aus Spec F | Bewertung und Messlatte getrennt | nach 4 |
| `evening-state` | Zustand je Sekunde | mindestens 5 ganze Abende | nach Abend getrennt | 6 |

Claude kann Ton nicht hören: Gongs werden über Kandidaten aus der Lautstärke und Bilder des Spektrums (Spektrogramme) markiert, gegengeprüft am Bild (Kämpfer lösen sich aus den Ecken, Runde beginnt).

**Wem welche Tabelle gehört (Ergänzung zu Spec 0002)**

| Spec | Tabellen |
|---|---|
| D (dieses Spec) | `video_segment`, `segment_override`, `round_override`, `corner_override`, `ring_track`, `event_recording`, `recording_segment` |

Spec D schreibt `analysis_run`, `round_segment` und `bout_event` nur über die Funktionen von Spec B.

**Code und Prozesse**: Die Stufen leben im Crate `vision` (Spec 0001), der Stufenrahmen mit `push`, `flush`, Zwischenspeicher und Taktgeber für Upload und live im Modul `vision::pipeline`. Tracking über das Crate `trackforge` (ByteTrack) mit einer eigenen dünnen Schicht für Aussehen und Gruppen. Der Analyseworker (`worker --role analysis`) führt Aufträge `analysis.run` (ein Auftrag je Lauf) und `recording.split` (Teilspec Abendaufnahmen) aus, einen Auftrag gleichzeitig je Prozess; Abbruch wird zwischen zwei Stücken von 2 s geprüft. Fortschritt `job.progress` nach festen Gewichten: `decode` mit `detect`, `track`, `pose` zusammen 0,70, `segments` 0,05, `groups` 0,05, `audio` 0,02, `rounds` 0,02, `strikes` 0,06, `write` 0,10; ab Slice 4 teilen sich `ring`, `events`, `outcome`, `defense` 0,20 der ersten Gruppe.

**Befehle für Claude** (Unterbefehle von `api`, wie in Spec 0003)

| Befehl | Zweck |
|---|---|
| `api analysis run <bout_video_id> [--from-stage <stufe>]` | Lauf starten, optional ab einer Stufe neu |
| `api analysis status <run_id>` | Stand je Stufe, Fehlercode, Dauer |
| `api analysis confirm-corners <bout_id> --run <run_id> --a <fighter_id> --a-corner red\|blue --reason <text>` | Eckenbestätigung |
| `api analysis round-override <bout_video_id> --file <json> --reason <text>` | Rundenzeiten von Hand |
| `api analysis segment-override <bout_video_id> --start <s> --end <s> --kind <art> --reason <text>` | Abschnitt von Hand |
| `api analysis revoke-override <override_id> --reason <text>` | Abschnitts oder Rundenkorrektur zurücknehmen |
| `api analysis cancel <run_id>` | Lauf abbrechen |
| `api analysis list <bout_video_id>` | Läufe eines Videos |

**Änderungen an Spec 0002** (dort eingetragen, mit Datum 30.10.2026)
1. `analysis_run` bekommt `stages` (jsonb: je Stufe `status`, `started_at`, `finished_at`, `cache_key`, `cache_hit`, `warnings`), `from_stage` (Stufe, ab der neu gerechnet wurde), `corner_map` (jsonb: je Gruppe `corner`, `method`, `confidence`) und `needs_corner_confirmation` (bool); der Prüfpfad bekommt die Aktionen `analysis.corner_confirm`, `analysis.round_override`, `analysis.segment_override`.
2. Taxonomie Version 2: neue Begriffsarten `segment_kind` (`live_ring`, `replay`, `crowd`, `closeup`, `graphic`, `other`) und `ring_zone` (`center`, `mid`, `ropes`, `corner`); bei `strike` dürfen `technique`, `target` und `outcome_probs` leer sein und heißen dann „nicht klassifiziert“ (das Modell dieser Version kann es noch nicht); `thrown_jab`, `thrown_power`, `thrown_head` und `thrown_body` zählen solche Schläge nicht, `thrown_total` schon.
3. Kennzahlen Version 2 (Teilspec Ereignisse und Ring): Ringzeit, Distanz, Druck, Defensive, Konter.
4. `GET /api/v1/bouts/{id}/stats` liefert `corners_confirmed`.
5. Übertragung von Korrekturen (Spec 0002c, AC-5): Ändert sich `corner_map` zwischen altem und neuem Lauf, werden die Ecken der Korrekturen über die Gruppen übersetzt (alte Ecke → Gruppe → neue Ecke). Über Videos hinweg wird nur übertragen, wenn beide Läufe `corners_confirmed` haben; sonst `needs_review` mit Grund `corners_unconfirmed`.
6. `ring_track` schreibt Spec D über eine Funktion im Crate `db` in derselben Transaktion wie die Ereignisse; sichtbar nur für den aktuellen Lauf.

**Änderungen an Spec 0001**: `worker --role analysis` als ausdrückliche Rolle neben `--role data`; Auftragsarten `analysis.run`, `recording.split`, `media.gc`. Die Arbeitskopie (`media.normalize`) entflechtet Halbbilder mit `bwdif`, wenn ffprobe eine Halbbildreihenfolge meldet (etwa 1080i50), und dreht nach den Drehangaben des Originals, sodass jedes Bild aufrecht und als Vollbild vorliegt.

**Konfiguration**: keine neuen Geheimnisse. `MODEL_DIR` und `MEDIA_ROOT` aus Spec 0001; `ANALYSIS_DECODE_HEIGHT` (Standard 1080, höchstens die Höhe des Videos); `COREML_CACHE_DIR` (Speicher der übersetzten Modelle). Alle Schwellen und Gewichte stehen in `backend/config/analysis.toml` (eingecheckt, ein Abschnitt je Stufe).

## Decision

**Chosen option**: Option 1: eine Kette kleiner Stufen auf Körperhaltung, mit vortrainierter Personen und Haltungserkennung, eigenen kleinen zeitlichen Modellen für Schläge, Treffer, Runden und Ereignisse, fester Zusagezeit je Ereignisart (Schläge 2,5 s), Gruppen statt Ecken bis zum Schreiben und Zwischenspeicher je Stufe nach Abhängigkeitsplan (Details in [rationale.md](rationale.md)).

**Implementation skills**: `computer-vision-opencv` (`mindrally/skills`, `~/.claude/skills/computer-vision-opencv/`) · `pytorch-patterns` (`affaan-m/ecc`, `~/.claude/skills/pytorch-patterns/`) · `ffmpeg` (`~/.claude/skills/ffmpeg/`) · `mlflow-docs` (`mlflow/skills`, `~/.claude/skills/mlflow-docs/`) · `rust-concurrency` (`full-stack-skills/rust-skills`, `~/.claude/skills/rust-concurrency/`) · `m10-performance` (`actionbook/rust-skills`, `~/.claude/skills/m10-performance/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`)

## Consequences

**Positive**:
- Dieselben Modelle laufen für Upload und live; die Gleichheit ist testbar.
- Ein neues Schlag oder Treffermodell rechnet nur die hinteren Stufen neu; Tracking und Haltung bleiben im Zwischenspeicher.
- Körperpunkte statt Rohbilder halten die eigenen Modelle klein und schnell; Bildausschnitte braucht nur das Treffermodell.
- Fernseh und Amateurvideos laufen ab dem Durchstich durch dieselbe Kette.

**Negative / tradeoffs**:
- Der Durchstich wird größer: Schnitterkennung, Abschnittsarten und 20 markierte Runden kommen vor die erste Schlagzahl.
- Das erste Schlagmodell lernt aus nur 20 Runden und ist entsprechend grob; die Zielwerte aus F17 erreicht erst Version 2 mit den Markierungen aus Spec F.
- Was die Körperhaltung nicht sieht (verdeckte Hände, Rücken zur Kamera), bleibt unsicher; das Treffermodell braucht deshalb zusätzlich Bildausschnitte und Ton.
- Abstände stehen in Rumpflängen statt Metern, weil die Ringgröße meist unbekannt ist.

**Neutral**:
- Spec 0002 ändert sich an sechs Stellen (oben).
- Die Abschnitts, Runden und Eckenkorrekturen starten einen neuen Lauf ab der betroffenen Stufe, statt einzelne Ereignisse zu ändern; Korrekturen an Ereignissen werden dabei nach Spec 0002 übertragen.
- Rundenenden ohne Gong stehen live erst nach 25 s fest; Marktsperren hängen dort am Operator (Spec H).
- Im Fernsehen sind selten alle vier Ringecken im Bild; Positionswerte kommen deshalb vor allem aus festen Kameras und weiten Einstellungen.

## Follow-up

- [x] Spec 0002, Spec 0001 und `design.md` (12.3, 12.4) an den oben genannten Stellen angepasst (Änderungsvermerke dort).
- [x] Spec F übernimmt das Markierformat `strike_labels_v1` (Teilspec Ablauf) oder wandelt es um; das Markierwerkzeug wählt Spec F (erledigt in Spec 0006b: Umwandlung zu `strike_labels_v2`, Label Studio).
- [ ] Spec E nutzt `corners_confirmed` und die Kennzahlen Version 2.
- [x] Spec G und H: Liveeingang liefert Bilder und Ton in dieselbe Kette; die Zusagezeiten je Ereignisart (Tabelle oben) sind der Ausgangspunkt für Marktsperren (Teil G erledigt in Spec 0007: Stufe `signals` und Sperrregeln; Teil H erledigt in Spec 0008: Liveworker liest per SRT, Raster nach Zeitstempel, je Livekampf eine neue Kette ab `start_s`).
- [ ] `computer-vision-opencv`, `pytorch-patterns`, `ffmpeg`, `m10-performance` im `## Agent skills` Abschnitt von `AGENTS.md` eintragen (`/audit` oder `/sync`), verschachtelt unter `crates/vision` und `ml/`.

## Rationale

Begründung, Optionen und Belege: siehe [rationale.md](rationale.md).
