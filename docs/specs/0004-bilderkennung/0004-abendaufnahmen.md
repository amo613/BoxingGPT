# 0004e. Abend in Kämpfe zerlegen

## Summary

Veranstalter und Vereine filmen oft einen ganzen Abend am Stück. BoxingGPT findet in so einer Aufnahme Beginn und Ende jedes Kampfes, ordnet jeden Abschnitt dem passenden Kampf der Kampfkarte zu und analysiert danach jeden Kampf einzeln. Eine falsche Zuordnung oder eine verschobene Grenze lässt sich mit einem Schritt korrigieren, etwa durch Ziehen in der Abendansicht.

## Requirements

**User stories**:
- Als Veranstalter oder Analyst will ich eine mehrstündige Aufnahme hochladen und automatisch einzelne Kämpfe bekommen.
- Als Claude will ich eine falsche Zuordnung mit einem Schritt richtigstellen.

**Acceptance criteria**:
- **AC-1**: `POST /api/v1/events/{id}/recordings` mit `media_asset_id` legt eine `event_recording` an und reiht `recording.split` ein; der Auftrag tastet die Aufnahme mit 2 Bildern je Sekunde ab und ordnet jede Sekunde einem Zustand zu (`fighting`, `break`, `between_bouts`, `other`).
- **AC-2**: Ein Kampf ist eine Folge von `fighting` und `break` mit mindestens einer `fighting` Phase ab 60 s; eine neue Grenze entsteht nach mindestens 120 s `between_bouts` oder wenn sich das Aussehen der Kämpfer deutlich ändert. Auf mindestens 5 Abenden der Kontrollmenge liegen 90 % der Grenzen höchstens 30 s neben den markierten.
- **AC-3**: Jeder erkannte Kampf wird einem Kampf der Kampfkarte des Events zugeordnet (Reihenfolge `card_order`, sonst Reihenfolge der Kämpfe am Tag), über Reihenfolge, erwartete Dauer (geplante Runden mal Rundenlänge plus Pausen) und Aussehenswechsel; mindestens 90 % richtig auf der Kontrollmenge. Jede Zuordnung trägt eine Sicherheit.
- **AC-4**: Zuordnungen mit Sicherheit ab 0,8 werden sofort zu `bout_video` Zeilen (`linked_by = evening_split`, `start_s`, `end_s`, dieselbe Arbeitskopie), und für jede wird ein Analyselauf eingereiht; die übrigen warten auf Bestätigung in der Abendansicht (12.19) oder per Befehl und werden beim Annehmen genauso behandelt.
- **AC-5**: Eine Korrektur ist ein einziger Schritt: `PATCH /api/v1/recording-segments/{id}` ändert den zugeordneten Kampf (oder tauscht mit einem anderen Abschnitt über `swap_with`) oder die Grenzen; die betroffenen `bout_video` Zeilen werden angepasst und ihre Analyse neu gestartet.
- **AC-6**: Ein erkannter Kampf ohne passenden Eintrag der Kampfkarte bleibt `unassigned`; nach dem Anlegen des Kampfes (Spec 0002) lässt er sich zuordnen.
- **AC-7**: Eine Aufnahme von vier Stunden ist auf dem M5 Pro in höchstens 20 Minuten zerlegt.

## Decision

**Chosen option**: Grobe Abtastung mit 2 Bildern je Sekunde, Zustand je Sekunde über dieselben Merkmale wie `bout-state`, Grenzen über lange Zwischenphasen und Aussehenswechsel, Zuordnung zur Kampfkarte als Ausrichtung zweier Folgen (dynamische Programmierung).

Kurze Begründung: Für Grenzen reicht eine grobe Abtastung; die teure Analyse läuft danach nur auf den Kampfabschnitten. Die Kampfkarte gibt die Reihenfolge vor, deshalb ist die Zuordnung eine Ausrichtung zweier Folgen mit Kosten für Dauerabweichung und Aussehen, kein Erkennen von Personen. Zweitbeste Wahl wäre das Lesen eingeblendeter Namen gewesen; das gibt es nur bei Übertragungen und kommt bei Bedarf als zusätzlicher Hinweis dazu.

## Feature design

### Abtastung und Zustand

Die Zerlegung läuft nur offline (keine Liveanforderung). Abtastung: Liegen Schlüsselbilder höchstens 1 s auseinander, dekodiert ffmpeg nur diese (`-skip_frame nokey`), sonst springt es in Schritten von 0,5 s; dazu der Ton. Je Sekunde: Zahl der Personen im Ring, Bewegung der zwei aktivsten Personen, Gongwert, Abschnittsart, Aussehensvektor der zwei aktivsten Personen. Eigenes kleines Modell `evening-state` auf diesen Merkmalen mit den Zuständen `fighting`, `break`, `between_bouts` (Ring leer, Ansagen, viele Personen ohne Boxhaltung), `other`, trainiert auf mindestens 5 markierten Abenden (Claude, nach Abend getrennt), danach Glättung über ein Zustandsmodell (offline, beide Richtungen erlaubt).

### Grenzen

- Kampfabschnitt: zusammenhängende `fighting` und `break` Phasen; mindestens eine `fighting` Phase ab 60 s.
- Grenze: `between_bouts` ab 120 s, oder Wechsel des Aussehens (Abstand der Aussehensvektoren über der Schwelle aus dem Training) zwischen zwei `fighting` Phasen.
- Vor und hinter jedem Kampf bleiben 30 s Rand, damit Rundenbeginn und Kampfende sicher im Fenster liegen.

### Zuordnung zur Kampfkarte

Ausrichtung der erkannten Kämpfe auf die Karte in Reihenfolge: Kosten aus der Abweichung der Dauer von der erwarteten Dauer, einem Aufschlag für ausgelassene Kartenplätze (abgesagte Kämpfe) und für überzählige Abschnitte (Schaukampf, nicht in den Daten). Sicherheit je Zuordnung aus dem Abstand zur zweitbesten Ausrichtung. Bei Amateurturnieren mit roter und blauer Kleidung hilft der Farbwechsel nicht; dort tragen Reihenfolge und Dauer die Zuordnung, und unsichere Abschnitte bleiben `proposed`.

### Datenmodell (Tabellen dieses Teilspecs)

`event_recording`: `id`, `event_id`, `media_asset_id` (Arbeitskopie), `status` (`queued`, `running`, `succeeded`, `failed`), `job_id`, `error`, `created_at`, `finished_at`.

`recording_segment`
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid | ja | |
| `recording_id` | uuid | ja | |
| `ordinal` | int | ja | Reihenfolge im Abend |
| `start_s`, `end_s` | float8 | ja | mit Rand |
| `bout_id` | uuid | nein | leer bei `unassigned` |
| `status` | text | ja | `proposed`, `accepted`, `unassigned` |
| `confidence` | float8 | ja | |
| `source` | text | ja | `model`, `manual` |
| `bout_video_id` | uuid | nein | gesetzt, sobald angenommen |
| `created_at`, `updated_at` | timestamptz | ja | |

Eindeutig (`recording_id`, `ordinal`); ein Kampf höchstens einmal je Aufnahme. Änderungen von Hand stehen im Prüfpfad (`recording.segment_update`). Ein Tausch (`swap_with`) ändert beide Abschnitte und beide `bout_video` Zeilen in einer Transaktion mit aufgeschobener Eindeutigkeitsprüfung; läuft für eines der beiden Videos gerade eine Analyse, wird mit 409 `run_active` abgelehnt und nichts geändert.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/events/{id}/recordings` | POST | `media_asset_id` | Aufnahme (`queued`), 202 | angemeldet | 404, 409 (Aufnahme schon vorhanden), 422 (keine Arbeitskopie) |
| `/api/v1/recordings/{id}` | GET | | Status, Abschnitte mit Zuordnung, Sicherheit, Zuständen je Minute für die Zeitleiste | angemeldet | 404 |
| `/api/v1/recording-segments/{id}` | PATCH | `bout_id` oder `swap_with` oder `start_s` und `end_s`, `accept`, `reason` | Abschnitt, betroffene `bout_video`, neue Läufe | angemeldet | 404, 409 (Kampf schon einem anderen Abschnitt zugeordnet, ohne `swap_with`), 422 (Grenzen überlappen) |

Befehl für Claude: `api analysis recording-fix <segment_id> (--bout <id> | --swap <segment_id> | --start <s> --end <s>) --reason <text>`.

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Zuordnung | Kampfkarte | `bout` des Events nach `card_order`, sonst nach `id` |
| Zuordnung | erwartete Dauer | `bout.scheduled_rounds` mal `scheduled_round_length_s` plus Pausen aus dem Regelwerk |
| Annehmen | Schwelle | Sicherheit ab 0,8 |
| `bout_video` | Fenster | `start_s`, `end_s` des Abschnitts |
| Analyse | Zeitachse | `t_video_s` bleibt die Zeit der ganzen Aufnahme |

### Key invariants
- Abschnitte einer Aufnahme überlappen nicht.
- Ein Kampf ist höchstens einem Abschnitt je Aufnahme zugeordnet.
- Eine Analyse eines Abendabschnitts liest nur Bilder in seinem Fenster.

### Security model
Wie im Teilspec Ablauf; Änderungen im Prüfpfad.

### Critical test scenarios
- Abend mit 8 Kämpfen und einem abgesagten: 8 Abschnitte, die Lücke in der Karte wird übersprungen, verifies **AC-2**, **AC-3**.
- Schaukampf, der nicht in der Karte steht: `unassigned`, verifies **AC-6**.
- Tausch zweier falsch zugeordneter Kämpfe in einem Schritt; beide Analysen starten neu, verifies **AC-5**.
- Unsichere Zuordnung bleibt `proposed`, bis sie bestätigt wird, verifies **AC-4**.
- Tempo: vier Stunden in höchstens 20 Minuten, verifies **AC-7**.

## Build plan

Slice 6:
1. Migration `event_recording`, `recording_segment`; Auftrag `recording.split` mit grober Abtastung, satisfies **AC-1**, **AC-7**
2. Modell `evening-state` auf 5 markierten Abenden, Grenzen, satisfies **AC-2**
3. Ausrichtung auf die Kampfkarte, Annehmen ab 0,8, `bout_video` anlegen, satisfies **AC-3**, **AC-4**, **AC-6**
4. Korrektur in einem Schritt (Endpunkt, Befehl, Abendansicht 12.19), satisfies **AC-5**
