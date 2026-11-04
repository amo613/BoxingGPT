# 0003. Kämpferdaten: Begründung

## Context

BoxingGPT braucht für Ratings, Prognosen, Profile und kommende Kämpfe vollständige Kampfhistorien, nicht nur die eigener Kämpfer, sondern auch die ihrer Gegner und deren Gegner. Der erste Datensatz (Deutschland, 28.10.2026) stammt aus einer einzigen Datenbank, enthält Rohtext statt fester Werte, kein Geburtsdatum, keine Ecken und für 2.800 Gegner nur Name und Kennung. 37 Kämpfer sind laut Altersangabe unter 18.

Öffentliche Boxdaten liegen verstreut: eine große private Datenbank ohne Programmschnittstelle, eine freie Wissensdatenbank mit Verknüpfungen, Verbände mit HTML Seiten und PDF Ergebnisbüchern, Kommissionen mit PDF Ergebnissen samt Punktrichtern, Quotenanbieter mit kostenpflichtigen Schnittstellen und Berichte mit veröffentlichten Schlagzahlen. Jede Quelle hat ein eigenes Format, eigene Kennungen, eigene Lücken und eigene Nutzungsbedingungen; dieselbe Person erscheint in mehreren unter abweichender Schreibweise.

Der Projektinhaber will alle erreichbaren Daten automatisch sammeln, auch von BoxRec, und trägt das rechtliche Risiko selbst. Die Herkunft soll intern vollständig nachvollziehbar sein, aber nach außen nie sichtbar werden. Die Prüfliste arbeitet Claude ab, nicht der Projektinhaber. Jugendkämpfe sind für alles erlaubt außer für Wetten auf der eigenen Plattform.

Ohne festes Modell für Sammeln und Abgleichen würde jede Quelle eigenen Code mit eigenen Regeln bekommen, Dubletten würden Bilanzen und Ratings verfälschen, und ein besserer Leser müsste alles neu abrufen.

## Options considered

### Option 1: Anschlüsse je Quelle in ein gemeinsames Herkunftsmodell, eigener Abruf, regelbasierter Abgleich (gewählt)

Jede Quelle ist ein Anschluss mit Leser und Abbildung; alle schreiben Angaben über Spec 0002, speichern Rohstände und teilen eine Warteliste. Abgleich nach festen Regeln, Unsicheres in die Prüfliste.

**Pros**: eine Logik für alle Quellen; Widersprüche sichtbar; neu auswerten ohne neuen Abruf; jeder Vorschlag erklärbar.
**Cons**: eigener Abruf ist Rechtsrisiko und Pflegeaufwand bei Seitenänderungen; feste Regeln finden weniger Treffer als ein gutes lernendes Verfahren.

### Option 2: Nur Dateien einspielen, das Sammeln bleibt außerhalb

BoxingGPT liest nur Dateien; das Abrufen erledigen eigene Werkzeuge des Projektinhabers.

**Pros**: kein Abrufcode im Backend, rechtlich sauberer Schnitt, einfacher Betrieb.
**Cons**: kommende Kämpfe veralten, Gegnerhistorien hängen an Handarbeit, Auffrischen passiert nicht von selbst; widerspricht dem Wunsch, dass BoxingGPT alles selbst holt.

### Option 3: Einen Datenanbieter lizenzieren statt zu sammeln

Eine Lizenz bei einem großen Anbieter (etwa BoxRec oder einem Sportdatenhändler) ersetzt die eigenen Anschlüsse.

**Pros**: eine saubere Rechtsgrundlage, ein Format, weniger Code.
**Cons**: laufende Kosten, Abhängigkeit von einem Anbieter, Amateurdaten und Vergleichswerte fehlen trotzdem; Preise und Bedingungen unbekannt. Bleibt als spätere Ergänzung möglich, weil eine lizenzierte Quelle einfach ein weiterer Anschluss wäre.

### Option 4: Lernender Abgleich von Anfang an

Ein trainiertes Verfahren (etwa probabilistisch nach Fellegi und Sunter oder ein kleines Modell) entscheidet über Zusammenführungen.

**Pros**: findet mehr echte Treffer bei schlechten Daten.
**Cons**: braucht markierte Paare, die es noch nicht gibt; Entscheidungen schwerer zu begründen; bringt Python in den Datenpfad.

## Rationale

Option 1 folgt direkt aus den Kräften im Kontext: Die Vielfalt der Quellen verlangt eine gemeinsame Abbildung statt Einzelcode, die Widersprüche verlangen das Herkunftsmodell aus Spec 0002, und der Wunsch nach automatischem Sammeln schließt Option 2 aus. Der eigene BoxRec Abruf folgt der Entscheidung des Projektinhabers; das Spec begrenzt das Risiko technisch (langsames Tempo, Tagesgrenze, harte Pause bei jeder Sperre, kein Umgehen von Schutzmaßnahmen) und hält es als bewusste Folge fest. Option 3 bleibt offen, weil jede lizenzierte Quelle als weiterer Anschluss dazukommen kann.

Feste Abgleichsregeln statt Option 4, weil am Anfang die Genauigkeit wichtiger ist als die Trefferquote: Eine falsche Zusammenführung verfälscht Bilanzen und Ratings und ist teuer zu entdecken, ein verpasster Treffer landet nur in der Prüfliste. Die von Claude entschiedenen Paare sind später genau die markierten Daten, die Option 4 braucht.

Die Rohstände je Datensatz statt ganzer Dateien halten beides möglich: neu auswerten mit besserem Leser und eine einzelne Person später gezielt entfernen. Die Herkunft nur über Befehle zu zeigen, setzt die Entscheidung „Quellen nur intern“ an einer einzigen Stelle durch (der HTTP Schicht), statt jede Ansicht einzeln zu prüfen.

Die Aufstellung mit Kämpfern statt Ecken (Änderung an Spec 0002) ist nötig, weil keine der ersten Quellen Ecken kennt. Ohne sie würde eine spätere Quelle mit echten Ecken den Sieg dem falschen Kämpfer zuschreiben, weil das Ergebnis der ersten Quelle relativ zu ihrer zufälligen Ecke gespeichert wäre.

## Evidence

**Befund der Deutschlanddatei** (Auswertung am 29.10.2026)
- 1.287 Profileinträge (493 Profi, 794 Amateur), davon 1.274 Personen; 13 stehen in beiden Listen mit derselben Kennung.
- 5.538 Kampfeinträge; 511 davon sind Spiegelungen (derselbe Kampf aus Sicht beider Kämpfer); 5.004 eindeutige Kämpfe mit Gegner; 23 Einträge ohne Gegner (22 angesetzt, einer mit Ergebnis).
- 3.627 verschiedene Gegner, davon 2.800 ohne eigenes Profil; zusammen 4.074 Kämpfer.
- Altersangabe bei 162 Profis und 133 Amateuren; 37 davon unter 18 (jüngster 13).
- Ergebniscodes Profi: `W-TKO`, `W-UD`, `W-KO`, `W-RTD`, `W-PTS`, `W-MD`, `W-SD`, `W-DQ`, `W-TD`, `W-TD-S`, `D-MD`, `D-SD`, `D-PTS`, `D-UD`, `NC-NC`, `VS`, `?` und die `L` Gegenstücke; Amateur zusätzlich `RSC`, `RSCI`, `RSCH`, `RSCOS`, `RET`, `WO`.
- Rundenformen: `4/4`, `?/3`, `3/3x2`, `3/3x90s`, `3/5x2`, `4/3` (widersprüchlich).
- Feld `event` bei Profikämpfen: meist Titel („vacant BDB German Middle“, „WBO World Cruiser (supervisor: …)“), Senderhinweise („view on DAZN“), „scheduled bouts subject to change“. Bei Amateuren Turniernamen mit Altersklasse („Brandenburg Youth Cup“, „German U23 Championships“, „2022 IBA World Youth Championships“).
- Ort ohne Land bei Auslandskämpfen („Sofia, Sofia Hall“); deutsche Orte beginnen mit dem Bundesland.
- Amateurgewichte entsprechen den Klassengrenzen (154¼ lb = 70 kg), Profigewichte dem Wiegen.

**Quellenüberblick** (Webprüfung am 29.10.2026; „geöffnet“ heißt, die Seite wurde gelesen)
| Quelle | Inhalt | Zugang | Bedingungen |
|---|---|---|---|
| Wikidata | Verknüpfung zu BoxRec (P1967), allgemeine Personendaten | SPARQL | Daten CC0; User Agent Pflicht, bei 429 pausieren (geöffnet) |
| BoxRec | Profile, Kämpfe, Events, kommende Kämpfe | nur HTML | Bedingungen nicht lesbar (403); laut einer Zweitquelle seit 2018 Verbot automatischen Auslesens |
| World Boxing | Ergebnisse, Regeln, Gewichtsklassen | Web, PDF | nicht geprüft |
| IBA | Ergebnisse, Kalender | HTML, PDF | nicht geprüft |
| DBV | Ergebnislisten je Turnier, U15 bis U23 und Elite | HTML | nur Urheberhinweis (geöffnet) |
| Olympedia | olympische Kämpfe, Richterrollen | HTML | nur Urheberhinweis (geöffnet) |
| Kommission Nevada | Ergebnis PDFs 2000 bis 2026 mit Punktrichtern und Summen, geschwärzt | PDF | öffentliche Unterlagen (geöffnet) |
| Kommission Texas | Ergebnis PDFs, schwer lesbar | PDF | öffentliche Unterlagen (nicht geöffnet) |
| EBU | Ranglisten, Titelkämpfe, angesetzte Kämpfe | HTML, PDF | nur Urheberhinweis (geöffnet) |
| Tapology | Events, Ergebnisse | HTML | Bedingungen nicht lesbar |
| Wikipedia | Kampftabellen bekannter Profis | API | CC BY-SA 4.0 (geöffnet) |
| CompuBox | Schlagzahlen je Kampf | nur über Berichte | kommerziell, keine offene Lizenz |
| The Odds API | Boxquoten, ältere nur bezahlt (ab Mai 2023) | REST | kommerzielle Bedingungen (geöffnet) |

Nicht gefunden: eine offene Quelle für Schlagzahlen je Runde und für Niederschläge mit Uhrzeit. Nicht geprüft: EUBC, USA Boxing, Kalifornien, Fight Fax, BoxStat, BDB (Seite nicht erreichbar).

**World Boxing Gewichtsklassen ab 2025** (laut Ausschreibungen): Männer 50 bis 90 und über 90 kg in zehn Klassen, Frauen 48 bis 80 und über 80 kg in zehn Klassen; die Regeln vom November 2024 nennen bei Frauen über 81 kg, daher beim Bau prüfen.

**Gegenprüfung durch ein zweites Modell** (29.10.2026, nur lesend, mit Auswertung der Deutschlanddatei): 35 Hinweise; die Zahlen aus AC-1 stimmen mit der Datei. 33 übernommen, zwei angepasst. Die wichtigsten:
- Altersmarken stehen in der Datei meist mit Bindestrich (`U-19` 310 mal, `U-17` 256, `U-18` 68); die Wortliste erkennt jetzt beide Formen, `U18` zählt als `u19`.
- Ecken ohne Eckenwissen sind willkürlich; sobald ein Analyselauf oder eine Korrektur existiert, tauschen sie nur noch über einen gelösten Widerspruch. Eine Aufstellung mit unbekanntem Gegner wird ergänzt statt widersprochen.
- Volle Verbandsnamen („Global Boxing Council“, „Universal Boxing Federation“) und freie Texte im Feld `event`; Namenstabelle, ganze Wörter, Notizen nur intern.
- Sperre je Quelle statt je Anschluss, `INSERT … ON CONFLICT` mit einer Wiederholung, Sperrreihenfolge nach `id`; `last_progress_at` und `api data unlock`.
- Zurückziehen eines fehlerhaften Laufs (`claim.retracted_at`, `api data revert-run`).
- Schlüssel für `bout_note`, Personen aus Ringrichternamen ausdrücklich erlaubt, Ortsregeln für Berlin, Hamburg und Bremen, Status `both` aus den Rohdatensätzen, leere Werte schreiben keine Angabe, Vergleich je Rohdatensatz (`source_ref`), Vertragstest gegen Quellen in Antworten.
- Angepasst: Die Datei enthält keine Amateure ohne Geschlecht mit Kämpfen (der Hinweis nahm das an); die Regel für unbekanntes Geschlecht gilt trotzdem für spätere Quellen. Verschwundene angesetzte Kämpfe bleiben gespeichert (deine Entscheidung), zählen aber nicht mehr als kommend. Alle Anschlüsse bleiben im Plan, der Abgleich über Namen kommt aber erst mit der ersten Quelle ohne gemeinsame Kennung.

## References

**Project sources**
- [Konzept](../../concept/boxinggpt-konzept.md), Abschnitte 8.6, 9.3, 9.4, 9.4a, 17
- [Spec 0002 Domäne und Datenmodell](../0002-domaene-datenmodell/index.md): Angaben, Feldregister, Auflöser, Zusammenführen, Altersstatus
- [Spec 0001 Fundament](../0001-fundament/index.md): Crates, Warteschlange `job`, Konfiguration
- [Scope](../../scope/index.md), Spec C mit den Features 8, 11 und 13
- Kämpferdatei Deutschland (`boxrec_germany_FINAL.json`, 28.10.2026)
- Installierte Skills: `rust-http-client`, `rust-concurrency`, `rust-cli`, `wikidata-search`, `postgres`, `sqlx`

**Practices and standards**
- Nur anhängbare Angaben mit Herkunft (aus Spec 0002)
- Rohdaten getrennt von ausgewerteten Daten aufbewahren, damit ein neuer Leser alles neu auswerten kann
- Höfliches Abrufen: festes Tempo, `Retry-After` beachten, Pause bei Sperre, ehrlicher User Agent
- Regelbasierter Abgleich mit Ausschlussregeln vor dem probabilistischen Abgleich (Fellegi und Sunter)
- Genauigkeit vor Trefferquote beim Zusammenführen von Datensätzen

**Links** (in der Webprüfung geöffnet)
- [Wikidata Eigenschaft P1967, BoxRec boxer ID](https://www.wikidata.org/wiki/Property:P1967)
- [Wikidata Data access (Lizenz und User Agent)](https://www.wikidata.org/wiki/Wikidata:Data_access)
- [Wikidata SPARQL query service, query limits](https://www.wikidata.org/wiki/Wikidata:SPARQL_query_service/query_limits)
- [World Boxing](https://worldboxing.org/)
- [IBA](https://www.iba.sport/)
- [Deutscher Boxsport Verband](https://www.boxverband.de/)
- [Olympedia](https://www.olympedia.org/)
- [Nevada State Athletic Commission](https://boxing.nv.gov/)
- [European Boxing Union](https://www.boxebu.com/)
- [The Odds API, Boxen](https://the-odds-api.com/sports/boxing-odds.html)
- [Wikipedia Lizenztext CC BY-SA 4.0](https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License)

Nicht bestätigt und daher nicht verlinkt: BoxRec Nutzungsbedingungen, Tapology Bedingungen, Kommission Texas, EUBC, USA Boxing, Fight Fax, BoxStat, CompuBox Lizenz, BDB.
