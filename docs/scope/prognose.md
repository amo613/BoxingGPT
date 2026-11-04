# Bereich: Prognose

Ratings, Prognosen vor und während des Kampfes, Rundenwertung und Kalibrierung. Die Modelle lernen Zusammenhänge zwischen Statistik und Ergebnis, nicht einzelne Kämpfer: neue Kämpfer funktionieren sofort, ohne neues Training. Übersicht in [index.md](index.md).

## Slice 1: Durchstich

### 10. Erste Prognose vor dem Kampf · in-progress
Aus den Kampfbilanzen ein erstes Rating berechnen und vor jedem Kampf eine Siegwahrscheinlichkeit zeigen. Das Rating passt sich mit jedem neuen Kampf sofort an, nach dem Muster deines Elo aus dem TikTok Projekt (basis: Konzept 8.1 und Anhang B, Entscheidung vom 28.10.2026).
**Done when:** jeder Kampf in der Datenbank zeigt eine Siegwahrscheinlichkeit, ein neu eingetragener Kämpfer bekommt sofort einen Startwert, ein neu eingetragenes Ergebnis ändert die Ratings ohne neues Training, und ein Rückblicktest auf vergangene Kämpfe zeigt, dass die Prognose besser ist als Zufall und als die reine Bilanz.
**Spec:** E Statistik und Prognose, gemeinsam mit Feature 22, 23, 24, 25 und 27
- [x] Design it (spec): `/architect Statistik und Prognose`
- [ ] Build it: `/develop Erste Prognose vor dem Kampf`
   - [ ] Ratingtabellen, Elo Version 1 mit Startwerten, Pools und grober Spanne (AC-1, AC-2, AC-3, AC-7)
   - [ ] Sofortiges Rechnen und gebündelte Neuberechnung (AC-4)
   - [ ] Siegwahrscheinlichkeit für jeden Kampf mit Endpunkten und Anzeige (AC-5)
   - [ ] Rückblick gegen Zufall und Bilanz mit dem Grundumfang des Prüfstands aus 0005e (AC-6)
- [ ] Verify it: `/check verify Erste Prognose vor dem Kampf`
- [ ] Test it: `/test Erste Prognose vor dem Kampf`
Spec [0005a](../specs/0005-statistik-prognose/0005-rating.md)

## Slice 5: Prognose vertiefen

### 23. Kämpferrating mit Unsicherheit · in-progress
Das erste Rating ausbauen: wie sicher ein Wert ist, Inaktivität, Wechsel der Gewichtsklasse, Übergang von Amateur zu Profi, Startwerte für Kämpfer mit wenigen Kämpfen (basis: Konzept 8.1).
**Done when:** jedes Rating hat einen Unsicherheitswert, Inaktivität und Klassenwechsel erhöhen ihn, und der Rückblicktest ist besser als beim ersten Rating.
**Spec:** E Statistik und Prognose, gemeinsam mit Feature 10, 22, 24, 25 und 27
- [x] Design it (spec): `/architect Statistik und Prognose`
- [ ] Build it: `/develop Kämpferrating mit Unsicherheit`
   - [ ] Glicko 2 mit Monatsperioden, Pause und Klassenwechsel (AC-8)
   - [ ] Übergang Amateur zu Profi (AC-9)
   - [ ] Vergleich im Prüfstand und Umschalten der angezeigten Version (AC-10)
- [ ] Verify it: `/check verify Kämpferrating mit Unsicherheit`
- [ ] Test it: `/test Kämpferrating mit Unsicherheit`
Spec [0005a](../specs/0005-statistik-prognose/0005-rating.md)

### 24. Prognosemodell vor dem Kampf · in-progress
Sieger, Unentschieden, Methode (KO, technischer KO, Punktsieg einstimmig, geteilt oder mehrheitlich) und Runde des Abbruchs aus Rating und Statistiken beider Kämpfer vorhersagen. Alle Ausgänge kommen aus einer gemeinsamen Verteilung, damit sie zueinander passen (basis: Konzept 8.2, Entscheidung vom 28.10.2026).
**Done when:** für jeden Kampf gibt es zueinander passende Wahrscheinlichkeiten für alle Ausgänge, ein neuer Kämpfer mit Statistiken bekommt ohne neues Training eine Prognose, und die Prognosen sind im Rückblicktest kalibriert.
**Spec:** E Statistik und Prognose, gemeinsam mit Feature 10, 22, 23, 25 und 27
- [x] Design it (spec): `/architect Statistik und Prognose`
- [ ] Build it: `/develop Prognosemodell vor dem Kampf`
   - [ ] Merkmale mit Stand zum Kampfbeginn, Trainingszeilen, Export (AC-3, AC-6)
   - [ ] Logistische Teilmodelle trainieren und kalibrieren (AC-6)
   - [ ] Verteilung, Märkte, Symmetrie und Gründe in Rust (AC-1, AC-2, AC-4, AC-5, AC-8)
   - [ ] Speichern, tägliche und letzte Prognose, Tab „Forecast“ (AC-7)
   - [ ] Umschalten nach dem Rückblick, später LightGBM im Schatten (AC-6, AC-9)
- [ ] Verify it: `/check verify Prognosemodell vor dem Kampf`
- [ ] Test it: `/test Prognosemodell vor dem Kampf`
Spec [0005b](../specs/0005-statistik-prognose/0005-prognose-vor-kampf.md)

### 25. Rundenwertung · in-progress
Aus der Rundenstatistik schätzen, wie die Punktrichter eine Runde werten würden, passend zum jeweiligen Regelwerk (Profi mit drei Richtern, Amateur mit fünf) (basis: Konzept 8.5).
**Done when:** für analysierte Kämpfe stimmt unsere Rundenwertung mit der Mehrheit der offiziellen Punktzettel in einem im Spec festgelegten Anteil der Runden überein.
**Spec:** E Statistik und Prognose, gemeinsam mit Feature 10, 22, 23, 24 und 27
- [x] Design it (spec): `/architect Statistik und Prognose`
- [ ] Build it: `/develop Rundenwertung`
   - [ ] Rundenmerkmale und Trainingsdaten mit offiziellen Punkten (AC-3)
   - [ ] Modell mit Rauschtermen trainieren, zuerst Profi (AC-3, AC-4)
   - [ ] Auswertung, Punkte, Endpunkt und Ansicht 12.18 (AC-1, AC-2, AC-5)
- [ ] Verify it: `/check verify Rundenwertung`
- [ ] Test it: `/test Rundenwertung`
Spec [0005c](../specs/0005-statistik-prognose/0005-rundenwertung.md)

### 26. Kampfverlauf Prognose · in-progress
Die Siegwahrscheinlichkeit bei jedem Ereignis neu berechnen, auch mitten in der Runde: ein Punkteteil (verdeckte Punktzettel) plus ein Abbruchteil (Chance auf KO), mit automatischen Marktsperren bei Knockdown, Unterbrechung oder Ausfall. Zuerst als Wiedergabe auf aufgezeichneten Kämpfen, ohne Liveübertragung (basis: Konzept 8.3 und Anhang B, Muster aus dem TikTok Projekt).
**Done when:** für einen aufgezeichneten Kampf zeigt eine Kurve die Wahrscheinlichkeit über die Zeit, Sperren erscheinen an den richtigen Stellen, jede Neuberechnung dauert unter einer Millisekunde, und das Modell nutzt nachweislich keine Informationen aus der Zukunft.
**Spec:** G Liveprognose, gemeinsam mit Feature 31
- [x] Design it (spec): `/architect Liveprognose`
- [ ] Build it: `/develop Kampfverlauf Prognose`
   - [ ] Rechnung mit Prior, Abbruchteil, Punkteteil und Märkten, Startwerte, Tempo unter 1 ms (AC-1, AC-2, AC-3, AC-7, AC-12)
   - [ ] Tabellen, Stufe `signals`, Wiedergabe mit Sperren, Lecktest (AC-4, AC-5, AC-6, AC-8)
   - [ ] Kurve 12.17, Training der Parameter, Prüfstand je Phase (AC-9, AC-10, AC-11)
- [ ] Verify it: `/check verify Kampfverlauf Prognose`
- [ ] Test it: `/test Kampfverlauf Prognose`
Spec [0007a](../specs/0007-liveprognose/0007-kampfverlauf.md)

### 27. Kalibrierung und Rückblicktests · in-progress
Ein fester Prüfstand für alle Prognosen: stimmt eine Vorhersage von 70 % auch in 70 % der Fälle, und wie schneiden wir gegen einfache Vergleichsmodelle und, wo vorhanden, gegen Schlussquoten ab (basis: Konzept 8.4, Kalibrierung vor Genauigkeit).
**Done when:** jede Modellversion bekommt einen Bericht mit Kalibrierung je Kampfphase, Vergleich zu einfachen Basismodellen und, wo vorhanden, zu Schlussquoten, und die Testdaten sind zeitlich getrennt von den Trainingsdaten.
**Spec:** E Statistik und Prognose, gemeinsam mit Feature 10, 22, 23, 24 und 25
- [x] Design it (spec): `/architect Statistik und Prognose`
- [ ] Build it: `/develop Kalibrierung und Rückblicktests`
   - [ ] Grundumfang: Fenster, Siegmarkt, Zufall und Bilanz, Lecktest, schon für Slice 1 (AC-1, AC-2, AC-3, AC-5)
   - [ ] Alle Märkte, Basismodelle, Quotenvergleich, Zielwerte und Anzeige nur bei bestanden (AC-2, AC-3, AC-4)
   - [ ] Berichte in 12.12 und Bewertung der gespeicherten Prognosen (AC-6, AC-7)
- [ ] Verify it: `/check verify Kalibrierung und Rückblicktests`
- [ ] Test it: `/test Kalibrierung und Rückblicktests`
Spec [0005e](../specs/0005-statistik-prognose/0005-pruefstand.md)
