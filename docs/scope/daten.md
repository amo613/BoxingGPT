# Bereich: Daten

Kämpferdaten, Trainingsvideos und öffentliche Vergleichsdaten. Übersicht in [index.md](index.md).

## Slice 1: Durchstich

### 8. Kämpferdaten Import Deutschland · in-progress
Deine Datei mit deutschen Profis und Amateuren einlesen, Rohtext vereinheitlichen (Größe, Gewicht, Runden, Ergebniscodes von Profis und Amateuren) und jede Angabe mit ihrer Quelle speichern, damit die Quelle später lizenziert oder ersetzt werden kann (basis: Konzept 9.4a, Befund der Datei vom 28.10.2026).
**Done when:** alle 1.287 Profileinträge (1.274 Kämpfer, dazu 2.800 Gegner) und 5.538 Kampfeinträge (5.004 Kämpfe und 22 angesetzte ohne Gegner) sind importiert, Profi und Amateurergebnisse folgen einem gemeinsamen Schema, angesetzte Kämpfe erscheinen als kommende Kämpfe, jede Angabe trägt ihre Quelle, und ein erneuter Import erzeugt keine Dubletten.
**Spec:** C Kämpferdaten, gemeinsam mit Feature 11 und 13
- [x] Design it (spec): `/architect Kämpferdaten`
- [ ] Build it: `/develop Kämpferdaten Import Deutschland`
   - [ ] Importtabellen, Startquellen, Amateur Gewichtsklassen, Ablauf mit Sperre je Quelle (AC-2, AC-5, AC-11)
   - [ ] Vereinheitlichung der Rohtexte und Ergebniscodes (AC-3, AC-4)
   - [ ] Anschluss Deutschlanddatei mit Aufstellung, Titeln, Altersklassen und kommenden Kämpfen (AC-1, AC-6, AC-7, AC-8, AC-12)
   - [ ] Befehle, Ringrichter zu Personen, Zurückziehen, Ansicht der Läufe (AC-9, AC-10, AC-11, AC-13)
   - [ ] Abnahme mit der Deutschlanddatei (AC-1, AC-2)
- [ ] Verify it: `/check verify Kämpferdaten Import Deutschland`
- [ ] Test it: `/test Kämpferdaten Import Deutschland`
Spec [0003a](../specs/0003-kaempferdaten/0003-import.md)

## Slice 2: Daten verbreitern

### 11. Kämpferdaten erweitern · in-progress
Weitere Länder (zuerst USA) und die Kampfhistorien der Gegner ergänzen, Altersangaben beschaffen und Kämpfer über alle Quellen hinweg abgleichen. Ohne Gegnerhistorien bleibt jedes Rating schief (basis: Konzept 9.4 und 9.4a, Gegner liegen nur als Kennung vor).
**Done when:** Gegner der importierten Kämpfer haben eigene Kampfhistorien, derselbe Kämpfer aus zwei Quellen wird als einer erkannt, Widersprüche landen in einer Prüfliste, und das Alter ist je Kämpfer belegt oder ausdrücklich als unbekannt markiert.
**Spec:** C Kämpferdaten, gemeinsam mit Feature 8 und 13
- [x] Design it (spec): `/architect Kämpferdaten`
- [ ] Build it: `/develop Kämpferdaten erweitern`
   - [ ] Beispielseiten und Abrufrahmen mit Tempo, Pause, Tiefe und Auffrischen (AC-1, AC-2, AC-3, AC-9, AC-10)
   - [ ] BoxRec Abruf für Deutschland und USA, Wikidata, Alter beim Lesen (AC-2, AC-4, AC-8, AC-9)
   - [ ] Prüfliste für Widersprüche (AC-7, AC-11)
   - [ ] Abgleich über Namen mit dem DBV und Prüfung der Zusammenführung (AC-5, AC-6, AC-10)
   - [ ] World Boxing und weitere Anschlüsse nach dem Katalog (AC-5, AC-10)
- [ ] Verify it: `/check verify Kämpferdaten erweitern`
- [ ] Test it: `/test Kämpferdaten erweitern`
Spec [0003b](../specs/0003-kaempferdaten/0003-quellen-abgleich.md)

### 12. Videosuche und Zuordnung · in-progress
Das System sucht selbst öffentliche Videos zu Kämpfen in unserer Datenbank, ordnet sie dem richtigen Kampf zu und speichert Herkunft und Qualität. Jedes zugeordnete Video bringt Ergebnis, Methode und Abbruchrunde als kostenlose Markierung mit. Jugendkämpfe dürfen ins Training, werden aber gekennzeichnet (basis: Konzept 9.1, Entscheidung vom 28.10.2026).
**Done when:** zu einem bekannten Kampf findet das System passende Videos, ordnet sie mit einem Vertrauenswert zu, verwirft zu schlechte Qualität, speichert Quelle, Abrufdatum, Bildrate, Auflösung und Rechteinhaber, kennzeichnet Jugendkämpfe, und jedes Video samt Kopien lässt sich auf Anfrage vollständig löschen.
**Spec:** F Videokorpus und Training, gemeinsam mit Feature 14 und 15
- [x] Design it (spec): `/architect Videokorpus und Training`
- [ ] Build it: `/develop Videosuche und Zuordnung`
   - [ ] Tabellen, Crate `corpus` mit `yt-dlp`, Durchstich für einen Kampf von der Suche bis zum Analyselauf (AC-1, AC-5, AC-7, AC-8, AC-9, AC-10, AC-12)
   - [ ] Prüfliste für Claude, Präzisionsprüfung, Korpusworker mit Vorrang, Tempo, Pause und Speicherbudget (AC-5, AC-6, AC-9, AC-12, AC-13)
   - [ ] Events, Abendaufnahmen, Kanäle und einzelne Links (AC-2, AC-3, AC-4)
   - [ ] Nachprüfung nach dem ersten Lauf, Löschen der Korpusdateien, Ansicht 12.9 ohne Herkunft, Korpusexport (AC-11, AC-14 bis AC-18)
- [ ] Verify it: `/check verify Videosuche und Zuordnung`
- [ ] Test it: `/test Videosuche und Zuordnung`
Spec [0006a](../specs/0006-videokorpus-training/0006-videosuche.md)

### 13. Öffentliche Vergleichsdaten · in-progress
Veröffentlichte Schlagzahlen pro Runde, offizielle Punktzettel und Ergebnisse mit Runde und Zeit des Abbruchs sammeln und den Kämpfen zuordnen. Das sind unsere Messwerte für die Messlatten und zugleich schwache Markierungen fürs Training (basis: Konzept 9.3).
**Done when:** für jeden Kampf mit Video sind vorhandene Schlagzahlen pro Runde, Punktzettel je Richter und Zeitpunkt jedes Knockdowns und Abbruchs hinterlegt, jeweils mit Quelle, und fehlende Werte sind als fehlend markiert statt geschätzt.
**Spec:** C Kämpferdaten, gemeinsam mit Feature 8 und 11
- [x] Design it (spec): `/architect Kämpferdaten`
- [ ] Build it: `/develop Öffentliche Vergleichsdaten`
   - [ ] Vergleichstabellen und Felder im Feldregister (AC-1, AC-3, AC-4, AC-5)
   - [ ] Vergleichsdatei, Fehleinträge, Status je Art, Endpunkte und Ansicht 12.10 (AC-2, AC-6, AC-7, AC-9)
   - [ ] Kommission Nevada (AC-8)
   - [ ] Werte für alle Kämpfe mit Video sammeln oder ihr Fehlen festhalten; später Quoten (AC-5, AC-10)
- [ ] Verify it: `/check verify Öffentliche Vergleichsdaten`
- [ ] Test it: `/test Öffentliche Vergleichsdaten`
Spec [0003c](../specs/0003-kaempferdaten/0003-vergleichsdaten.md)
