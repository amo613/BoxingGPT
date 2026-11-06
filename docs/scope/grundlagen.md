# Bereich: Grundlagen

Das Fundament, auf dem jeder Durchstich steht: Technik, Regeln, Begriffe, Daten, ML Werkbank und Oberfläche. Übersicht in [index.md](index.md).

## Foundations

### 1. Stack und Architektur · in-progress
Festlegen, womit und wie wir bauen, und ein lauffähiges Grundgerüst aufsetzen. Die Sprachentscheidungen aus dem Konzept (Abschnitt 17) sind gesetzt und werden hier übernommen. Offen sind Speicher, Ablauf der Videoverarbeitung, Betrieb (lokal zuerst, Cloud für Lastspitzen) und Fehlerüberwachung (basis: Konzept 13 und 17, Grundlagen vor Features).
**Done when:** alle Technikentscheidungen stehen in einem Spec, das leere Projekt startet lokal und baut fehlerfrei, und Fehler aus allen Teilen werden zentral erfasst.
**Spec:** A Fundament, gemeinsam mit Feature 5, 6 und 7
- [x] Decide the stack (spec): `/architect Fundament`
- [ ] Scaffold from the decision: `/develop Stack und Architektur`
Spec [0001a](../specs/0001-fundament/0001-stack-architektur.md)

### 2. Coding Standards und Werkzeuge
Projektregeln und Werkzeuge (Formatierung, Prüfungen, Hooks vor jedem Commit, automatischer Bau) aus dem echten Grundgerüst ableiten, dann einrichten (basis: Werkzeuge nach dem Grundgerüst, damit nichts geraten wird).
**Done when:** die Projektregeln stehen in der zentralen Regeldatei, und Formatierung, Prüfungen und Hooks laufen sauber für alle Sprachen im Projekt.
- [ ] Capture conventions + tooling choices: `/audit`
- [ ] Install the tooling: `/develop tooling`

### 3. Kampftaxonomie und Regelwerke · in-progress
Festlegen, was wir im Ring erkennen und wie wir es nennen: Schlagarten, Hand, Ziel, Ergebnis (sauber getroffen, teilweise getroffen, geblockt, verfehlt, unklar), Wirkung (Wucht), Kampfereignisse. Dazu, wie Regelwerke beschrieben werden (Profi, Amateur, später Kickboxen, Muay Thai, MMA, Bare Knuckle). Kommt vor dem Datenmodell, weil das Datenmodell diese Begriffe speichert (basis: Konzept 6.1, eine Einteilung für alle Disziplinen).
**Done when:** jede Schlagart und jedes Ereignis hat eine eindeutige Definition mit Beispielen und Grenzfällen, Tritte, Knie und Ellbogen passen später ohne Umbau hinein, die Zählung lässt sich auf die öffentliche Einteilung (Jab und Power) zurückführen, und Profi und Amateurregeln sind als Regelwerk beschreibbar.
**Spec:** B Domäne und Datenmodell, gemeinsam mit Feature 4 und 21
- [x] Design it (spec): `/architect Domäne und Datenmodell`
- [ ] Build it: `/develop Kampftaxonomie und Regelwerke`
   - [ ] Referenzdaten mit Startdaten: Begriffe, Techniken, Regelwerke inklusive Rückfallregelwerke, Profi Gewichtsklassen (AC-2, AC-3, AC-4, AC-5)
   - [ ] Taxonomie Abfrage, Vertrag und Endpunkte (AC-1, AC-4, AC-5, AC-6)
- [ ] Verify it: `/check verify Kampftaxonomie und Regelwerke`
- [ ] Test it: `/test Kampftaxonomie und Regelwerke`
Spec [0002a](../specs/0002-domaene-datenmodell/0002-taxonomie-regelwerke.md)

### 4. Datenmodell · in-progress
Die Kerndaten für alles Weitere: Kämpfer, Kämpfe, Veranstaltungen, Regelwerke, Videos mit Herkunft, erkannte Ereignisse, Korrekturen, Ratings, Prognosen. Die Daten auf diesem Fundament sind am teuersten nachträglich zu ändern (basis: Konzept 6.2, ein falsches Datenmodell ist das Teuerste zum Umbauen).
**Done when:** derselbe Kämpfer aus mehreren Quellen landet ohne Dubletten, jedes erkannte Ereignis zeigt auf Video und Zeitpunkt, jede Angabe trägt ihre Quelle und Vertrauensstufe, und Korrekturen überschreiben nichts, sondern werden als neue Version gespeichert.
**Spec:** B Domäne und Datenmodell, gemeinsam mit Feature 3 und 21
- [x] Design it (spec): `/architect Domäne und Datenmodell`
- [ ] Build it: `/develop Datenmodell`
   - [ ] Herkunft und Stammdaten mit Feldregister, Auflöser und Suche (AC-1, AC-3, AC-4, AC-11, AC-12)
   - [ ] Events und Kämpfe mit Altersstatus und Dublettenschutz (AC-1, AC-6, AC-7, AC-8, AC-11)
   - [ ] Video, Läufe, Runden und Ereignisse mit Schreibwegen (AC-5, AC-10)
   - [ ] Zusammenführen, Konflikte lösen, Video löschen (AC-2, AC-4, AC-9)
- [ ] Verify it: `/check verify Datenmodell`
- [ ] Test it: `/test Datenmodell`
Spec [0002b](../specs/0002-domaene-datenmodell/0002-datenmodell.md)

### 5. ML Werkbank · in-progress
Die Umgebung, in der Modelle trainiert, gemessen, versioniert und für den Betrieb exportiert werden, zuerst lokal auf deinem Rechner und bei Bedarf in der Cloud. Trennt Training (wo Bibliotheken es erzwingen) vom Betrieb im Backend (basis: Konzept 13 und 14, lokal zuerst).
**Done when:** ein Modell lässt sich lokal trainieren, jedes Ergebnis ist mit Daten, Einstellungen und Messwerten nachvollziehbar gespeichert, und ein exportiertes Modell läuft im Backend außerhalb der Trainingsumgebung.
**Spec:** A Fundament, gemeinsam mit Feature 1, 6 und 7
- [x] Design it (spec): `/architect Fundament`
- [x] Build it: `/develop ML Werkbank`
   - [x] Umgebung, MLflow und DVC einrichten (AC-1, AC-2, AC-3, AC-8)
   - [x] Vertragstypen und Durchstich: Mini Modell trainieren, registrieren, exportieren, prüfen (AC-2, AC-4, AC-7)
   - [x] Veröffentlichen und im Rust Worker laden, Referenztest (AC-5, AC-6)
- [ ] Verify it: `/check verify ML Werkbank`
- [ ] Test it: `/test ML Werkbank`
Spec [0001b](../specs/0001-fundament/0001-ml-werkbank.md) · Code: `ml/`, `backend/crates/vision/src/models.rs`

### 6. Designsystem und Oberfläche · in-progress
Einheitliches Aussehen und Grundbausteine der Oberfläche, zuerst für interne Analyseseiten, von Anfang an auf Deutsch und Englisch. Kernbaustein ist ein Videoplayer mit Ereignismarken, weil fast jede Seite Zahlen mit Videostellen verbindet (basis: Konzept 3, jede Zahl ist nachvollziehbar).
**Done when:** Farben, Schrift, Abstände und Grundbausteine sind beschrieben und umgesetzt, alle Texte gibt es auf Deutsch und Englisch, Bedienung per Tastatur funktioniert, und der Videoplayer springt per Klick zu einem Ereignis.
**Spec:** A Fundament, gemeinsam mit Feature 1, 5 und 7
- [x] Design it (spec): `/architect Fundament`
- [ ] Build it: `/develop Designsystem und Oberfläche`
   - [ ] Tokens, Schriften, Breakpoints und Prüfregeln (AC-1), vor dem internen Zugang
   - [ ] Grundkomponenten mit allen Zuständen, Übersichtsseite, Barrierefreiheit (AC-2, AC-7, AC-8)
   - [ ] Übersetzung Englisch und Deutsch (AC-6)
   - [ ] Videoplayer mit Ereigniszeitleiste (AC-3)
   - [ ] Liveline und feste Diagramme (AC-4, AC-5)
- [ ] Verify it: `/check verify Designsystem und Oberfläche`
- [ ] Test it: `/test Designsystem und Oberfläche`
Spec [0001d](../specs/0001-fundament/0001-designsystem.md) · Gestaltung in [design.md](../design.md)
