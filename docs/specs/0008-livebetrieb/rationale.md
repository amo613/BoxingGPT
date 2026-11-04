# 0008. Livebetrieb: Begründung

## Context

Live heißt: Ein Kampfabend wird von einem Handy oder einer Veranstalterkamera gefilmt, Zuschauer sollen zusehen, die Analyse soll Ereignisse und Prognosen in Echtzeit liefern, und danach soll jeder Kampf als Video vorliegen. Für Wetten zählt die Reihenfolge: Unsere Daten müssen vor dem Zuschauerbild da sein, sonst wetten Zuschauer auf Wissen, das wir noch nicht haben.

Die Rahmenbedingungen: Die Erkennung braucht die GPU deines Mac (Railway hat keine GPUs), und der Mac kann keine Verbindungen von außen annehmen. Der Projektinhaber will Handys allgemein nutzen, am liebsten im Browser ohne App, und einen günstigen, fertigen Streamingdienst. Zu Beginn sind es wenige Events im Monat zu je einigen Stunden mit einigen hundert Zuschauern.

Ein Handybrowser kann nur per WebRTC senden. Cloudflare Stream nimmt WebRTC zwar an, kann solche Streams aber weder aufzeichnen noch weiterleiten; RTMP und SRT Eingänge kann Cloudflare aufzeichnen und an bis zu 50 Ziele weiterleiten, aber nicht mit kurzer Verzögerung wiedergeben.

## Options considered

### Option 1: Eigener Eingang mit MediaMTX, Cloudflare nur für Zuschauer (gewählt)

MediaMTX auf einem kleinen Server nimmt WebRTC, RTMP und SRT an, leitet per SRT an Cloudflare weiter und lässt den Mac per SRT abholen.

**Pros**: jede Quelle möglich, auch der Browser; frühestes Signal für die Analyse; Zuschauer billig über Cloudflare; eine Stelle für Zugang und Prüfung.
**Cons**: ein eigener Server muss laufen und überwacht werden; ffmpeg auf dem Server für die Tonumwandlung.

### Option 2: Alles bei Cloudflare

Handy sendet per WebRTC direkt zu Cloudflare, Encoder per RTMP oder SRT; der Mac holt per WebRTC oder HLS ab.

**Pros**: kein eigener Server.
**Cons**: Browserstreams werden nicht aufgezeichnet und nicht weitergeleitet; Zuschauer über WebRTC sähen fast live und damit vor unseren Daten; Encoderstreams kann der Mac nur über HLS mit 10 s und mehr Verzögerung holen.

### Option 3: AWS IVS

Fertiger Dienst für Eingang (auch WebRTC) und Zuschauer.

**Pros**: alles aus einer Hand, sehr kurze Verzögerung möglich.
**Cons**: teurer (etwa 520 bis 570 $ im Monat beim angenommenen Umfang statt etwa 440 $), neuer Anbieter, Zuschauer schneller als unsere Daten, Abholung durch den Mac nicht vorgesehen.

## Rationale

Option 1 ist die einzige, die alle Kräfte zugleich erfüllt: Browserkamera, frühestes Signal für den Mac ohne eingehende Verbindungen, Aufzeichnung und billige Zuschauer. MediaMTX ist ein einzelnes fertiges Programm; auf einem kleinen Server mit Caddy für HTTPS und ohne Docker bleibt der Betrieb überschaubar. Cloudflare passt zu R2, das ohnehin kommt, und kostet nur nach gesehenen Minuten.

Die Analyseaufnahme schreibt der Liveworker selbst, weil nur sie genau die Zeitachse der Liveanalyse hat; damit ist „live gleich später“ prüfbar. Cloudflares Aufzeichnung ist der Rückfall, falls der Worker ausfällt, die Sicherung vom Handy die beste Qualität für die spätere Analyse; sie läuft über den vorhandenen Weg für Abendaufnahmen.

Die Kamera als Webseite folgt dem Wunsch des Projektinhabers und spart App Store und zwei Codebasen. Die Einrichtungsprüfung läuft am Stream auf dem Mac, weil dort die Modelle schon sind; im Browser liefe ONNX auf dem iPhone nur auf der CPU. Die Grenzen des Browsers (Bildschirm muss an bleiben, oft 30 statt 60 Bilder je Sekunde) sind für die Erkennung tragbar und werden bei Testevents geprüft.

## Evidence

**Stand am 04.11.2026** (Prüfung im Web, Einzelheiten in `docs/.agent-cache/research/livebetrieb-streaming.md`):
- Cloudflare Stream: Eingang RTMPS und SRT mit automatischer Aufzeichnung und Weiterleitung an bis zu 50 Ziele; WebRTC Eingang (WHIP) ohne Aufzeichnung und ohne Weiterleitung, WHEP Wiedergabe nur für WHIP Eingänge; Preise 5 $ je 1.000 Minuten gespeichert, 1 $ je 1.000 Minuten ausgeliefert, Eingang frei.
- Mux: RTMP, RTMPS, SRT, kein WHIP; Verzögerung etwa 5 s im schnellsten Modus; Auslieferung 0,001 $ je Minute nach 100.000 Freiminuten.
- AWS IVS: Eingang 2 $ je Stunde (Standard), Ausgabe je Zuschauerstunde, HD 0,072 $; Echtzeitbühnen per WebRTC.
- MediaMTX: aktuelle Version 1.21.3; WebRTC, SRT, RTMP, RTSP, HLS, Weiterleitung.
- Browser: `MediaRecorder` mit MP4 und H.264 in Safari ab iOS 14.5; Kamera im Hintergrund auf dem iPhone unzuverlässig; 1080p mit 60 Bildern je Sekunde in Safari nicht verlässlich belegt, deshalb mit `getSettings` prüfen; ONNX Runtime Web mit WebGPU nur für Chrome auf Android offiziell.
- Kostenschätzung (4 Events zu 6 Stunden, 300 Zuschauer): Cloudflare etwa 440 $, Mux etwa 380 $, IVS etwa 520 bis 570 $ im Monat; die Zuschauer machen fast alles aus.

**Gegenprüfung durch ein zweites Modell** (04.11.2026, nur lesend): 25 Hinweise, alle übernommen, ohne neue Tabelle; `live_session` ist dabei ein Feld kleiner geworden. Die wichtigsten:
- Livezeit aus der Uhr des Liveworkers je Abschnitt plus Zeitstempel im Abschnitt, damit sie über Abbrüche hält; Raster nach Zeitstempel mit fester Bildrate; Gleichheit live und später mit Toleranz, weil die Aufnahme neu kodiert ist.
- Kampfbeginn und Ende setzt die API aus der Livezeit der Zustandsmeldung; der Liveworker bemerkt sie über `LISTEN` auf der direkten Verbindung; 409, wenn er nicht antwortet.
- Berechnete Tokens statt gespeicherter, mit Zweck `publish` und `upload`; Gerätekennung, damit ein Handy nach einem Netzabbruch sofort wieder senden darf.
- Abschnittsdateien als MPEG TS, Zeitachse laufend in `timeline`, eigener Auftrag nach Neustart sofort wieder übernommen, Sprung statt Verwerfen bei zu großer Verzögerung.
- Weiterleitung an Cloudflare neu kodiert (720p, Schlüsselbild alle 2 s), mit Neustart; Hooks wiederholt.
- Sicherung vom Handy über die normale Arbeitskopie, Abendaufnahme nur ohne Livekämpfe; Upload mit Fortsetzen, CORS und Grenze.
- Prüfliste mit Werten, Grenzen und Einheiten vom Liveworker; „Live gehen“ auch für Encoder in der Livekontrolle.

## References

**Project sources**
- [Konzept](../../concept/boxinggpt-konzept.md), Abschnitte 5.0, 10.1 bis 10.4, 17
- [Spec 0001 Fundament](../0001-fundament/index.md): Hosting, Medienspeicher, Warteschlange, Anmeldung
- [Spec 0004 Bilderkennung](../0004-bilderkennung/index.md): Upload und live gleich, Zusagezeiten, Abendaufnahmen
- [Spec 0007 Liveprognose](../0007-liveprognose/index.md): Sperren, `frames_missing`, `lag`
- Installierte Skills: `webrtc`, `hetzner-cloud`, `ffmpeg`, `use-railway`

**Practices and standards**
- WHIP (WebRTC Senden per HTTP) und SRT für robuste Übertragung
- Aufnahme mit derselben Zeitachse wie die Liveauswertung, damit sich jeder Lauf nachprüfen lässt
- Ausfallsicher sperren, wenn das Signal fehlt (Spec 0007)

**Links** (am 04.11.2026 im Web geprüft)
- [Cloudflare Stream: Stream Live](https://developers.cloudflare.com/stream/stream-live/)
- [Cloudflare Stream: WebRTC (WHIP, WHEP)](https://developers.cloudflare.com/stream/webrtc-beta/)
- [Cloudflare Stream: Preise](https://developers.cloudflare.com/stream/pricing/)
- [Mux: Live Streaming starten](https://www.mux.com/docs/guides/start-live-streaming)
- [Mux: Preise](https://www.mux.com/pricing)
- [AWS IVS: Preise](https://aws.amazon.com/ivs/pricing/)
- [MediaMTX Releases](https://github.com/bluenviron/mediamtx/releases)
- [Can I use: MediaRecorder](https://caniuse.com/mediarecorder)
