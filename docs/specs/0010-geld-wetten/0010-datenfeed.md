# 0010b. Datenfeed für Wettpartner

## Summary

Wettpartner (zuerst das Wettsystem eurer eigenen Firma) bekommen über eine WebSocket Verbindung alles, was sie zum Anbieten brauchen: Stammdaten des Kampfes, faire Wahrscheinlichkeiten, Status der Märkte, Ereignisse und das offizielle Ergebnis. Jede Nachricht trägt eine fortlaufende Nummer je Kampf; eine Sperre wird in derselben Transaktion wie die Quote geschrieben und kommt deshalb immer vorher an. Lücken holt der Partner über einen Stand und die gespeicherten Nachrichten nach. Abgerechnet wird nur auf das offizielle Ergebnis.

## Requirements

**User stories**:
- Als Wettpartner will ich jede Änderung schnell, vollständig und in der richtigen Reihenfolge.
- Als Wettpartner will ich nach einem Abbruch der Verbindung ohne Lücke weitermachen.

**Acceptance criteria**:
- **AC-1**: Partner verbinden sich direkt mit dem API Host (nicht über das Web): `wss://<api>/feed/v1/stream` mit `Authorization: Bearer <Schlüssel>`. Schlüssel: `bgpt_` plus die ersten 8 Zeichen der Partnerkennung plus 32 zufällige Bytes; gespeichert nur als SHA 256, verglichen in konstanter Zeit; optional nur von erlaubten Adressen (Adresse aus dem Weiterleitungskopf der Railway Kante). Der Partner abonniert alle Livekämpfe oder eine Liste und bekommt jede Nachricht als JSON mit `bout_id`, `seq`, `type`, `t_wall`, `payload`. Typen: `bout` (Kämpfer, Ecken, Regelwerk, geplante Runden, Zeitplan, `adult_eligible` und Altersstatus als Information), `tick` (voller Stand der fairen Wahrscheinlichkeiten je Markt ohne Marge, `t_video_s`, `valid_until`, Modellversion; vor dem Kampf aus der Prognose von Spec 0005b, im Kampf aus Spec 0007 mit `mode = live`, nie aus Wiedergaben), `status` (Status je Markt mit Grund), `event` (Ereignis nach Spec 0002, Korrekturen als `event_correction`), `result` (offizielles Ergebnis), `integrity_alert` (Inhalt nur mit Produkt `integrity`, sonst nur Hülle mit `type` und `seq`, damit keine Lücke entsteht). Jede Sekunde ein `heartbeat` ohne Nummer; fehlt er 3 s, gilt beim Partner alles als gesperrt.
- **AC-2**: `seq` steigt je Kampf lückenlos über alle Typen. Jede Nachricht entsteht in derselben Transaktion wie ihre Ursache (Tick und Sperren aus Spec 0007 im Liveworker, Sperren von Hand in der API, neue Prognose in `prediction.recompute`, Ereignis, Korrektur, Ergebnis, Prüfung eines Fundes); `feed::append` erhöht als letzte Anweisung `UPDATE bout SET feed_seq = feed_seq + 1 … RETURNING` und hält diese Sperre bis zum Commit, deshalb ist die Reihenfolge der Commits je Kampf gleich der Reihenfolge von `seq`. Reihenfolge der Sperren: erst `change_seq`, dann `feed_seq`. Innerhalb einer Transaktion steht `status` immer vor `tick`; so kommt eine Sperre immer vor der nächsten Quote an. Gespeichert werden Ticks nur nach der Regel aus Spec 0007a AC-4.
- **AC-3**: Ausgeliefert wird je Kampf in `seq` Reihenfolge; sieht der Sender eine Lücke, wartet er, statt zu überspringen. Vom Commit bis zum Senden an den Partner vergehen im 99. Perzentil höchstens 200 ms (gemessen bei einem Testevent). Liegt ein Partner mehr als 1.000 Nachrichten oder 5 s zurück, schließt der Server die Verbindung mit Code 1013, und der Partner holt per REST nach.
- **AC-4**: Nachholen: `GET /feed/v1/bouts/{id}/snapshot` liefert den aktuellen Stand (Stammdaten, neuester Tick, Status, Ergebnis) mit seiner `seq`, gelesen in einer Transaktion (`REPEATABLE READ`) zusammen mit `bout.feed_seq`; `GET /feed/v1/bouts/{id}/messages?from_seq=&limit=` liefert gespeicherte Nachrichten (höchstens 1.000 je Abfrage). Nach dem Verbinden schickt der Server zuerst den Stand jedes abonnierten Kampfes.
- **AC-5**: `result` gibt es nur, wenn das aufgelöste Ergebnis eine Angabe der Stufe `official` hat (Kommission, Verband oder Eintrag unseres Teams nach der Verkündung, Spec 0002); unsere Erkennung (`bout_end`) erzeugt nie ein `result`. Ändert sich ein offizielles Ergebnis, folgt `result_correction`.
- **AC-6**: Ansicht 12.29 (nur `admin`): Partner anlegen, Schlüssel erzeugen (einmal im Klartext gezeigt), drehen (der alte Schlüssel gilt danach noch 24 Stunden) und sperren, gebuchte Produkte (`odds`, `integrity`), Verbindungsstatus, Nachrichten je Minute, letzte gesendete `seq` je Kampf und Verbindung, Testkanal mit Beispielnachrichten; das Format steht als JSON Schema und Seite unter `/docs/feed`.
- **AC-7**: Jugendkämpfe sind im Feed mit `adult_eligible = false` enthalten, ohne Sperre (Entscheidung vom 29.10.2026).

## Decision

**Chosen option**: WebSocket in der bestehenden API, Nachrichten als Ausgangsspeicher in Postgres mit Zähler je Kampf, Stand und Nachholen per REST.

Kurze Begründung: Ein Ausgangsspeicher in derselben Transaktion wie die Ursache ist der einfachste Weg zu lückenloser Reihenfolge und „Sperre vor Quote“; der Partner kann jede Lücke selbst schließen. Für wenige Partner reicht die API mit `LISTEN` und WebSocket (Spec 0007); ein Nachrichtensystem wie Kafka käme erst bei vielen Empfängern. Zweitbeste Wahl wäre ein eigener Feeddienst gewesen; mehr Betrieb ohne Gewinn bei wenigen Partnern.

## Feature design

### Datenmodell

`feed_partner`: `id`, `name`, `api_key_hash`, `previous_key_hash` und `previous_key_valid_until` (Übergang beim Drehen), `products` (Liste: `odds`, `integrity`), `allowed_ips` (optional), `active`, `betting_api_url` (Partnerschnittstelle, Teilspec Wetten), `allowed_programs` (Solana Programme, die eine Wette enthalten darf), `created_at`, `last_connected_at`.

`feed_message` (nur anhängen): `bout_id`, `seq`, `type`, `payload` (jsonb), `created_at`; Primärschlüssel (`bout_id`, `seq`).

`bout.feed_seq` (bigint, Standard 0).

### Ablauf

Schreibwege aus Spec 0007 (Tick, Sperre), Spec 0002 (Ereignis, Korrektur, Ergebnis) und Teilspec Integrität rufen `feed::append(tx, bout_id, type, payload)` auf. Nach dem Commit `NOTIFY feed` mit `bout_id` und `seq` (direkte Verbindung, Spec 0008); die API liest je Verbindung und Kampf alles ab der zuletzt gesendeten `seq` aus der Tabelle und sendet es (verpasste Meldungen sind so unschädlich, ein Speicher im Prozess ist nicht nötig). Nachrichten werden nicht gelöscht; erwartet sind einige tausend je Kampf.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/feed/v1/stream` | GET (WebSocket) | `subscribe` Nachricht (`all_live` oder Kämpfe) | Nachrichten nach AC-1 | Partnerschlüssel | 401, 403 (Adresse nicht erlaubt) |
| `/feed/v1/bouts/{id}/snapshot` | GET | | Stand mit `seq` | Partnerschlüssel | 401, 404 |
| `/feed/v1/bouts/{id}/messages` | GET | `from_seq`, `limit` | Nachrichten | Partnerschlüssel | 401, 404 |
| `/feed/v1/bouts` | GET | `from`, `to`, `status` | Kämpfe mit Stand | Partnerschlüssel | 401 |
| `/api/v1/admin/feed-partners` | GET, POST | Name, Produkte, Adressen | Partner, Schlüssel einmalig | `admin` | 403 |
| `/api/v1/admin/feed-partners/{id}/rotate-key` | POST | | neuer Schlüssel einmalig | `admin` | 404 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| `tick` | Wahrscheinlichkeiten | `inplay_tick.markets` (Spec 0007, `mode = live`), vor dem Kampf `prediction` (Spec 0005b) |
| `status` | Status, Grund | `market_lock`, `market_status` (Spec 0007) |
| `event` | Ereignis | gültige Ereignisse (Spec 0002c) |
| `result` | Ergebnis | aufgelöstes `bout_result` mit Angabe der Stufe `official` |
| `bout` | Altersstatus | Spec 0003, `adult_eligible` |
| Reihenfolge | `seq` | `bout.feed_seq` |

### Key invariants

- Je Kampf lückenlose `seq`; `status` vor `tick` in derselben Transaktion.
- Kein `result` ohne Angabe der Stufe `official`.

### Security model

GA Feature: Schlüssel nur als Hash, drehbar und sperrbar; jede Verbindung mit Partner und Zeit protokolliert; Feed nur lesend; Begrenzung 10 Verbindungen je Partner.

### Configuration required

- keine neuen Geheimnisse außer den Partnerschlüsseln in der Datenbank (als Hash)

### Critical test scenarios

- Knockdown live: `status` mit `knockdown` kommt vor dem nächsten `tick`, verifies **AC-2**.
- Verbindung 30 s weg: Partner holt mit `from_seq` nach, keine Lücke, verifies **AC-4**.
- Zwei Transaktionen schreiben gleichzeitig für denselben Kampf: `seq` lückenlos in Commit Reihenfolge, verifies **AC-2**.
- Langsamer Partner: Verbindung mit 1013 geschlossen, Nachholen per REST, verifies **AC-3**.
- Testevent: 99. Perzentil höchstens 200 ms, verifies **AC-3**.
- `bout_end` erkannt, aber noch kein offizielles Ergebnis: kein `result`; nach Eintrag des Teams `result`, verifies **AC-5**.
- Gesperrter Schlüssel: 401, verifies **AC-1**, **AC-6**.
- Jugendkampf im Feed mit `adult_eligible = false`, verifies **AC-7**.

## Build plan

Slice 9:
1. Migration `feed_partner`, `feed_message`, `bout.feed_seq`; `feed::append` an allen Schreibwegen, satisfies **AC-2**, **AC-5**, **AC-7**
2. WebSocket mit Abo, Auslieferung nach `seq`, Herzschlag, satisfies **AC-1**, **AC-3**
3. Stand und Nachholen, satisfies **AC-4**
4. Partnerkonsole 12.29 mit Schlüsseln, Status, Testkanal, Formatseite, satisfies **AC-6**
