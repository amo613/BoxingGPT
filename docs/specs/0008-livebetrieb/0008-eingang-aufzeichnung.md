# 0008a. Liveeingang und Aufzeichnung

## Summary

Ein kleiner eigener Eingangsserver (MediaMTX, ein fertiges Programm für Livestreams) nimmt jeden Livestream an: aus dem Handybrowser per WebRTC, aus OBS oder einem Encoder per RTMP oder SRT. Er reicht den Stream sofort an Cloudflare Stream weiter (Zuschauer, mit 10 bis 30 s Verzögerung, plus Aufzeichnung für Zuschauer) und lässt den Liveworker auf deinem Mac das Signal als Ersten abholen. Der Liveworker schreibt dabei eine eigene Aufnahme mit genau derselben Zeitachse wie die Liveanalyse; sie ist nach dem Event das Video aller Kämpfe des Abends.

## Requirements

**User stories**:
- Als Betreiber will ich für ein Event einen Livestream anlegen und bekomme einen Link mit QR Code für ein Handy und Zugangsdaten für einen Encoder.
- Als Zuschauer (später, Spec J) will ich den Stream sehen; als Analyse will ich ihn früher haben als jeder Zuschauer.
- Als Analyst will ich nach dem Event jeden Kampf als Video mit derselben Zeitachse wie live.

**Acceptance criteria**:
- **AC-1**: `POST /api/v1/events/{id}/live-sessions` legt eine `live_session` an (Status `created`) mit einem zufälligen `relay_path`, einem Live Input bei Cloudflare Stream (SRT, automatisch aufgezeichnet) und reiht `live.run` ein (Teilspec Liveanalyse). Tokens werden nicht gespeichert, sondern berechnet: `HMAC(LIVE_TOKEN_SECRET, relay_path + Zweck)` mit den Zwecken `publish` (gültig bis zum Ende der Sitzung) und `upload` (bis 7 Tage danach); so zeigt 12.20 den QR Code jederzeit wieder. Die Antwort enthält den Link der Kameraseite mit Token und die RTMP und SRT Adresse für Encoder (Nutzer `publish`, Passwort Token).
- **AC-2**: Der Eingangsserver nimmt Veröffentlichungen per WebRTC (WHIP), RTMP und SRT nur mit gültigem `publish` Token einer nicht beendeten Sitzung an (Prüfung über `POST /internal/relay/auth`). Die Kameraseite schickt dazu eine eigene Gerätekennung (`client_id`); solange ein Sender verbunden ist, wird eine andere Kennung abgelehnt, dieselbe Kennung ersetzt die alte Verbindung (`overridePublisher`), damit ein Handy nach einem Netzabbruch sofort wieder senden kann. Die letzte Kennung steht in `live_session.timeline`. Lesen dürfen nur der Liveworker (`RELAY_READ_TOKEN`) und die Vorschau der Livekontrolle (kurzlebiger Token, 12.20). Tokens erscheinen in keinem Log (Caddy ohne Abfrageteil, MediaMTX ohne Zugangsdaten).
- **AC-3**: Sobald ein Sender verbunden ist, meldet der Eingangsserver das der API (`POST /internal/relay/events`, `ready` und `not_ready`, bis zu 60 s wiederholt); die Sitzung wird `preview` (beim ersten Mal) und `started_at` gesetzt. Maßgeblich für „Sender verbunden“ ist danach der Liveworker, der den Stream liest und das jede Sekunde meldet. Gleichzeitig startet die Weiterleitung an den Cloudflare Live Input: Video neu kodiert auf 720p mit 30 Bildern je Sekunde und einem Schlüsselbild alle 2 s (Browser senden Schlüsselbilder unregelmäßig), Ton als AAC; bricht die Weiterleitung ab, startet sie neu (`runOnReadyRestart`).
- **AC-4**: Bei einem Testevent kommt jedes Bild mindestens 5 s früher beim Liveworker an als bei einem Zuschauer über die Cloudflare Wiedergabe (gemessen mit einer gefilmten Uhr; erwartet sind 10 bis 30 s Vorsprung).
- **AC-5**: Der Liveworker schreibt alles, was er liest, unverändert in Abschnittsdateien (MPEG TS, eine je Verbindung, auch nach einem Absturz lesbar), unabhängig davon, ob die Analyse hinterherhängt. Zeit: `t_video_s = (wall_start des Abschnitts minus wall_start der Sitzung) + (Zeitstempel des Bildes minus erster Zeitstempel des Abschnitts)`, beide `wall_start` nach der Uhr des Liveworkers beim ersten gelesenen Bild. Einen Abschnitt trägt er beim Öffnen in `live_session.timeline` ein und aktualisiert sein Ende alle 10 s; die Bildrate des Rasters (`grid_fps`, Teilspec Liveanalyse AC-4) steht dort auch.
- **AC-6**: Beim Ende der Sitzung reiht `live.run` beim Beenden `live.finalize` ein (läuft im selben Liveworker, weil die Abschnitte auf dessen Festplatte liegen; wurde `live.run` nie gestartet, reiht die API es ein). `live.finalize` setzt bei noch laufenden Kämpfen `end_s` auf die letzte Livezeit, setzt die Abschnitte mit schwarzen Bildern und Stille in den Lücken zu einer Datei zusammen (einmal kodiert, H.264 und AAC, konstante Bildrate `grid_fps`), legt sie im Medienspeicher als `media_asset` (Original) ab, erzeugt die Arbeitskopie (Spec 0001) und trägt sie bei allen `bout_video` der Sitzung ein (Fenster bleiben); danach sind die Belege der Livekämpfe wieder verfügbar (`evidence_available`). Fehlen eigene Abschnitte ganz, lädt `live.finalize` die Aufzeichnung von Cloudflare (Download über die Stream API, bis zu 2 Stunden auf Fertigstellung gewartet) und nimmt sie stattdessen; Kämpfe ohne Livelauf bekommen ihre Fenster dann über `recording.split` (Spec 0004e).
- **AC-7**: Eine Sitzung endet mit `POST /api/v1/live-sessions/{id}/end` (in jedem Status außer `ended`, ein zweiter Aufruf liefert 200 mit dem Stand) oder durch den Liveworker 30 Minuten nach dem Abbruch des letzten Senders; danach ist das `publish` Token ungültig, die Weiterleitung beendet, und `live.run` endet.
- **AC-8**: Der Eingangsserver ist als Code im Repository beschrieben (`infra/relay/`: `mediamtx.yml`, `Caddyfile`, Systemdienste für MediaMTX und Caddy, kleines Skript für die Weiterleitung) und läuft ohne Docker auf einem kleinen Server mit fester öffentlicher Adresse (Hetzner Cloud mit 4 vCPU für die Neukodierung, Debian); `infra/relay/deploy.sh` kopiert Programme und Konfiguration per SSH und startet die Dienste neu.

## Decision

**Chosen option**: MediaMTX als eigener Eingang auf einem kleinen Server, Weiterleitung an Cloudflare Stream für Zuschauer, Abholung durch den Liveworker per SRT, Analyseaufnahme durch den Liveworker selbst.

Kurze Begründung: Ein Handybrowser kann nur WebRTC senden; Cloudflare kann solche Streams weder aufzeichnen noch weiterleiten, und dein Mac kann keine Verbindungen annehmen. Ein eigener Eingang löst alle drei Punkte mit einem fertigen Programm und gibt der Analyse das früheste Signal; Cloudflare übernimmt nur, was es billig und gut kann (Auslieferung an viele Zuschauer, Aufzeichnung). Die Aufnahme schreibt der Liveworker, weil nur so die Zeitachse genau zur Liveanalyse passt. Zweitbeste Wahl wäre AWS IVS für alles gewesen; teurer, ein weiterer Anbieter, und Zuschauer wären schneller als unsere Daten.

## Feature design

### Signalweg

```
Handybrowser (WHIP) ─┐                    ┌─► Cloudflare Stream (SRT) ─► Zuschauer (HLS), Aufzeichnung
OBS, Encoder (RTMP, SRT) ─► MediaMTX ──────┤
                                           ├─► Liveworker auf dem Mac (SRT, verschlüsselt) ─► Analyse, Aufnahme
                                           └─► Vorschau Livekontrolle (WebRTC, WHEP)
```

- **Server**: Hetzner Cloud, kleinste Größe, Debian; MediaMTX und Caddy als einzelne Programme mit Systemdiensten (kein Docker), ffmpeg aus den Paketen; Caddy liefert HTTPS für WHIP und WHEP über Let's Encrypt und leitet an MediaMTX weiter. Offene Ports: 443 (WHIP, WHEP), 8189 UDP und TCP (WebRTC Medien), 1935 (RTMP), 8890 UDP (SRT, für Sender und Liveworker). MediaMTX zeichnet nicht selbst auf.
- **Prüfung**: `authMethod: http` an `POST /internal/relay/auth` (Aktion, Pfad, Nutzer, Token, `client_id`); Ereignisse über `runOnReady` und `runOnNotReady` an `POST /internal/relay/events`; beides mit `RELAY_HOOK_SECRET`. API Deploys starten auf Railway die neue Instanz vor dem Stoppen der alten; trotzdem gilt: während eines Events nicht deployen.
- **Weiterleitung**: `runOnReady` startet `forward.sh`, das bei der API das Ziel der Sitzung abfragt (`GET /internal/relay/forward-target`) (bis zu 60 s wiederholt) und `ffmpeg -vf scale=-2:720 -r 30 -c:v libx264 -preset veryfast -g 60 -c:a aac` an die SRT Adresse des Cloudflare Live Inputs sendet; endet mit `runOnNotReady`.
- **Abholung**: Der Liveworker liest per SRT (Modus caller, Passphrase `RELAY_SRT_PASSPHRASE`, Latenz 200 ms) und verbindet sich nach jedem Abbruch jede Sekunde neu; nach dem Verbinden wartet er auf das nächste Schlüsselbild. Fällt der Eingangsserver aus, ist das eine Lücke wie ein Senderabbruch, und 12.20 zeigt „Eingang offline“. Zeit nach AC-5.

### Datenmodell

`live_session`
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid (v7) | ja | |
| `event_id` | uuid | ja | |
| `source` | text | ja | `browser`, `encoder` |
| `status` | text | ja | `created`, `preview`, `live`, `ended`, `failed` |
| `relay_path` | text | ja | zufällig, eindeutig |
| `viewer_input_id`, `viewer_playback_id` | text | nein | Cloudflare Live Input und Wiedergabe |
| `started_at`, `live_at`, `ended_at` | timestamptz | nein | |
| `timeline` | jsonb | ja | `wall_start` der Sitzung, `grid_fps`, letzte `client_id`, Abschnitte (`t_start_s`, `wall_start`, `wall_end`, Datei auf dem Mac) |
| `recording_media_asset_id` | uuid | nein | Analyseaufnahme nach `live.finalize` |
| `backup_media_asset_id` | uuid | nein | Sicherung vom Handy (Teilspec Kamera) |
| `backup_status` | text | ja | `none`, `recording`, `uploading`, `uploaded`, `failed` |
| `setup` | jsonb | nein | letzter Stand der Einrichtungsprüfung je Punkt mit `ok`, Wert und Grenze, vom Liveworker geschrieben (Teilspec Kamera) |
| `created_by` | uuid | ja | |
| `created_at` | timestamptz | ja | |

Höchstens eine Sitzung je Event mit Status `preview` oder `live` (Teilindex). Zustände: `created` → `preview` (erster Sender) → `live` („Live gehen“, Teilspec Kamera, oder Livekontrolle) → `ended`; `failed`, wenn der Cloudflare Input nicht angelegt werden konnte.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/events/{id}/live-sessions` | POST | `source` | Sitzung, Kameralink mit Token, RTMP und SRT Adresse mit Token | Team, oder bestätigter Veranstalter des Events am Eventtag plus oder minus einen Tag (Spec 0009) | 403, 404, 409 (schon eine aktive Sitzung, `recording_consent_missing`), 502 `viewer_input_failed` |
| `/api/v1/live-sessions/{id}` | GET | | Status, Zustand des Eingangs, Einrichtungsprüfung, Wiedergabeadresse (intern), Kämpfe der Sitzung | angemeldet | 404 |
| `/api/v1/live-sessions/{id}/go-live` | POST | | Sitzung `live` (auch für Encoder) | angemeldet | 404, 409 `setup_not_ok`, `not_streaming` |
| `/api/v1/live-sessions/{id}/end` | POST | | Sitzung (zweiter Aufruf 200) | angemeldet | 404 |
| `/api/v1/live-sessions/{id}/preview-token` | POST | | Token für WHEP, 60 s gültig | angemeldet | 404, 409 (nicht `preview` oder `live`) |
| `/internal/relay/auth` | POST | `action`, `path`, `token` | 200 oder 401 | `RELAY_HOOK_SECRET` | 401 |
| `/internal/relay/events` | POST | `path`, `event` | 204 | `RELAY_HOOK_SECRET` | 404 |
| `/internal/relay/forward-target` | GET | `path` | SRT Adresse des Cloudflare Inputs | `RELAY_HOOK_SECRET` | 404 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Sitzung | Cloudflare Input | Cloudflare Stream API (`CLOUDFLARE_ACCOUNT_ID`, `CLOUDFLARE_STREAM_TOKEN`) |
| Prüfung | gültig | Token gleich `HMAC(LIVE_TOKEN_SECRET, relay_path + publish)`, Status nicht `ended`, `client_id` gegen `timeline` |
| Weiterleitung | Ziel | `viewer_input_id` über die Cloudflare API (SRT Adresse, Passphrase) |
| Aufnahme | Abschnitte | `live_session.timeline`, vom Liveworker gepflegt |
| `live.finalize` | Fallback | Cloudflare Aufzeichnung des Inputs (Download als MP4) |

### Key invariants

- Kein Sender ohne gültiges Token einer offenen Sitzung; höchstens ein Sender je Sitzung.
- Zeit in der Analyseaufnahme ist gleich der Livezeit.

### Security model

Sitzungen anlegen, beenden und Vorschau für angemeldete Nutzer; Eingang nur mit Token; interne Endpunkte nur mit `RELAY_HOOK_SECRET`; SRT zum Liveworker verschlüsselt.

### Configuration required

- `RELAY_HOST`: öffentliche Adresse des Eingangsservers
- `RELAY_HOOK_SECRET`: gemeinsames Geheimnis zwischen Eingangsserver und API
- `LIVE_TOKEN_SECRET`: Schlüssel für die berechneten Tokens
- `RELAY_SRT_PASSPHRASE`, `RELAY_READ_TOKEN`: Abholung durch den Liveworker
- `CLOUDFLARE_ACCOUNT_ID`, `CLOUDFLARE_STREAM_TOKEN`: Cloudflare Stream (Token nur mit Rechten für Stream)

### Critical test scenarios

- Sitzung anlegen: Link, Adressen, Cloudflare Input da, verifies **AC-1**.
- Falsches Token: abgelehnt; zweiter Sender: abgelehnt, verifies **AC-2**.
- Sender verbindet: `preview`, Weiterleitung läuft, Zuschauerwiedergabe zeigt Bild, verifies **AC-3**.
- Gefilmte Uhr: Liveworker mindestens 5 s vor der Zuschauerwiedergabe, verifies **AC-4**.
- Netzabbruch 20 s: dasselbe Handy sendet sofort wieder (gleiche `client_id`), Aufnahme hat die Lücke in Schwarz, Zeiten danach stimmen mit live überein, verifies **AC-2**, **AC-5**.
- Absturz des Liveworkers: Abschnittsdatei bleibt lesbar, Ende steht höchstens 10 s daneben, verifies **AC-5**.
- Nach dem Ende: Aufnahme an allen Kämpfen der Sitzung; ohne Worker Aufzeichnung von Cloudflare, verifies **AC-6**, **AC-7**.

## Build plan

Slice 7:
1. `infra/relay/` mit MediaMTX, Caddy, Weiterleitung, Deploy; interne Endpunkte, satisfies **AC-2**, **AC-3**, **AC-8**
2. Migration `live_session` und Ergänzungen an `bout_video`; Sitzung anlegen und beenden mit Cloudflare Input, satisfies **AC-1**, **AC-7**
3. Aufnahme im Liveworker mit Abschnitten, `live.finalize` mit Fallback, satisfies **AC-5**, **AC-6**
4. Messung des Vorsprungs bei einem Testevent, satisfies **AC-4**
