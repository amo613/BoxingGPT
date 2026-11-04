# 0008c. Kamera im Handybrowser

## Summary

Statt einer App öffnet ein Link oder QR Code eine Kameraseite im Browser, auf jedem aktuellen iPhone und Android Handy. Die Seite zeigt eine Prüfliste für den Aufbau (Ring ganz im Bild, Höhe und Winkel, Bildrate, Kamera ruhig, Netz, Speicher); „Live gehen“ wird erst aktiv, wenn alles stimmt. Sie sendet per WebRTC an unseren Eingang, hält den Bildschirm wach, nimmt nebenbei eine Sicherung in voller Qualität auf und lädt sie nach dem Event hoch. Eine eigene App kommt nur, wenn Tests zeigen, dass die Grenzen des Browsers stören.

## Requirements

**User stories**:
- Als Kameraperson beim Event will ich einen QR Code scannen und ohne Anmeldung und ohne App loslegen.
- Als Betreiber will ich sicher sein, dass erst gesendet wird, wenn der Aufbau für die Analyse taugt.
- Als Analyst will ich nach dem Event eine vollständige Aufnahme in voller Qualität, auch wenn das Netz unterwegs schlecht war.

**Acceptance criteria**:
- **AC-1**: Der Link `/camera/<token>` (QR Code in der Livekontrolle) öffnet die Kameraseite in aktuellem Safari auf dem iPhone (ab iOS 17) und aktuellem Chrome auf Android, ohne Anmeldung; das `publish` Token gilt bis zum Ende der Sitzung (Teilspec Eingang AC-1). Die Seite fragt Kamera und Mikrofon an, nimmt die Rückkamera und fordert 1920 × 1080 mit 30 Bildern je Sekunde an (mehr nutzt die Erkennung nicht, Spec 0004); sie arbeitet mit dem, was das Gerät liefert (`getSettings`), mindestens 1280 × 720 mit 25 Bildern je Sekunde, sonst zeigt sie, warum es nicht geht. Gesendet wird mit höchstens 6 Mbit/s und `degradationPreference = maintain-framerate`.
- **AC-2**: Prüfliste mit Schwellen in `analysis.toml` Abschnitt `setup`, jeder Punkt einzeln sichtbar. Vom Liveworker am Stream (in `live_session.setup` je Punkt `ok`, Wert, Grenze): Ring vollständig im Bild (alle vier Ringecken aus der Stufe `ring`, Spec 0004d, mindestens 3 % vom Bildrand entfernt), Ring groß genug (Diagonale mindestens 50 % der Bildbreite), Blickwinkel auf die Ringfläche aus derselben Abbildung zwischen 20 und 70 Grad, Kamera ruhig (Kamerabewegung aus der Stufe `pose` unter 0,5 % der Bildbreite je Sekunde über 5 s), angekommene Bildrate mindestens 25 und Bitrate mindestens 3 Mbit/s über 10 s. Auf dem Handy (nur Hinweis, nicht maßgeblich): Auflösung, Querformat, freier Speicher für die Sicherung (`navigator.storage.estimate`, mindestens 2 GB je geplanter Stunde), „Ladekabel anschließen“ (den Akku sieht Safari nicht). „Live gehen“ ist erst aktiv, wenn alle Punkte des Liveworkers erfüllt sind.
- **AC-3**: Die Seite sendet per WHIP (kleiner eigener Client: SDP Angebot per HTTPS POST an den Eingang, Antwort zurück, Token als Bearer) mit H.264 (`setCodecPreferences`) und Ton und schickt eine `client_id` mit (zufällig, in `sessionStorage`, bleibt beim Neuladen gleich); nach einem Abbruch versucht sie es alle 2 s erneut. Sie hält den Bildschirm wach (Screen Wake Lock), warnt groß, wenn sie in den Hintergrund gerät, und holt Kamera und Verbindung zurück, sobald sie wieder vorne ist.
- **AC-4**: Mit dem Senden startet eine Sicherung über `MediaRecorder` (MP4 mit H.264, wenn der Browser es kann, sonst WebM), angehängt an eine Datei im privaten Dateispeicher des Browsers (Origin Private File System, Schreiben in einem Web Worker über `createSyncAccessHandle`). Reicht der Speicher nicht oder enthält der Link `?backup=0` (in 12.20 wählbar), läuft der Stream ohne Sicherung, und die Seite sagt es. Beim Testevent werden verlorene Bilder mit und ohne Sicherung verglichen.
- **AC-5**: Nach „Stopp“ (mit Bestätigung) zeigt die Seite „Sicherung hochladen“; der Upload läuft in Teilen zu 64 MB direkt in den Medienspeicher (vorab signierte Adressen, eine Stunde gültig, R2 mit CORS für `PUT` und sichtbarem `ETag`), zeigt den Fortschritt, hält den Bildschirm wach und setzt nach einem Neuladen fort: `GET /api/v1/camera/{token}/backup` liefert die fertigen Teile (`ListParts`) und neue Adressen für die fehlenden. Höchstens 50 GB. Danach entsteht ein `media_asset` (Original), `media.normalize` erzeugt die Arbeitskopie, und `live_session.backup_media_asset_id` zeigt auf sie. Hatte die Sitzung keine Livekämpfe, legt das System zusätzlich eine `event_recording` (Spec 0004e) an und reiht `recording.split` ein; sonst bleibt die Sicherung ein freies Video in voller Qualität, das sich von Hand mit Kämpfen verknüpfen lässt (Spec 0002). Ihre Zeitachse ist nicht die Livezeit. Das `upload` Token gilt bis 7 Tage nach dem Ende der Sitzung.
- **AC-6**: Ein zweites Gerät mit demselben Link bekommt beim Senden eine klare Meldung „Diese Kamera ist schon verbunden“ (andere `client_id`, Teilspec Eingang AC-2).
- **AC-7**: Ansicht 12.21 entspricht dieser Seite: Kamerabild im Querformat mit Rahmen, Prüfliste live, Startknopf, gedimmter Bildschirm beim Senden mit Zeit, Status und Streamqualität, danach Upload mit Fortschritt.

## Decision

**Chosen option**: Webseite im Handybrowser mit WebRTC (WHIP) zum eigenen Eingang, Einrichtungsprüfung am Stream im Liveworker, Sicherung über `MediaRecorder` im privaten Dateispeicher, Upload in Teilen direkt in den Medienspeicher.

Kurze Begründung: Ein Link reicht, jedes aktuelle Handy funktioniert, und es gibt keinen App Store. Die Prüfung des Aufbaus am Stream nutzt die vorhandenen Modelle auf dem Mac, deshalb braucht das Handy kein eigenes Modell (ONNX im Browser läuft auf dem iPhone nur langsam). Bekannte Grenzen: Der Bildschirm muss an bleiben, oft gibt es nur 30 statt 60 Bilder je Sekunde, und Safari zeigt den Akku nicht; die Erkennung kann 25 und 30 Bilder je Sekunde (Spec 0004). Zweitbeste Wahl wäre eine fertige Streaming App wie Larix gewesen; mehr Bildrate, aber eine fremde App und keine eigene Prüfliste auf dem Gerät.

## Feature design

### Seite

Route `/camera/[token]` im Next.js Web (ohne Clerk), nur für Handys gestaltet. Zustand aus `GET /api/v1/camera/{token}` (Sitzung, Prüfung des Liveworkers aus `live_session.setup`, jede Sekunde abgefragt). WHIP Adresse: `https://<RELAY_HOST>/<relay_path>/whip?token=<token>`.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/camera/{token}` | GET | | Event, Status der Sitzung, WHIP Adresse, Prüfung des Liveworkers | Token | 404, 410 (Sitzung beendet und Uploadfrist vorbei) |
| `/api/v1/camera/{token}/go-live` | POST | Hinweise des Handys (nur gespeichert) | Status `live` (zweiter Aufruf 200) | `publish` Token | 409 `setup_not_ok`, `not_streaming` |
| `/api/v1/camera/{token}/backup` | POST | `size_bytes`, `content_type` | Upload Kennung, signierte Adressen der Teile (je 64 MB) | `upload` Token | 409 (schon hochgeladen), 413 (über 50 GB) |
| `/api/v1/camera/{token}/backup/complete` | POST | Teile mit `ETag` | `media_asset_id` | `upload` Token | 409, 422 (Teile fehlen) |
| `/api/v1/camera/{token}/backup` | GET | | fertige Teile und neue Adressen für die fehlenden | `upload` Token | 404 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Prüfliste | Auflösung, Bildrate | `MediaStreamTrack.getSettings()` |
| Prüfliste | Speicher | `navigator.storage.estimate()`, geplante Dauer des Events (`event`), sonst 6 Stunden |
| Prüfliste | Ring, Höhe, Winkel, ruhig, Bitrate | `live_session.setup` vom Liveworker |
| Live gehen | erlaubt | alle Punkte erfüllt |
| Upload | Ziel | Medienspeicher (R2 über die S3 Schnittstelle, Spec 0001) mit vorab signierten Teiladressen |
| Upload | Fortsetzen | Liste fertiger Teile vom Medienspeicher |

### Key invariants

- „Live gehen“ nur bei erfüllter Prüfliste.
- Die Sicherung blockiert nie den Stream.

### Security model

Zugang nur mit den berechneten Tokens der Sitzung (`publish`, `upload`, Teilspec Eingang AC-1); keine Anmeldung, keine Daten außer Kamera, Ton und Upload; Uploadadressen laufen nach einer Stunde ab und werden neu geholt.

### Configuration required

- `analysis.toml` Abschnitt `setup`: Schwellen der Einrichtungsprüfung
- Medienspeicher auf R2 (Spec 0001, Follow-up „Umzug nach R2“) als Voraussetzung für Uploads aus dem Netz

### Critical test scenarios

- iPhone mit Safari und Android mit Chrome: QR Code, Prüfliste, Live gehen, Stream kommt an, verifies **AC-1**, **AC-2**, **AC-3**.
- Ring halb im Bild: Startknopf bleibt grau mit Grund, verifies **AC-2**.
- Netz 20 s weg: Seite verbindet sich wieder, verifies **AC-3**.
- Seite in den Hintergrund und zurück: Warnung, Kamera wieder da, verifies **AC-3**.
- Sicherung und Upload mit Neuladen in der Mitte: Upload setzt fort, danach `recording.split`, verifies **AC-4**, **AC-5**.
- Zweites Handy mit demselben Link: Meldung, verifies **AC-6**.

## Build plan

Slice 7:
1. Kameraseite mit Kamera, WHIP Client, Wiederverbinden, Wake Lock, Hintergrundwarnung, satisfies **AC-1**, **AC-3**, **AC-6**
2. Prüfliste auf dem Handy und vom Liveworker, „Live gehen“, satisfies **AC-2**, **AC-7**
3. Sicherung mit `MediaRecorder` und Upload in Teilen mit Fortsetzen, `event_recording`, satisfies **AC-4**, **AC-5**
