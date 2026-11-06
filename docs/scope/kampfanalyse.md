# Bereich: Kampfanalyse

Die Bilderkennung: vom Video zu Ereignissen und Statistik. Übersicht in [index.md](index.md).

## Slice 1: Durchstich

### 9. Kampfanalyse Durchstich · in-progress
Der erste echte Weg durch alles: ein Video eines bekannten Kampfes rein, beide Boxer erkannt und ihren Ecken zugeordnet, geworfene Schläge pro Runde gezählt, als Ereignisse gespeichert und auf einer internen Kampfseite angezeigt. Bewusst schmal, aber nichts davon ist Attrappe (basis: Tracer Bullet, der erste Durchstich ist das Grundgerüst).
**Done when:** für ein hochgeladenes Video siehst du auf einer internen Kampfseite beide Kämpfer mit Ecke, die Zahl der geworfenen Schläge pro Runde und Kämpfer, und ein Klick auf eine Zahl springt zur Stelle im Video.
**Spec:** D Bilderkennung, gemeinsam mit Feature 16, 17, 18, 19, 20 und 28
- [x] Design it (spec): `/architect Bilderkennung`
- [ ] Build it: `/develop Kampfanalyse Durchstich`
   - [ ] Tempotest, Stufenrahmen mit Zwischenspeicher, Analyseauftrag, Endpunkte und Befehle (AC-1, AC-9, AC-10, AC-11, AC-13)
   - [ ] Personen, Spuren, Haltung, Gruppen, Ecken und Eckenbestätigung (AC-3, AC-4, AC-12)
   - [ ] Startmarkierungen, Gong und Runden, erstes Schlagmodell (AC-5, AC-6, AC-7, AC-8)
   - [ ] Schreiben und Kampfseite mit Sprung ins Video, Tempomessung (AC-2, AC-9, AC-11)
- [ ] Verify it: `/check verify Kampfanalyse Durchstich`
- [ ] Test it: `/test Kampfanalyse Durchstich`
Spec [0004a](../specs/0004-bilderkennung/0004-ablauf-durchstich.md) · Code: `backend/crates/{domain,media,vision,worker}`, `ml/scripts/strike_candidates.py`

## Slice 3: Lernen und Messen

### 14. KI gestütztes Markieren · in-progress
Schläge in den Trainingsvideos werden automatisch vorgeschlagen und vom KI Agenten in einem fertigen, kostenlosen Markierprogramm geprüft und korrigiert. Eine kleine Kontrollmenge prüft ein Mensch (oder ein günstiger Dienstleister), damit wir die Qualität der Markierungen kennen. „Geworfen“ und Schlagtyp sind so gut machbar, „getroffen oder geblockt“ braucht die menschliche Kontrolle am stärksten (basis: Entscheidung vom 28.10.2026, Konzept 9.2).
**Done when:** ein Startpaket von 300 Runden ist nach einem schriftlichen Leitfaden markiert, eine Kontrollmenge von 20 Runden ist von Claude Bild für Bild markiert und von dir an allen unsicheren Stellen und einer Stichprobe der sicheren geprüft, und die Übereinstimmung zwischen Claude und dir ist je Merkmal gemessen und dokumentiert (Entscheidung vom 30.10.2026: Claude zuerst, du prüfst, wo er unsicher ist).
**Spec:** F Videokorpus und Training, gemeinsam mit Feature 12 und 15
- [x] Design it (spec): `/architect Videokorpus und Training`
- [ ] Build it: `/develop KI gestütztes Markieren`
   - [ ] Leitfaden, Format `strike_labels_v2`, eine Runde einmal durch Label Studio und zurück (AC-1, AC-2, AC-4 bis AC-7)
   - [ ] Stand in 12.11, Kontrollmenge und Knockdown Runden mit reservierten Events (AC-3, AC-10, AC-12, AC-14)
   - [ ] Startpaket von 300 Runden, Übereinstimmung je Merkmal, Ablauf bei Schwäche, übrige Markierarten (AC-3, AC-8, AC-9, AC-11, AC-13)
- [ ] Verify it: `/check verify KI gestütztes Markieren`
- [ ] Test it: `/test KI gestütztes Markieren`
Spec [0006b](../specs/0006-videokorpus-training/0006-markieren.md)

### 15. Messstand und Messlatten · in-progress
Ein fester Prüfstand, der jede Modellversion automatisch gegen Markierungen und öffentliche Zahlen misst. Die Messlatten entscheiden, wann wir zum nächsten Schritt gehen (basis: Entscheidung vom 28.10.2026, Messlatten vorab festlegen statt nach Gefühl).
**Done when:** jede neue Modellversion bekommt automatisch einen Bericht, und darin sind die Messlatten geprüft: die Schlagzahl pro Runde liegt in mindestens 8 von 10 Runden höchstens 15 % neben veröffentlichten Zahlen (wo es sie gibt), und der Schlag, der einen Knockdown auslöst, gehört in mindestens 8 von 10 Fällen zu den 5 % wuchtigsten Schlägen des Kampfes.
**Spec:** F Videokorpus und Training, gemeinsam mit Feature 12 und 14
- [x] Design it (spec): `/architect Videokorpus und Training`
- [ ] Build it: `/develop Messstand und Messlatten`
   - [ ] Prüfläufe mit `mode = eval`, Messgrößen der Schlagerkennung, Bericht automatisch nach dem Veröffentlichen (AC-2, AC-3, AC-6, AC-7, AC-10)
   - [ ] Prüfmengen einfrieren, Leckprüfung, Messlatten Schlagzahl und Wucht (AC-1, AC-4, AC-5, AC-6)
   - [ ] Vergleich mit der aktiven Version, Sperre bei Rückschritt, Ansicht 12.12 (AC-7, AC-8, AC-9, AC-10)
- [ ] Verify it: `/check verify Messstand und Messlatten`
- [ ] Test it: `/test Messstand und Messlatten`
Spec [0006c](../specs/0006-videokorpus-training/0006-messstand.md)

## Slice 4: Analyse vertiefen

### 16. Videovorverarbeitung · in-progress
Schnitte, Zeitlupenwiederholungen, Zuschauerbilder und Einblendungen erkennen und ausfiltern, Zeit in Sekunden statt in Bildern führen und die Tonspur (Gong, Aufprall) aufbereiten. Öffentliche Kämpfe sind voll davon, ohne diesen Schritt zählen wir Schläge doppelt (basis: Konzept 5.1, schlechteste Quelle zuerst).
**Done when:** Wiederholungen werden nicht doppelt gezählt, nur echte Ringansicht fließt in die Statistik, und Videos mit 25, 30, 50 und 60 Bildern pro Sekunde laufen durch dieselben Modelle.
**Spec:** D Bilderkennung, gemeinsam mit Feature 9, 17, 18, 19, 20 und 28
- [x] Design it (spec): `/architect Bilderkennung`
- [ ] Build it: `/develop Videovorverarbeitung`
   - [ ] Schnitte, Abschnittsarten, Zeitlupe, Ränder und Überschreibungen, schon im Durchstich (Slice 1) (AC-1, AC-2, AC-3, AC-4, AC-7, AC-8)
   - [ ] Abschnittsmodell Version 2 und Messung auf der Kontrollmenge (AC-3, AC-5)
   - [ ] Laufende Einblendungsmaske und Tonmerkmal am Kontakt (AC-4, AC-6)
- [ ] Verify it: `/check verify Videovorverarbeitung`
- [ ] Test it: `/test Videovorverarbeitung`
Spec [0004b](../specs/0004-bilderkennung/0004-vorverarbeitung.md)

### 17. Schlagerkennung vollständig · in-progress
Jeden Schlag mit Zeitpunkt, Hand, Technik (Jab, Cross, Haken, Aufwärtshaken, Überhand) und Ziel (Kopf, Körper) erkennen, robust auch bei 30 Bildern pro Sekunde. Die Modelle schauen nie in die Zukunft, damit dieselben Modelle später live laufen (basis: Konzept 3 und 5.6, ein Modell für Upload und live).
**Done when:** die Messlatte für Schlagzahlen ist erfüllt, Technik und Ziel erreichen auf der Kontrollmenge die im Spec festgelegte Genauigkeit, und das Ergebnis ist bei Upload und simuliertem Livebetrieb gleich.
**Spec:** D Bilderkennung, gemeinsam mit Feature 9, 16, 18, 19, 20 und 28
- [x] Design it (spec): `/architect Bilderkennung`
- [ ] Build it: `/develop Schlagerkennung vollständig`
   - [ ] Schlagmodell Version 2 mit Technik und Ziel, Messung gegen Kontrollmenge und veröffentlichte Zahlen (AC-1, AC-2)
   - [ ] Prüfstände für Livevergleich und Abschneiden, Tempo der vollen Kette (AC-3, AC-4, AC-11)
- [ ] Verify it: `/check verify Schlagerkennung vollständig`
- [ ] Test it: `/test Schlagerkennung vollständig`
Spec [0004c](../specs/0004-bilderkennung/0004-schlaege-treffer.md)

### 18. Treffer und Wucht · in-progress
Für jeden Schlag schätzen, ob er sauber trifft, teilweise trifft, geblockt wird oder verfehlt, und wie viel Wirkung er hat. Die Wirkungszahl entsteht aus Handschuhgeschwindigkeit, Schlagtyp, Ziel, Reaktion des Getroffenen (Kopf schnellt weg, Wackeln, Rückwärtsgehen) und Aufprallgeräusch. Unsicheres zählt nur als geworfen (basis: Entscheidung vom 28.10.2026, Konzept 5.7).
**Done when:** jeder Schlag trägt Wahrscheinlichkeiten für sein Ergebnis und eine Wirkungszahl, die Wucht Messlatte aus Feature 15 ist erfüllt, und unsichere Schläge erscheinen in der Statistik als geworfen, nicht als getroffen.
**Spec:** D Bilderkennung, gemeinsam mit Feature 9, 16, 17, 19, 20 und 28
- [x] Design it (spec): `/architect Bilderkennung`
- [ ] Build it: `/develop Treffer und Wucht`
   - [ ] Treffermodell und Kennzahlen Version 2 für gelandet (AC-5, AC-6)
   - [ ] Wuchtformel mit Teilwerten und Wucht Messlatte (AC-7, AC-8)
   - [ ] Stärkste Schläge und Tab „Strikes“ (AC-10)
   - [ ] Gelernte Wucht, sobald sie die Messlatte schlägt (AC-9)
- [ ] Verify it: `/check verify Treffer und Wucht`
- [ ] Test it: `/test Treffer und Wucht`
Spec [0004c](../specs/0004-bilderkennung/0004-schlaege-treffer.md)

### 19. Kampfereignisse · in-progress
Rundenbeginn und Rundenende, Knockdown, Anzählen, Clinch, Unterbrechungen durch den Ringrichter und Kampfende automatisch erkennen (basis: Konzept 5.9).
**Done when:** Rundenzahl und Knockdowns stimmen bei den Vergleichskämpfen mit den öffentlichen Ergebnissen überein, und das Kampfende wird mit Runde und Zeit erkannt.
**Spec:** D Bilderkennung, gemeinsam mit Feature 9, 16, 17, 18, 20 und 28
- [x] Design it (spec): `/architect Bilderkennung`
- [ ] Build it: `/develop Kampfereignisse`
   - [ ] Kampfzustand, Runden und Kampfende (AC-1, AC-4)
   - [ ] Knockdown, Anzählen, Clinch, Ringrichter, Auslagewechsel (AC-2, AC-3, AC-8)
- [ ] Verify it: `/check verify Kampfereignisse`
- [ ] Test it: `/test Kampfereignisse`
Spec [0004d](../specs/0004-bilderkennung/0004-ereignisse-ring.md)

### 20. Defensive und Ringkontrolle · in-progress
Ausweichen, Blocken, Kontern, Position im Ring, Druck und Distanz erfassen, damit sichtbar wird, wer den Kampf bestimmt (basis: Konzept 5.8).
**Done when:** pro Runde und Kämpfer gibt es Werte für Defensive, Zeit in der Ringmitte und an den Seilen, Druck und Distanz, jeweils mit Videostellen als Beleg.
**Spec:** D Bilderkennung, gemeinsam mit Feature 9, 16, 17, 18, 19 und 28
- [x] Design it (spec): `/architect Bilderkennung`
- [ ] Build it: `/develop Defensive und Ringkontrolle`
   - [ ] Ringecken, Positionen, Zonen und Ringkarte (AC-5, AC-8)
   - [ ] Abwehr und Konter (AC-6)
   - [ ] Kennzahlen Version 2 mit Herkunft, Tab „Ring“ (AC-7)
- [ ] Verify it: `/check verify Defensive und Ringkontrolle`
- [ ] Test it: `/test Defensive und Ringkontrolle`
Spec [0004d](../specs/0004-bilderkennung/0004-ereignisse-ring.md)

### 21. Korrekturen und Prüfpfad · in-progress
Alles Automatische lässt sich von Hand ändern (Ecke, Runde, Schlag, Ereignis), nachträglich und später auch live. Jede Änderung ist mit Person und Zeitpunkt nachvollziehbar (basis: Entscheidung vom 28.10.2026, vollautomatisch mit Korrektur).
**Done when:** eine Korrektur ändert sofort Statistik und Prognose, der ursprüngliche Wert bleibt erhalten, und für jede Zahl lässt sich zeigen, aus welchen Ereignissen und Korrekturen sie entsteht.
**Spec:** B Domäne und Datenmodell, gemeinsam mit Feature 3 und 4
- [x] Design it (spec): `/architect Domäne und Datenmodell`
- [ ] Build it: `/develop Korrekturen und Prüfpfad`
   - [ ] Änderungszähler, gültige Ereignisse, Statistik mit Herkunft (AC-4, AC-8), schon für Slice 1
   - [ ] Korrekturen anlegen und zurücknehmen mit feiner Konfliktprüfung (AC-1, AC-2, AC-3, AC-6)
   - [ ] Übertragung bei Wechsel von Lauf oder Hauptvideo, Prüfliste (AC-5)
   - [ ] Prüfpfad an allen Handlungswegen (AC-7)
- [ ] Verify it: `/check verify Korrekturen und Prüfpfad`
- [ ] Test it: `/test Korrekturen und Prüfpfad`
Spec [0002c](../specs/0002-domaene-datenmodell/0002-korrekturen-pruefpfad.md)

### 22. Kampfstatistik und interne Profile · in-progress
Alle Kennzahlen pro Runde, Kampf und Karriere berechnen und intern zeigen: beste und schlechteste Runden, Leistung nach Rundennummer, Stärken und Schwächen im Vergleich zur Gewichtsklasse (basis: Konzept 7).
**Done when:** für jeden analysierten Kämpfer gibt es eine interne Profilseite mit Karrierewerten, Rundenverlauf und Vergleich zur Gewichtsklasse, und jede Kennzahl hat eine feste, versionierte Definition.
**Spec:** E Statistik und Prognose, gemeinsam mit Feature 10, 23, 24, 25 und 27
- [x] Design it (spec): `/architect Statistik und Prognose`
- [ ] Build it: `/develop Kampfstatistik und interne Profile`
   - [ ] Register der Karrierekennzahlen und Kampfzusammenfassung (AC-1, AC-3, AC-6)
   - [ ] Profil mit Form, Entwicklung, Rundennummer und Vergleichen, Profilseite 12.6 (AC-2, AC-5, AC-7)
   - [ ] Vergleichswerte je Gewichtsklasse und Perzentile (AC-4)
- [ ] Verify it: `/check verify Kampfstatistik und interne Profile`
- [ ] Test it: `/test Kampfstatistik und interne Profile`
Spec [0005d](../specs/0005-statistik-prognose/0005-statistik-profile.md)

## Slice 6: Ganze Abende

### 28. Abend in Kämpfe zerlegen · in-progress
Eine Aufnahme eines ganzen Kampfabends (Kamera läuft durch) automatisch in einzelne Kämpfe teilen und jeden der Kampfkarte zuordnen (basis: Entscheidung vom 28.10.2026, ganze Abende werden gefilmt).
**Done when:** für eine Abendaufnahme erkennt das System Beginn und Ende jedes Kampfes, ordnet beide Kämpfer der Kampfkarte zu, und eine falsche Zuordnung lässt sich mit einem Schritt korrigieren.
**Spec:** D Bilderkennung, gemeinsam mit Feature 9, 16, 17, 18, 19 und 20
- [x] Design it (spec): `/architect Bilderkennung`
- [ ] Build it: `/develop Abend in Kämpfe zerlegen`
   - [ ] Abtastung, Abendzustand und Grenzen (AC-1, AC-2, AC-7)
   - [ ] Zuordnung zur Kampfkarte und Annehmen (AC-3, AC-4, AC-6)
   - [ ] Korrektur in einem Schritt (AC-5)
- [ ] Verify it: `/check verify Abend in Kämpfe zerlegen`
- [ ] Test it: `/test Abend in Kämpfe zerlegen`
Spec [0004e](../specs/0004-bilderkennung/0004-abendaufnahmen.md)
