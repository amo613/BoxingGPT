# Bereich: Live

Liveübertragung, Analyse in Echtzeit und Liveprognose. Dieselben Modelle wie bei Uploads, nur mit Livesignal. Übersicht in [index.md](index.md).

## Slice 7: Live

### 29. Liveeingang und Aufzeichnung · in-progress
Livebilder von Handy oder Veranstalterkamera über einen günstigen, fertigen Streamingdienst annehmen, gleichzeitig an Zuschauer und Analyse verteilen und aufzeichnen. Die Analyse greift das Signal möglichst früh ab, damit unsere Daten schneller sind als der Zuschauerstream (basis: Konzept 10.1, Entscheidung vom 28.10.2026).
**Done when:** ein Livestream erreicht Zuschauer und Analyse gleichzeitig, die Analyse bekommt das Signal mit weniger Verzögerung als die Zuschauer, und jeder Stream liegt danach als Aufnahme vor.
**Spec:** H Livebetrieb, gemeinsam mit Feature 30 und 32
- [x] Design it (spec): `/architect Livebetrieb`
- [ ] Build it: `/develop Liveeingang und Aufzeichnung`
   - [ ] Eingangsserver mit MediaMTX, Prüfung, Weiterleitung an Cloudflare (AC-2, AC-3, AC-8)
   - [ ] Sitzungen mit berechneten Tokens und Cloudflare Input, Ende (AC-1, AC-7)
   - [ ] Aufnahme im Liveworker, Abschluss mit Rückfall auf Cloudflare, Messung des Vorsprungs (AC-4, AC-5, AC-6)
- [ ] Verify it: `/check verify Liveeingang und Aufzeichnung`
- [ ] Test it: `/test Liveeingang und Aufzeichnung`
Spec [0008a](../specs/0008-livebetrieb/0008-eingang-aufzeichnung.md)

### 30. Liveanalyse in Echtzeit · in-progress
Die Modelle aus der Kampfanalyse laufen live mit einem kurzen, festen Puffer (basis: Konzept 3 und 8.3, ein Modell für Upload und live).
**Done when:** die Verarbeitung liegt höchstens 2 Sekunden hinter dem Bild (dazu kommt die feste Zusagezeit je Ereignisart, etwa 2,5 s bei Schlägen), und Liveauswertung und spätere Auswertung derselben Aufnahme liefern dieselben Ereignisse.
**Spec:** H Livebetrieb, gemeinsam mit Feature 29 und 32
- [x] Design it (spec): `/architect Livebetrieb`
- [ ] Build it: `/develop Liveanalyse in Echtzeit`
   - [ ] Liveworker mit SRT Empfang, Raster, Zustand und Sprung bei Verzögerung (AC-1, AC-4, AC-6, AC-10)
   - [ ] Kämpfe starten und beenden, Kette je Kampf, Ereignisse und Prognose live, Einrichtungsprüfung (AC-2, AC-3, AC-4, AC-8)
   - [ ] Neustart, Testevent mit Verzögerung und Vergleich zur späteren Auswertung (AC-5, AC-7, AC-9)
- [ ] Verify it: `/check verify Liveanalyse in Echtzeit`
- [ ] Test it: `/test Liveanalyse in Echtzeit`
Spec [0008b](../specs/0008-livebetrieb/0008-liveanalyse.md)

### 31. Live Prognose und Marktsperren · in-progress · GA
Die Kampfverlauf Prognose live: vollautomatisch, mit Sperren bei Knockdown, Unterbrechung oder Signalausfall, und mit Korrekturen während des Kampfes. Niemand muss ständig bestätigen (basis: Entscheidung vom 28.10.2026, GA wegen Wetten).
**Done when:** Wahrscheinlichkeiten aktualisieren sich bei jedem Ereignis, Sperren greifen automatisch und heben sich selbst wieder auf, eine Korrektur wirkt sofort, und ohne Signal ist der Markt immer gesperrt.
**Spec:** G Liveprognose, gemeinsam mit Feature 26
- [x] Design it (spec): `/architect Liveprognose`
- [ ] Build it: `/develop Live Prognose und Marktsperren`
   - [ ] Rechnung im Liveworker, Sperrregeln, Herzschlag und Ablauf nach 2 s (AC-1, AC-2, AC-3, AC-4, AC-7)
   - [ ] WebSocket, Sperren von Hand, Korrekturen während des Kampfes (AC-1, AC-5, AC-6)
   - [ ] Livekontrolle 12.20, Vergleich mit der Wiedergabe, Neustart, Bericht der Sperren (AC-8 bis AC-12)
- [ ] Verify it: `/check verify Live Prognose und Marktsperren`
- [ ] Test it: `/test Live Prognose und Marktsperren`
- [ ] Review it (fresh model): `/check review Live Prognose und Marktsperren`
- [ ] Document it: `/document Live Prognose und Marktsperren`
Spec [0007b](../specs/0007-liveprognose/0007-live-sperren.md)

### 32. Kamera App · in-progress
Kameraseite im Handybrowser für Veranstalter und Gyms (keine App aus dem Store, Entscheidung vom 04.11.2026): Handy als Kamera, Prüfung des Aufbaus vor dem Start (ganzer Ring im Bild, Höhe und Winkel, Bildrate, Akku, Speicher), Livestream und Sicherungsaufnahme. Ein kleines Modell auf dem Handy erzwingt gute Bilder, wie Hooper es mit dem Korb macht (basis: Hooper Teardown Abschnitt 10, Konzept 5.0).
**Done when:** der Startknopf wird erst aktiv, wenn der Aufbau stimmt, der Stream läuft stabil, und bei Netzproblemen bleibt die lokale Aufnahme erhalten und wird später hochgeladen.
**Spec:** H Livebetrieb, gemeinsam mit Feature 29 und 30
- [x] Design it (spec): `/architect Livebetrieb`
- [ ] Build it: `/develop Kamera App`
   - [ ] Kameraseite mit WHIP, Wiederverbinden und wachem Bildschirm (AC-1, AC-3, AC-6)
   - [ ] Prüfliste und „Live gehen“ (AC-2, AC-7)
   - [ ] Sicherung und Upload mit Fortsetzen (AC-4, AC-5)
- [ ] Verify it: `/check verify Kamera App`
- [ ] Test it: `/test Kamera App`
Spec [0008c](../specs/0008-livebetrieb/0008-kamera-browser.md)
