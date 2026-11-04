# 0007b. Live Prognose und Marktsperren

## Summary

Live läuft dieselbe Rechnung wie in der Wiedergabe, direkt im Analyseworker des Livekampfes: jedes neue Ereignis, jede Korrektur und jede Sekunde ergibt einen neuen Stand, der sofort in der Livekontrolle erscheint. Märkte sperren nur bei harten Auslösern (Knockdown, Unterbrechung durch den Ringrichter, keine verlässlichen Daten, Sperre von Hand) und öffnen sich selbst wieder, sobald der Kampf weiterläuft. Ohne frische Daten gilt jeder Markt nach 2 Sekunden als gesperrt, auch wenn der Worker ausfällt.

## Requirements

**User stories**:
- Als Betreiber will ich, dass Wahrscheinlichkeiten live ohne Zutun mitlaufen und niemand ständig bestätigen muss.
- Als Wettpartner (später) will ich sicher sein, dass bei Knockdown, Unterbrechung oder Ausfall nie ein offener Markt mit altem Preis steht.
- Als Betreiber will ich eine falsche Erkennung korrigieren und sofort einen neuen Preis sehen.

**Acceptance criteria**:
- **AC-1**: Für einen Kampf mit Livelauf (`analysis_run.mode = live`, Spec H) rechnet der Liveworker mit `prognosis::inplay` (Teilspec Kampfverlauf) bei jedem zugesagten Ereignis, jedem Signal, jeder Korrektur und jede Sekunde Livezeit; ein gespeicherter Tick erreicht die Livekontrolle (12.20) über WebSocket höchstens 100 ms nach dem Schreiben.
- **AC-2**: Sperrregeln (nur harte Auslöser, Entscheidung vom 04.11.2026); ein Markt ist offen, wenn keine Sperre aktiv ist:
  - Alle Fristen zählen in Videozeit, damit Wiedergabe und Livebetrieb gleich sperren.
  - `knockdown`: beginnt mit dem Signal `down_suspect` oder einem zugesagten `knockdown`; ohne zugesagten Knockdown endet sie frühestens 5 s nach dem Signalbeginn und 2 s nach dem Signalende, wenn der Kampf läuft; nach einem bestätigten Knockdown endet sie, wenn der Kampf 2 s weiterläuft und ein Tick mit dem Knockdown gerechnet ist.
  - `referee_pause`: beginnt mit dem Signal `action_stopped` oder einem zugesagten `referee_pause`; endet, wenn der Kampf 2 s weiterläuft. Ein Punktabzug fällt darunter, weil der Ringrichter dafür den Kampf anhält; der Abzug selbst kommt nie aus dem Video, sondern als Korrektur von Hand (Spec 0004c) und verschiebt die Punkte ab seiner Eintragung.
  - `no_data`: beginnt, wenn 1 s kein Bild ankommt, die Verarbeitung mehr als 2 s über ihrer üblichen Verzögerung liegt (`max_extra_lag_s` in `prognosis.toml`), innerhalb einer Runde (zwischen `round_start` und `round_end`) 3 s lang nicht beide Kämpfer verfolgt werden oder keine Ringansicht (`live_ring`) läuft, die Ecken unbestätigt sind, keine Prognose vor dem Kampf vorliegt oder ein `round_start` nach der letzten geplanten Runde kommt; endet nach 3 s ohne diese Gründe. In Rundenpausen zählen fehlende Kämpfer und Werbung nicht, damit die Pausen offen bleiben.
  - `manual`: beginnt und endet nur von Hand.
  - Rundenpausen bleiben offen. Der Markt `round_winner` einer Runde schließt mit ihrem `round_end`, der der nächsten öffnet mit `round_start`. Alle Märkte schließen (`closed`) mit dem `round_end` der letzten geplanten Runde oder einem zugesagten `bout_end`, je nachdem, was zuerst kommt.
- **AC-3**: Eine automatische Sperre endet nie ohne einen Tick, der nach ihrem Grund gerechnet wurde; der erste Tick nach dem Ende einer Sperre hat den Auslöser `unlock`.
- **AC-4**: Jeder Livetick trägt `valid_until` (Uhrzeit des Ticks plus 2 s). Den Herzschlag sendet nur die Rechenschleife selbst, jede Sekunde nach der Prüfung ihrer eigenen Verzögerung, als `NOTIFY inplay_heartbeat` mit `bout_id` (nicht gespeichert). Die API merkt sich je Kampf die Empfangszeit des letzten Herzschlags oder Ticks und wertet den Ablauf nach ihrer eigenen Uhr: älter als 2 s heißt für alle Märkte `locked` mit Grund `no_data`, auch wenn der Worker ausgefallen ist. Nach dem Start der API gilt `no_data`, bis ein Herzschlag kommt. Jede Nachricht über WebSocket trägt `valid_until`, damit die Oberfläche einen Markt auch bei abgerissener Verbindung selbst sperrt.
- **AC-5**: Eine Korrektur (Spec 0002) während des Kampfes erhöht `change_seq`; der Liveworker hört darauf (`LISTEN bout_change`), überspringt Werte, die er mit eigenen Ereignissen selbst erzeugt hat, und rechnet höchstens 1 s danach mit Auslöser `correction`; Ereignisse und `change_seq` liest er dafür in einer Transaktion (`REPEATABLE READ`). Löscht die Korrektur einen Knockdown, endet dessen Sperre, sobald der Kampf läuft.
- **AC-6**: `POST /api/v1/bouts/{id}/inplay/locks` sperrt von Hand (alle Märkte oder ein Markt aus der Liste im Sammelspec, Grund in `note`); `POST /api/v1/market-locks/{id}/end` beendet nur Sperren mit Grund `manual` (sonst 409 `automatic_lock`). Die API legt aktive Sperren bei jedem Lesen und jeder WebSocket Nachricht über den Status, wirkt also sofort, auch ohne Worker, und sendet `NOTIFY inplay_lock`, damit der Worker einen Tick mit Auslöser `lock` oder `unlock` schreibt. Beides steht im Prüfpfad (`market.lock`, `market.unlock`).
- **AC-7**: Für Kämpfe mit `adult_eligible = false` haben alle Märkte live den Status `not_offered`; Kurve und Sperren werden trotzdem gerechnet.
- **AC-8**: Die Wiedergabe der Aufnahme eines Livekampfes (Teilspec Kampfverlauf) ergibt dieselben Ticks (gleiche Videozeit, Werte gleich bis 1e-9) und dieselben Sperren, außer Sperren `no_data` aus ausbleibenden Bildern oder Verzögerung, Sperren von Hand und Ticks vor der letzten Korrektur des Kampfes (live galt der Stand vor der Korrektur, die Wiedergabe kennt nur den korrigierten).
- **AC-11**: Startet der Liveworker während eines Kampfes neu, beendet er offene automatische Sperren dieses Laufs (`ended_by = system`), setzt sofort eine Sperre `no_data`, rechnet den Zustand aus den gültigen Ereignissen neu, setzt `tick_seq` nach dem höchsten vorhandenen fort, behält die Modellversion des ersten Ticks des Laufs und hebt `no_data` erst auf, wenn die Verzögerung wieder im Rahmen ist.
- **AC-12**: Der Bericht im Prüfstand (Teilspec Kampfverlauf AC-10) nennt für die Sperren auf Wiedergaben: Anteil der Knockdowns, `referee_pause` und Abbrüche (`bout_end` vor der letzten Runde), bei denen die Sperre vor der Zusage des Ereignisses aktiv war (Ziel mindestens 95 %), und Anteil der Kampfzeit, die ohne ein solches Ereignis in den folgenden 10 s gesperrt war (Ziel höchstens 5 %).
- **AC-9**: Ansicht 12.20 zeigt die Kurve live, den Marktstatus groß mit Grund, die Sperren dieses Kampfes, einen Knopf zum Sperren von Hand und den Zustand „Signal verloren“ (Markt gesperrt, Hinweis in `--warn`).
- **AC-10**: Nach `bout_end` bleiben alle Märkte `closed`; die Abrechnung auf das offizielle Ergebnis regelt Spec J.

## Decision

**Chosen option**: Die Rechnung läuft im Liveworker im selben Prozess wie die Erkennung (kein Netzweg dazwischen); Sperren aus harten Auslösern mit schnellen vorläufigen Signalen; Ablauf jeder Quote nach 2 s als Schutz gegen Ausfälle; Ticks über Postgres `NOTIFY` an die API und per WebSocket an die Oberfläche.

Kurze Begründung: Eine Rechnung unter 1 ms lohnt keinen eigenen Dienst; im Worker hat sie jedes Ereignis sofort. Die schnellen Signale sind nötig, weil ein Knockdown erst nach 3 s und ein Kampfende erst nach 10 s zugesagt ist; ohne sie stünde der Markt in genau den gefährlichsten Sekunden offen. Der Ablauf nach 2 s macht „ohne Signal immer gesperrt“ wahr, ohne dass jemand den Ausfall bemerken muss. `NOTIFY` und WebSocket nutzen, was Postgres und axum schon können; ein eigener Nachrichtendienst kommt erst, wenn Spec J einen Partnerfeed mit vielen Empfängern braucht. Zweitbeste Wahl wäre ein eigener Preisdienst mit Ereignisstrom gewesen; mehr Betrieb ohne Gewinn bei einem Kampf zur Zeit.

## Feature design

### Ablauf live

1. Der Liveworker (Spec H) treibt die Stufen der Erkennung im Takt der Bilder; jedes zugesagte Ereignis und jedes Signal geht im Prozess an `inplay`.
2. `inplay` bildet den Zustand neu, rechnet, wendet die Sperrregeln an und schreibt bei Bedarf Tick und Sperren in einer Transaktion, danach `NOTIFY inplay` mit `bout_id` und `tick_seq`.
3. Die API hört auf `inplay`, `inplay_heartbeat` und `inplay_lock` und schickt Tick und Status an alle offenen WebSockets des Kampfes; nach jedem Neuaufbau ihrer Verbindung zu Postgres liest sie für jeden offenen Kampf neuesten Tick und aktive Sperren neu.
4. Korrekturen: die API erhöht `change_seq` und sendet `NOTIFY bout_change`; der Liveworker rechnet neu (AC-5).

### Signale (neue Stufe `signals` in Spec D)

Eingänge `pose`, `track`, `groups`, `segments`; läuft live und beim Upload gleich, beim Upload als Datei `signals.json` im Zwischenspeicher. Zeit eines Signals ist sein Beginn; es gilt ab Beginn plus `L` (`L` mindestens so lang wie die Mindestdauer), sein Ende ab dem Ende plus dieselbe Haltezeit. Die Zeiten `L` stehen neben `COMMIT_LATENCY_S` im Crate `domain`, die Schwellen in `backend/config/analysis.toml` Abschnitt `signals`.

| Signal | Beginn | Ende | `L` |
|---|---|---|---|
| `down_suspect` (je Gruppe) | Hüftmitte unter Kniehöhe oder ein Knie oder eine Hand unter Knöchelhöhe plus 0,05 Rumpflängen, mindestens 0,3 s | Kämpfer steht 1 s | 0,5 s |
| `action_stopped` | beide Kämpfer langsamer als 0,3 Rumpflängen je Sekunde oder eine dritte Person zwischen ihnen, mindestens 1,0 s | beide bewegen sich 2 s | 1,5 s |
| `view_lost` | 3 s lang nicht beide Kämpfer verfolgt oder keine Ringansicht | 3 s wieder da | 3,0 s |

Live meldet der Liveworker zusätzlich `frames_missing` (1 s kein Bild) und `lag` (Definition in Spec 0008b AC-5; gesperrt wird ab `max_extra_lag_s`); diese gibt es nur live. `LISTEN` und `NOTIFY` laufen über eine eigene direkte Verbindung je Prozess (Spec 0008, Meldungen zwischen Prozessen).

### Marktstatus

`pre` (vor Runde 1), `open`, `locked` (mit Gründen), `closed`, `not_offered`. Gesperrt wird immer der ganze Kampf; `round_winner` schließt zusätzlich je Runde. Sperren von Hand dürfen einen einzelnen Markt betreffen.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/bouts/{id}/inplay/stream` | GET (WebSocket) | `mode=live` | zuerst neuester Tick und aktive Sperren, danach jeder neue Tick, jede Sperre, jeder Herzschlag | angemeldet | 404 |
| `/api/v1/bouts/{id}/inplay/locks` | POST | `market` (optional, Standard alle), `reason` | Sperre | angemeldet | 404, 409 (Kampf nicht live oder beendet) |
| `/api/v1/market-locks/{id}/end` | POST | `reason` | Sperre mit Ende | angemeldet | 404, 409 `automatic_lock`, `already_ended` |

Lesen von Ticks und Sperren über die Endpunkte im Teilspec Kampfverlauf mit `mode=live`.

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Sperre `knockdown` | Beginn | Signal `down_suspect` oder Ereignis `knockdown` (Spec 0004c) |
| Sperre `referee_pause` | Beginn | Signal `action_stopped` oder Ereignis `referee_pause` |
| Sperren | „Kampf läuft weiter“ | Ende von `action_stopped` und kein `down_suspect` aktiv |
| Sperre `no_data` | Gründe | `view_lost` (nur innerhalb einer Runde), `frames_missing`, `lag` gegen `max_extra_lag_s`, `analysis_run.needs_corner_confirmation`, fehlende `is_closing` Prognose, Runde über `R` |
| Tick | `valid_until` | Uhrzeit des Ticks plus 2 s (`prognosis.toml`) |
| Ablauf | Empfangszeit | Uhr der API beim Empfang von Tick oder `inplay_heartbeat` |
| Korrektur | Anstoß | `NOTIFY bout_change` nach Erhöhung von `bout.change_seq` (Spec 0002) |
| Status `not_offered` | Jugend | `bout.adult_eligible` (Spec 0002) |
| Sperre von Hand | Nutzer, Grund | angemeldeter Nutzer, Eingabe |

### Key invariants

- Ein Markt ist nie offen, solange eine Sperre aktiv ist oder der neueste Tick abgelaufen ist.
- Automatische Sperren enden nur durch ihre Regel; Sperren von Hand nur von Hand.
- Kein offener Markt ohne Tick, der alle zugesagten Ereignisse bis zu seiner Zeit enthält.

### Security model

Lesen und WebSocket für angemeldete Nutzer; Sperren von Hand für angemeldete Nutzer mit Eintrag im Prüfpfad (Rollen regelt Spec I). Kein öffentlicher Zugang; der Partnerfeed kommt mit Spec J.

### Configuration required

- `prognosis.toml` Abschnitt `inplay`: Modellversion, Takt 1 s, Speicherschwelle 0,001, `valid_for_s` 2, Wartezeiten der Sperrregeln (2 s, 3 s, 5 s)
- `analysis.toml` Abschnitt `signals`: Schwellen der Signale

### Critical test scenarios

- Knockdown live: `down_suspect` sperrt nach etwa 0,5 s, Knockdown nach 3 s zugesagt, Kampf läuft weiter, nach 2 s offen mit neuem Preis, verifies **AC-2**, **AC-3**.
- Fehlalarm: `down_suspect` beim Ausrutschen ohne Knockdown, nach 5 s und laufendem Kampf wieder offen, verifies **AC-2**.
- Ringrichter beendet den Kampf: `action_stopped` sperrt nach 1,5 s, `bout_end` schließt alles, verifies **AC-2**, **AC-10**.
- Worker beendet: nach 2 s liefern API und WebSocket `locked` mit `no_data`, verifies **AC-4**.
- Korrektur löscht einen falschen Knockdown: neuer Tick innerhalb 1 s, Sperre endet, verifies **AC-5**.
- Sperre von Hand: nur von Hand aufhebbar; automatische Sperre von Hand beenden ergibt 409, verifies **AC-6**.
- Jugendkampf live: alles `not_offered`, verifies **AC-7**.
- Aufnahme des Livekampfes wiedergegeben: gleiche Ticks und Sperren außer `no_data` aus Verzögerung, verifies **AC-8**.
- Worker startet in Runde 5 neu: alte Sperren beendet, `no_data` bis die Verzögerung stimmt, `tick_seq` läuft weiter, verifies **AC-11**.
- API startet neu: alles `no_data`, bis der erste Herzschlag kommt, verifies **AC-4**.
- Eigene Ereignisse des Workers lösen keine Rechnung mit Auslöser `correction` aus, verifies **AC-5**.
- Werbung in der Rundenpause: keine Sperre, verifies **AC-2**.
- Bericht der Sperren: Anteil rechtzeitiger Sperren und unnötig gesperrter Zeit, verifies **AC-12**.
- Rundenpause: Märkte bleiben offen, `round_winner` der Runde geschlossen, verifies **AC-2**.

## Build plan

Slice 7:
1. Anbindung von `inplay` im Liveworker (Spec H), Zustand neu je Tick, Sperrregeln mit Signalen und Livegründen, Herzschlag und `valid_until`, satisfies **AC-1**, **AC-2**, **AC-3**, **AC-4**, **AC-7**
2. `NOTIFY` und WebSocket in der API, Sperren von Hand mit Prüfpfad, satisfies **AC-1**, **AC-6**
3. Korrekturen während des Kampfes über `LISTEN bout_change`, satisfies **AC-5**
4. Ansicht 12.20 mit Kurve, Status und Sperren; Vergleich Live gegen Wiedergabe derselben Aufnahme, satisfies **AC-8**, **AC-9**, **AC-10**
5. Neustart des Workers mitten im Kampf, Bericht der Sperren im Prüfstand, satisfies **AC-11**, **AC-12**
