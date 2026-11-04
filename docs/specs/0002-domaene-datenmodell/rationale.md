# 0002. Domäne und Datenmodell: Begründung

## Context

BoxingGPT verbindet drei Arten von Daten, die sich unterschiedlich verhalten:
- **Öffentliche Fakten** (Kämpfer, Ergebnisse, Punktzettel) kommen aus mehreren Quellen, die sich widersprechen und unterschiedlich vertrauenswürdig sind. Der erste Datensatz (Deutschland, 28.10.2026) stammt aus einer einzigen Quelle, hat kein Geburtsdatum und Rohtext in vielen Feldern (Konzept 9.4a). Weitere Quellen (Verbände, Veranstalter, Kämpfer selbst) sind geplant.
- **Erkannte Ereignisse** kommen vom Modell, sind unsicher und werden mit jedem besseren Modell neu erzeugt.
- **Handarbeit** (Korrekturen, Klärungen) ist teuer und darf nie verloren gehen.

Dazu kommen harte Regeln: Auf Kämpfe mit Minderjährigen darf auf unserer Plattform nie gewettet werden (seit 29.10.2026 gilt die Regel nur für unsere eigenen Märkte, siehe Spec 0003), Videos müssen auf Anfrage vollständig gelöscht werden können, und jede Zahl, auf die später Wetten beruhen, muss nachvollziehbar sein. Regelwerke unterscheiden sich je Verband und Altersklasse und ändern sich (World Boxing 2024). Ohne festes Kernmodell würde jedes spätere Spec diese Fragen neu und anders beantworten.

## Options considered

### Option 1: Angaben mit Herkunft, unveränderliche Ereignisse, Korrekturschicht (gewählt)

Öffentliche Fakten als `claim` je Quelle mit aufgelöstem Wert in den Stammtabellen; Ereignisse je Analyselauf unveränderlich; Korrekturen als eigene Schicht; Statistik beim Lesen.

**Pros**: nichts geht verloren; jede Zahl erklärbar; neue Läufe übernehmen Handarbeit; Livebetrieb nutzt dieselbe Struktur.
**Cons**: mehr Tabellen; Auflöser und Übertragungslogik sind zusätzlicher Code.

### Option 2: Einfache Tabellen mit Verlaufstabelle

Ein Wert je Feld, Änderungen überschreiben, eine Verlaufstabelle merkt sich alte Werte.

**Pros**: am wenigsten Code, vertraute Struktur.
**Cons**: Quellen widersprechen sich still (der letzte Import gewinnt); Korrekturen gehen bei einem neuen Analyselauf verloren oder blockieren ihn; Herkunft einzelner Werte ist nicht abfragbar.

### Option 3: Vollständiges Event Sourcing für alles

Jede Änderung an jedem Objekt ist ein Ereignis, Zustände werden daraus berechnet.

**Pros**: lückenlose Geschichte aller Daten.
**Cons**: großer Aufwand für Stammdaten, die selten wechseln; Abfragen und Migrationen werden schwer; für eine Person mit KI unnötig komplex.

## Rationale

Option 1 trifft genau die drei Kräfte aus dem Kontext und nicht mehr: Angaben mit Herkunft lösen das Mehrquellenproblem, unveränderliche Ereignisse mit Korrekturschicht lösen das Modellneulauf und Handarbeitsproblem, und berechnete Statistik löst die Nachvollziehbarkeit. Event Sourcing (Option 3) würde dasselbe für Ereignisse leisten, aber auch Stammdaten in dieses Muster zwingen, ohne dass es dort einen Nutzen gibt. Option 2 scheitert am ersten Widerspruch zwischen zwei Quellen.

Statistik wird nicht gespeichert, weil pro Kampf nur einige tausend Ereignisse anfallen und eine gespeicherte Zahl nach jeder Korrektur veralten könnte. Gespeicherte Karrierekennzahlen kommen erst, wenn Spec E einen gemessenen Bedarf zeigt. Regelwerke sind Daten statt Code, weil sie sich je Verband unterscheiden und ändern; alte Kämpfe behalten ihre Version. Der Altersstatus wird beim Lesen aus Regelwerk und belegtem Geburtsdatum berechnet, damit eine neue Angabe sofort wirkt und es keinen veralteten gespeicherten Status gibt.

Die Toleranzen für die Übertragung von Korrekturen (0,3 s bei Schlägen, 2 s sonst) folgen aus der Taktung: bei hoher Schlagdichte liegen Schläge eines Kämpfers selten näher als etwa 0,2 bis 0,3 s beieinander; größere Toleranzen würden Fehlzuordnungen erzeugen, kleinere bei leicht verschobenen Zeiten neuer Modelle zu viele Prüffälle.

## Evidence

**Regelwerke** (Webprüfung am 29.10.2026):
- Geprüft (ABC Unified Rules, Profiboxen USA): 10 Punkte System, drei Punktrichter, Pflicht Anzählen bis acht nach einem Niederschlag, ausdrücklich keine Drei Knockdown Regel, Runden zu drei Minuten mit einer Minute Pause. Keine eigene Angabe zur Rundenlänge bei Frauen.
- Nicht lesbar und daher ungeprüft: World Boxing Wettkampfregeln (Stand Februar und November 2024), DBV Wettkampfbestimmungen und Ausschreibungen. Laut Suchtreffern: Elite und U19 3 mal 3 Minuten, U17 3 mal 2 Minuten, U15 3 mal 1,5 Minuten, kein 10 zu 10 im Amateurbereich, fünf Punktrichter (widersprüchlich zwischen Fassungen), bei manchen Amateurturnieren Frauen 3 mal 2 Minuten.
- Deshalb: Regelwerkswerte als Standards mit Prüfstatus; jeder Kampf speichert seine geplanten Werte selbst.

**CompuBox Einteilung**: laut Suchtreffern zählt CompuBox jeden Schlag, der kein Jab ist, als Power Punch (Aussage von Mitinhaber Bob Canobbio); auf einer abgerufenen Seite nicht bestätigt.

**Gegenprüfung durch ein zweites Modell** (29.10.2026, nur lesend, inklusive Auswertung der Deutschlanddatei): 35 Hinweise, alle übernommen, teils angepasst. Die wichtigsten:
- Ein lückenloser Änderungszähler je Kampf (`change_seq`) statt einer Nummer, die jeder Lauf verbraucht; `bout_event.seq` zählt nur im Lauf.
- Zusammengesetzte Angaben (Ergebnis, Punktzettel eines Richters) als ein Objekt am Kampf statt einzelner Felder an Kindzeilen, damit keine Mischung aus zwei Quellen entsteht; Beziehungen (Titel, Offizielle, Aliase) als Zeilen mit Quelle.
- Altersklasse `unknown` und Rückfallregelwerke, damit ein Import nie durch Raten `elite` vergibt; jeder Hinweis auf unter 18 sperrt.
- Feldregister für Angaben; eine leere Angabe verdrängt keinen Wert; Bilanz als eigene Angabe.
- Wechsel von Lauf oder Hauptvideo und Übertragung der Korrekturen in einer Transaktion; Übertragung über Videos hinweg per Runde und Rundenzeit; Live Lauf wird beim Start aktuell.
- Konflikt bei Korrekturen nur noch am selben Ereignis oder nach einem Wechsel, nicht mehr für den ganzen Kampf.
- Methodencodes der Quelle vollständig abgebildet (`td`, `rsc` Varianten, `unknown`, `VS`), Dublettenschutz für gespiegelte Kämpfe, Schreibwege für Videos und Läufe, Fremdschlüsselregeln, Indizes, Seitenregel, feste Kennzahlencodes, Begriffstabelle mit Versionen.

## References

**Project sources**
- [Konzept](../../concept/boxinggpt-konzept.md), Abschnitte 5.9, 6, 7, 9.4, 9.4a, 12
- [Spec 0001 Fundament](../0001-fundament/index.md): Tabellen `app_user`, `job`, `media_asset`, Zeitbasis, Verträge
- [Scope](../../scope/index.md), Spec B mit den Features 3, 4 und 21
- Kämpferdatei Deutschland (`boxrec_germany_FINAL.json`, 28.10.2026)
- [Boxen: Markt und Machbarkeit](../../research/boxing-landscape.md), Abschnitt 3 (Regelunterschiede)

**Practices and standards**
- Nur anhängbare Daten für Herkunft und Prüfpfad
- Abgeleitete Werte beim Lesen berechnen statt speichern
- Optimistische Sperre über eine Versionsnummer
- Versionierte Referenzdaten statt fest programmierter Regeln
- 10 Punkte System (Ten Point Must)

**Links** (in der Webprüfung abgerufen)
- [ABC Unified Rules of Boxing](https://www.abcboxing.com/?p=1676)

Nicht bestätigt und daher nicht verlinkt: World Boxing Wettkampfregeln 2024, DBV Wettkampfbestimmungen und Ausschreibungen U15 bis U19, CompuBox Definition von Power Punches, Regelwerk des Bund Deutscher Berufsboxer.
