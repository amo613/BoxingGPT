# 0008. Livebetrieb: Eingang und Aufzeichnung, Liveanalyse, Kamera im Browser

**Date**: 2026-11-04
**Status**: Proposed

## Summary

Dieses Spec legt fest, wie ein Kampfabend live zu BoxingGPT kommt. Ein Handy filmt im Browser (ohne App) oder eine Veranstalterkamera sendet per OBS; ein kleiner eigener Eingangsserver nimmt den Stream an, reicht ihn an Cloudflare Stream für die Zuschauer weiter und gibt deinem Mac das Signal als Erstem. Der Mac lässt dieselbe Erkennung und Prognose wie beim Upload Bild für Bild laufen, je Kampf ein eigener Livelauf, und schreibt eine Aufnahme mit genau derselben Zeitachse. Eine Prüfliste auf dem Handy sorgt dafür, dass erst gesendet wird, wenn der Aufbau taugt.

## Structure

Ein Sammelspec für drei Scope Features (Spec H im Scope). Jedes Teilspec ist für sich baubar.

| Teilspec | Feature im Scope | Inhalt |
|---|---|---|
| [0008-eingang-aufzeichnung.md](0008-eingang-aufzeichnung.md) | 29 Liveeingang und Aufzeichnung | Eingangsserver (MediaMTX), Sitzungen mit Token, Weiterleitung an Cloudflare, Abholung durch den Mac, Analyseaufnahme, Abschluss nach dem Event |
| [0008-liveanalyse.md](0008-liveanalyse.md) | 30 Liveanalyse in Echtzeit | Liveworker, Kämpfe starten und beenden, Kette im Takt der Bilder, Verzögerung, Puffer, Neustart, Gleichheit mit der späteren Auswertung |
| [0008-kamera-browser.md](0008-kamera-browser.md) | 32 Kamera App (als Webseite im Handybrowser) | Kameraseite mit QR Code, Prüfliste, WebRTC, Sicherung und Upload |

**Reihenfolge beim Bauen**: alles in Slice 7, zuerst ein dünner Weg (Handy sendet, Mac sieht Bilder, ein Kampf läuft live), dann Aufnahme, Prüfliste, Sicherung und Neustart.

## Gemeinsame Verträge (gelten für alle Teilspecs)

**Voraussetzungen**: Für Slice 7 müssen Web und API öffentlich erreichbar sein (Railway, Spec 0001) und der Medienspeicher auf R2 liegen (Follow-up „Umzug nach Cloudflare R2“ aus Spec 0001), weil Handys und der Eingangsserver von außen zugreifen. Der Liveworker bleibt auf deinem Mac und verbindet sich nur nach außen (Eingang, Neon, R2).

**Zeit**: Livezeit `t_video_s` ist die Zeit seit dem ersten Bild der Sitzung, nach dem Zeitstempel im Stream, über Abbrüche fortgesetzt; die Analyseaufnahme hat genau diese Zeitachse (Lücken mit Schwarz gefüllt). Alle `bout_video` einer Sitzung zeigen nach `live.finalize` auf diese Aufnahme, jeder Kampf mit seinem Fenster `start_s`, `end_s`.

**Worker und Aufträge**: neue Rolle `worker --role live` auf dem Mac (braucht ffmpeg und die Modelle) für `live.run` (einer je Sitzung, hält den Stream bis zum Ende) und `live.finalize` (danach, im selben Worker); Ereignisse, `change_seq` und Liveprognose wie in Spec 0002 und 0007b.

**Meldungen zwischen Prozessen**: `NOTIFY` und `LISTEN` (`live_health`, `live_command`, dazu `inplay`, `inplay_heartbeat`, `inplay_lock`, `bout_change` aus Spec 0007) laufen nie über die gepoolte Verbindung (Spec 0001), sondern über eine eigene direkte Verbindung je Prozess (`DATABASE_URL_DIRECT`), die nach einem Abbruch neu aufgebaut wird.

**Wem welche Tabelle gehört (Ergänzung zu Spec 0002)**

| Spec | Tabellen |
|---|---|
| H (dieses Spec) | `live_session` |

Spec H schreibt `bout_video`, `analysis_run`, `event_recording` und `media_asset` nur über die Funktionen von Spec B und D.

**Änderungen an anderen Specs**

- **Spec 0001**: `worker --role live`; Railway für Web und API und R2 als Medienspeicher werden für Slice 7 Pflicht; neuer kleiner Server (Hetzner Cloud) für den Eingang, beschrieben in `infra/relay/`.
- **Spec 0002**: `bout_video.live_session_id` (Fremdschlüssel, sonst leer) und `linked_by = live`; `media_asset_id` darf bei Livekämpfen bis zu `live.finalize` leer sein; Teilindex für höchstens einen laufenden Livekampf je Sitzung.
- **Spec 0004**: Live liest die Kette Bilder aus dem Stream und legt sie mit derselben Regel wie die Arbeitskopie auf ein festes Raster; je Livekampf eine neue Kette ab `start_s`; Einrichtungsprüfung als kleine Funktion im Crate `vision` (Ring, Höhe, Winkel, ruhig) mit Schwellen in `analysis.toml` Abschnitt `setup`.
- **Spec 0007b**: Der Liveworker liefert `frames_missing` und `lag` (Definition in 0008b AC-5) und ruft `inplay` im Prozess auf; nach einem Neustart oder Sprung der Kette sind die Ecken neu zu bestätigen; `LISTEN` und `NOTIFY` über die direkte Verbindung.
- **design.md**: 12.20 bekommt oben Zustand und Verzögerung, die Vorschau per WHEP, die Knöpfe „Kampf beginnt“, „Kampf vorbei“, „Sitzung beenden“ und den QR Code für die Kamera; 12.21 ist die Kameraseite im Browser statt einer App.
- **Konzept**: Abschnitt 10.1 (Eingang MediaMTX, Zuschauer über Cloudflare Stream, Analyse greift am Eingang ab), 10.2 (Webseite im Handybrowser statt App, App nur bei Bedarf), Abschnitt 17 Punkt 4 (Streaming entschieden).

## Decision

**Chosen option**: Option 1 aus [rationale.md](rationale.md): eigener Eingang mit MediaMTX auf einem kleinen Server, Cloudflare Stream nur für Zuschauer, Liveworker auf dem Mac mit derselben Erkennung und eigener Aufnahme, Kamera als Webseite im Handybrowser.

**Implementation skills**: `webrtc` (`claude-dev-suite/claude-dev-suite`, `~/.claude/skills/webrtc/`) · `hetzner-cloud` (`laguagu/claude-code-nextjs-skills`, `~/.claude/skills/hetzner-cloud/`) · `ffmpeg` (`~/.claude/skills/ffmpeg/`) · `rust-concurrency` (`full-stack-skills/rust-skills`, `~/.claude/skills/rust-concurrency/`) · `rust-async-patterns` (`~/.claude/skills/rust-async-patterns/`) · `axum-web-framework` (`manutej/luxor-claude-marketplace`, `~/.claude/skills/axum-web-framework/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`) · `nextjs-turbopack` (`affaan-m/ecc`, `~/.claude/skills/nextjs-turbopack/`) · `use-railway` (`~/.claude/skills/use-railway/`)

## Build plan

Die Einzelschritte stehen in den Teilspecs.

Slice 7:
1. Eingang Schritte 1 und 2 ([0008-eingang-aufzeichnung.md](0008-eingang-aufzeichnung.md)): Server, Prüfung, Weiterleitung, Sitzungen mit Cloudflare Input.
2. Liveanalyse Schritt 1 ([0008-liveanalyse.md](0008-liveanalyse.md)) und Kamera Schritt 1 ([0008-kamera-browser.md](0008-kamera-browser.md)): Handy sendet, Mac empfängt.
3. Liveanalyse Schritt 2: ein Kampf läuft live mit Ereignissen und Prognose.
4. Liveanalyse Schritt 3 und Kamera Schritt 2: Prüfliste und „Live gehen“.
5. Eingang Schritt 3 und Kamera Schritt 3: Aufnahme, Abschluss, Sicherung mit Upload.
6. Liveanalyse Schritt 4, dann Testevent: Eingang Schritt 4 und Liveanalyse Schritt 5 (Vorsprung, Verzögerung, Gleichheit).

## Consequences

**Positive**:
- Jedes aktuelle Handy wird zur Kamera, ohne App Store.
- Die Analyse hat das früheste Signal, Zuschauer sehen später als unsere Daten.
- Livelauf und spätere Auswertung derselben Aufnahme stimmen überein, also lässt sich jeder Livekampf nachprüfen.
- Cloudflare kostet nur, was Zuschauer sehen; der Eingang kostet einen kleinen Server.

**Negative / tradeoffs**:
- Ein eigener Server muss laufen; fällt er aus, gibt es weder Analyse noch Zuschauerbild (Sperren nach Spec 0007b greifen).
- Der Mac muss während jedes Events laufen und online sein.
- Browsergrenzen: Bildschirm muss an bleiben, oft 30 statt 60 Bilder je Sekunde, kein Akkustand auf dem iPhone.
- Mehrere Aufnahmen desselben Abends (eigene, Cloudflare, Sicherung vom Handy) belegen Speicher.

**Neutral**:
- Neue Rolle `worker --role live`, neuer Ordner `infra/relay/`, neue Route `/camera/[token]`.
- Ein Kamerawinkel je Sitzung; mehrere Kameras je Abend sind nicht Teil dieses Specs.

## Follow-up

- [ ] Eigene App (iPhone zuerst) nur entscheiden, wenn Testevents zeigen, dass 60 Bilder je Sekunde oder Senden bei gesperrtem Bildschirm nötig sind.
- [ ] Zuschauerseite mit Bezahlschranke und signierten Wiedergabeadressen bei Cloudflare (Spec J, Feature 37).
- [ ] Neue Skills (`webrtc`, `hetzner-cloud`) im passenden `AGENTS.md` eintragen (`/audit` oder `/sync`): `webrtc` im Web, `hetzner-cloud` bei `infra/relay/`.

## Rationale

Begründung und verworfene Optionen: siehe [rationale.md](rationale.md).
