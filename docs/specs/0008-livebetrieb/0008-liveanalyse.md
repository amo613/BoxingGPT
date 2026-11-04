# 0008b. Liveanalyse in Echtzeit

## Summary

Ein Liveworker auf deinem Mac holt den Stream vom Eingangsserver und lässt dieselbe Erkennung wie beim Upload Bild für Bild laufen (Spec D), dazu die Liveprognose (Spec G). Jeder Kampf des Abends bekommt einen eigenen Livelauf, den die Livekontrolle mit „Kampf beginnt“ startet. Die Verarbeitung liegt höchstens 2 s hinter dem Bild; Ereignisse kommen zusätzlich mit ihrer festen Zusagezeit. Die spätere Auswertung der Aufnahme liefert dieselben Ereignisse.

## Requirements

**User stories**:
- Als Betreiber will ich in der Livekontrolle den laufenden Kampf wählen und sofort Ereignisse und Wahrscheinlichkeiten sehen.
- Als Wettpartner (später) will ich, dass Livedaten und spätere Auswertung übereinstimmen.

**Acceptance criteria**:
- **AC-1**: `worker --role live` übernimmt den Auftrag `live.run` einer Sitzung (eingereiht beim Anlegen, Teilspec Eingang AC-1; einen zur Zeit je Prozess), liest den Stream per SRT und hält ihn bis zum Ende der Sitzung; Herzschlag nach Spec 0001.
- **AC-2**: `POST /api/v1/live-sessions/{id}/bouts` mit `bout_id` (der Kampf gehört zum Event der Sitzung) legt ein `bout_video` (`linked_by = live`, `live_session_id`, ohne Medium) und einen `analysis_run` mit `mode = live` an. `start_s` setzt die API aus der Livezeit der letzten Zustandsmeldung des Liveworkers minus `bout_start_margin_s` (10 s, `analysis.toml`), nie vor dem `end_s` des vorigen Kampfes; kam seit 3 s keine Zustandsmeldung, antwortet sie 409 `worker_unreachable`. Der Liveworker bemerkt den neuen Kampf innerhalb 1 s (`LISTEN live_command`, dazu Abfrage jede Sekunde) und startet eine neue Kette ab `start_s` aus seinem Puffer. Je Sitzung läuft höchstens ein Kampf (Teilindex auf `live_session_id` für Zeilen ohne `end_s`; sonst 409 `bout_running`); wurde derselbe Kampf in dieser Sitzung schon beendet, 409 `bout_already_run`. Hat der Kampf noch kein Hauptvideo, wird dieses `bout_video` Hauptvideo.
- **AC-3**: Ein Kampf endet mit `POST /api/v1/bout-videos/{id}/end-live` (`end_s` = Livezeit der letzten Zustandsmeldung; ein zweiter Aufruf liefert 200 mit dem Stand) oder automatisch 30 s nach einem zugesagten `bout_end`; der Liveworker schreibt die letzten Ereignisse (`flush`), der Lauf wird `succeeded` und bleibt der aktuelle Lauf, auch nach `live.finalize`.
- **AC-4**: Die Kette läuft im Takt der Bilder mit `push` (Spec 0004); jedes zugesagte Ereignis wird sofort geschrieben (mit Erhöhung von `bout.change_seq`, Spec 0002) und an `inplay` übergeben (Spec 0007b). Raster: `grid_fps` ist die über die ersten 10 s gemessene Bildrate, gerundet auf 25, 30, 50 oder 60, gespeichert in `live_session.timeline`; die Analyserate folgt daraus wie in Spec 0004. Bilder werden nach ihrem Zeitstempel auf das Raster gelegt; Lücken bis 0,5 s füllt das vorige Bild, längere Lücken sind Lücken im Sinne von AC-6. Dieselbe Regel nutzt `live.finalize` für die Aufnahme.
- **AC-5**: Verzögerung `lag` = jetzt minus (`wall_start` der Sitzung plus `t_video_s` des gerade verarbeiteten Bildes), also einschließlich allem, was im Puffer wartet. Sie liegt über ein ganzes Testevent im 95. Perzentil bei höchstens 2 s auf dem M5 Pro mit der vollen Kette; ein Ereignis steht damit spätestens nach seiner Zusagezeit plus dieser Verzögerung fest. Der Liveworker meldet sie jede Sekunde (für Spec 0007b und 12.20).
- **AC-6**: Liegt `lag` über `LIVE_BUFFER_S` (Standard 10 s), springt der Liveworker auf das neueste Bild, beginnt im laufenden Kampf eine neue Kette im selben `analysis_run` (`seq` fortgesetzt), verlangt eine neue Eckenbestätigung (bis dahin `no_data`, Spec 0007b) und speichert die übersprungene Zeit als Hinweis im Lauf.
- **AC-7**: Die Auswertung der Analyseaufnahme im Fenster eines Livekampfes (offline, nach `live.finalize`) ergibt dieselben Ereignisse wie der Livelauf, mit Zeiten innerhalb eines Analysebildes und Wahrscheinlichkeiten und Wucht innerhalb 0,02 (die Aufnahme ist neu kodiert, deshalb nicht bitgleich), außer in Lücken nach AC-4 und AC-6 und je 5 s nach einem Neubeginn der Kette.
- **AC-8**: Im Status `preview` und `live` prüft der Liveworker einmal je Sekunde den Aufbau am Stream (Teilspec Kamera AC-2) und schreibt das Ergebnis nach `live_session.setup`.
- **AC-9**: Startet der Liveworker neu, übernimmt er seinen eigenen `live.run` sofort (gleiche Kennung `locked_by`), ein anderer Liveworker erst nach der Regel für verwaiste Aufträge (60 s, Spec 0001). Er liest `wall_start` und Abschnitte aus `live_session.timeline`, öffnet einen neuen Abschnitt, beginnt im laufenden Kampf eine neue Kette wie in AC-6 und verlangt eine neue Eckenbestätigung.
- **AC-10**: Jede Sekunde sendet der Liveworker den Zustand der Sitzung (`NOTIFY live_health`: Livezeit, Sender verbunden, Bilder je Sekunde, Bitrate, `lag`, Alter des letzten Bildes, laufender Kampf); die API nutzt die Livezeit für AC-2 und AC-3, die Livekontrolle zeigt den Zustand oben (12.20).

## Decision

**Chosen option**: Ein eigener Workertyp auf dem Mac, der den Stream dauerhaft hält, je Kampf eine neue Kette der bestehenden Erkennung startet und Ereignisse und Liveprognose im selben Prozess verarbeitet.

Kurze Begründung: Die Erkennung kann schon live (Spec D, `push` und `flush`, feste Zusagezeiten); es fehlen nur der Stream als Eingang und der Wechsel der Kämpfe. Ein Prozess für Stream, Erkennung und Prognose spart jeden Netzweg im heißen Pfad. Der Mac bleibt der Rechner, weil Railway keine GPUs hat. Zweitbeste Wahl wäre ein Mietrechner mit GPU gewesen; teurer und für wenige Events im Monat unnötig.

## Feature design

### Ablauf eines Abends

1. Betreiber legt die Sitzung an (Teilspec Eingang), Kamera verbindet sich, `live.run` startet (Vorschau und Einrichtungsprüfung).
2. „Live gehen“ (Teilspec Kamera oder Livekontrolle): Status `live`.
3. Je Kampf: „Kampf beginnt“ in der Livekontrolle (Kampf aus der Karte des Events), Eckenbestätigung über die Ausschnitte der Gruppen (Spec 0004a), Prognose läuft (Spec 0007b), „Kampf vorbei“ oder automatisch nach `bout_end`.
4. Ende der Sitzung, `live.finalize` (Teilspec Eingang).

### Datenmodell

Keine neue Tabelle. `bout_video` bekommt `live_session_id` (Fremdschlüssel, leer außer bei Livekämpfen) und den Wert `live` für `linked_by`; `media_asset_id` bleibt leer, bis `live.finalize` die Aufnahme einträgt; Teilindex eindeutig auf `live_session_id` für Zeilen mit `linked_by = live` und leerem `end_s`. `analysis_run.mode = live` gibt es schon (Spec 0002). Zwischenspeicher und Belege eines Livelaufs schreibt der Liveworker wie offline über `object_store` in den Medienspeicher.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/live-sessions/{id}/bouts` | POST | `bout_id` | `bout_video`, `analysis_run` | angemeldet | 404, 409 `bout_running`, `bout_already_run`, `session_not_live`, `worker_unreachable`, 422 (Kampf nicht im Event) |
| `/api/v1/bout-videos/{id}/end-live` | POST | | `bout_video` mit `end_s` (zweiter Aufruf 200) | angemeldet | 404, 409 `worker_unreachable` |
| `/api/v1/live-sessions/{id}/stream` | GET (WebSocket) | | Zustand jede Sekunde, Einrichtungsprüfung, Wechsel der Kämpfe | angemeldet | 404 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Kampf beginnt | `start_s` | Livezeit aus `live_health` minus `bout_start_margin_s`, nicht vor dem vorigen `end_s` |
| Kampf beginnt | Kampf | Karte des Events (`bout.event_id`) |
| Kette | Modelle, Schwellen | `models.toml`, `analysis.toml` (wie offline) |
| Verzögerung | `lag` | jetzt minus (`wall_start` der Sitzung plus `t_video_s` des verarbeiteten Bildes) |
| Kampf endet automatisch | Zeit | zugesagtes `bout_end` plus 30 s |
| Zustand | Bitrate, Bilder je Sekunde | Statistik des SRT Empfangs im Liveworker |

### Key invariants

- Je Sitzung höchstens ein laufender Livekampf.
- Livelauf und spätere Auswertung derselben Aufnahme nutzen dieselbe Kette und dieselben Modelle.

### Security model

Kämpfe starten und beenden für angemeldete Nutzer; der Liveworker liest nur mit eigenem Token.

### Configuration required

- `LIVE_BUFFER_S`: Verzögerung, ab der der Liveworker springt (Standard 10)
- `analysis.toml`: `bout_start_margin_s` (10)
- `RELAY_HOST`, `RELAY_SRT_PASSPHRASE`, `RELAY_READ_TOKEN`: aus dem Teilspec Eingang

### Critical test scenarios

- Abend mit drei Kämpfen: je Kampf ein Lauf, Ereignisse live, Ende nach `bout_end`, verifies **AC-2**, **AC-3**, **AC-4**.
- Zweiter Kampf ohne Ende des ersten: 409, verifies **AC-2**.
- Testevent: Verzögerung im 95. Perzentil höchstens 2 s, verifies **AC-5**.
- Künstlich verlangsamte Kette: Sprung auf das neueste Bild, neue Kette, Lücke gemeldet, verifies **AC-6**.
- Doppelklick auf „Kampf beginnt“: genau ein Livekampf, verifies **AC-2**.
- Liveworker aus: „Kampf beginnt“ ergibt 409 `worker_unreachable`, verifies **AC-2**.
- Livelauf gegen spätere Auswertung derselben Aufnahme: gleiche Ereignisse, verifies **AC-7**.
- Worker beendet in Runde 4: Neustart, Aufnahme mit Lücke, neue Eckenbestätigung, verifies **AC-9**.

## Build plan

Slice 7:
1. Migration der Ergänzungen an `bout_video`; `worker --role live` mit `live.run`, SRT Empfang, Raster, Puffer, Herzschlag, Zustand, satisfies **AC-1**, **AC-4**, **AC-6**, **AC-10**
2. Kämpfe starten und beenden, Kette je Kampf, Schreiben je Ereignis, Anbindung von `inplay`, satisfies **AC-2**, **AC-3**, **AC-4**
3. Einrichtungsprüfung in der Vorschau, satisfies **AC-8**
4. Neustart mitten in der Sitzung, satisfies **AC-9**
5. Testevent: Verzögerung messen, Vergleich mit der späteren Auswertung, satisfies **AC-5**, **AC-7**
