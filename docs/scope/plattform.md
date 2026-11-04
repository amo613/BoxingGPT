# Bereich: Plattform

Zugang, Konten, öffentliche Seiten, Streaming für Zuschauer, Wettanbindung und Erlöse. Übersicht in [index.md](index.md).

## Slice 1: Durchstich

### 7. Interner Zugang · in-progress
Echte Anmeldung nur für dich und dein Team, damit interne Daten und Videos von Anfang an geschützt sind (basis: Entscheidung vom 28.10.2026, erste Version nur intern).
**Done when:** nur eingeladene Teammitglieder kommen hinein, alle internen Seiten und Videos sind ohne Anmeldung unerreichbar, und Abmelden und Sitzungsende funktionieren.
**Spec:** A Fundament, gemeinsam mit Feature 1, 5 und 6
- [x] Design it (spec): `/architect Fundament`
- [ ] Build it: `/develop Interner Zugang`
   - [ ] Clerk Einstellungen, Anmelde, Einladungs und Kontoseiten im Designsystem (AC-1, AC-2, AC-3, AC-6, AC-9)
   - [ ] Tokenprüfung, Nutzertabelle, Rollen und Adminbereich (AC-1, AC-4, AC-5, AC-7)
   - [ ] Signierte Medienauslieferung mit Teilabrufen (AC-8)
- [ ] Verify it: `/check verify Interner Zugang`
- [ ] Test it: `/test Interner Zugang`
Spec [0001c](../specs/0001-fundament/0001-interner-zugang.md)

## Slice 8: Plattform

### 33. Konten und Rollen · in-progress · GA
Konten für Veranstalter, Kämpfer und Fans mit passenden Rechten. Kämpfer können ihr Profil nach Prüfung übernehmen (basis: Konzept 11, GA wegen Konten und persönlicher Daten).
**Done when:** jede Rolle sieht und darf nur, was ihr zusteht, und ein Kämpfer kann sein Profil nach einer Prüfung übernehmen.
**Spec:** I Plattform, gemeinsam mit Feature 34, 35, 36 und 38
- [x] Design it (spec): `/architect Plattform`
- [ ] Build it: `/develop Konten und Rollen`
   - [ ] Öffentliche Anmeldung, Rechteprüfung für alle Routen, Rollen (AC-1, AC-2, AC-8)
   - [ ] Ansprüche per Nachweis, Code und Einladung, Zusammenführen (AC-3 bis AC-6)
   - [ ] Eigene Angaben, Porträt, Suche, Konto löschen, Ansicht 12.26 (AC-7, AC-9, AC-10)
- [ ] Verify it: `/check verify Konten und Rollen`
- [ ] Test it: `/test Konten und Rollen`
- [ ] Review it (fresh model): `/check review Konten und Rollen`
- [ ] Document it: `/document Konten und Rollen`
Spec [0009a](../specs/0009-plattform/0009-konten-rollen.md)

### 34. Rechtliches, Datenschutz und Altersgrenze · in-progress · GA
Datenschutz, Einwilligungen (auch der Kämpfer zu Videoaufnahmen), Nutzungsbedingungen, Cookie Hinweis, Löschanfragen und die Ü18 Regel: Auf Kämpfe mit Minderjährigen wird auf unserer Plattform nie gewettet; öffentlich erscheinen sie wie alle anderen, dafür braucht es eine Datenschutzprüfung. Kommt vor allen öffentlichen Seiten (basis: Konzept 12.3, Entscheidungen vom 28.10.2026 und 29.10.2026).
**Done when:** Datenschutz und Nutzungsbedingungen sind auf Deutsch und Englisch erreichbar, Einwilligungen werden gespeichert, Löschanfragen lassen sich vollständig erfüllen, Kämpfe mit Minderjährigen haben nie Märkte, und die öffentliche Anzeige von Jugendkämpfen ist datenschutzrechtlich geprüft.
**Spec:** I Plattform, gemeinsam mit Feature 33, 35, 36 und 38
- [x] Design it (spec): `/architect Plattform`
- [ ] Build it: `/develop Rechtliches, Datenschutz und Altersgrenze`
   - [ ] Rechtsseiten mit Version, Zustimmung nach der Anmeldung (AC-1, AC-2)
   - [ ] Hinweis zur Zählung mit Cookie (AC-3)
   - [ ] Aufnahmezustimmung bei Livesitzungen, Tests zu Jugend und Löschen (AC-4, AC-5, AC-6)
- [ ] Verify it: `/check verify Rechtliches, Datenschutz und Altersgrenze`
- [ ] Test it: `/test Rechtliches, Datenschutz und Altersgrenze`
- [ ] Review it (fresh model): `/check review Rechtliches, Datenschutz und Altersgrenze`
- [ ] Document it: `/document Rechtliches, Datenschutz und Altersgrenze`
Spec [0009b](../specs/0009-plattform/0009-rechtliches.md)

### 35. Öffentliche Kämpferprofile · in-progress
Öffentliche Profile wie bei bekannten Boxdatenbanken, aber mit echten Leistungsdaten, gut auffindbar in Suchmaschinen, auf Deutsch und Englisch (basis: Konzept 11, Ziel Z4).
**Done when:** jedes öffentliche Profil zeigt Bilanz, Rating, Statistiken, beste und schlechteste Runden und kommende Kämpfe, und die Seiten haben Metadaten, Vorschaubilder und eine Sitemap für Suchmaschinen.
**Spec:** I Plattform, gemeinsam mit Feature 33, 34, 36 und 38
- [x] Design it (spec): `/architect Plattform`
- [ ] Build it: `/develop Öffentliche Kämpferprofile`
   - [ ] Öffentliche API mit Antworttypen, Slug und Umleitungen (AC-2, AC-6)
   - [ ] Profilseite mit Zwischenspeicher und Neuaufbau, Clips (AC-1, AC-3, AC-5, AC-7)
   - [ ] Metadaten, Vorschaubild, strukturierte Daten, Sitemap (AC-4)
- [ ] Verify it: `/check verify Öffentliche Kämpferprofile`
- [ ] Test it: `/test Öffentliche Kämpferprofile`
Spec [0009c](../specs/0009-plattform/0009-kaempferprofile.md)

### 36. Events und kommende Kämpfe · in-progress
Veranstalter und Kämpfer tragen Events und Kampfansetzungen ein, Angaben werden nach Vertrauensstufe geprüft, öffentliche Quellen klären Widersprüche (basis: Konzept 9.4, Entscheidung vom 26.10.2026).
**Done when:** ein Veranstalter kann ein Event mit Kampfkarte anlegen, Kämpfer können Ansetzungen melden, und widersprüchliche Angaben werden markiert und gegen öffentliche Quellen geprüft.
**Spec:** I Plattform, gemeinsam mit Feature 33, 34, 35 und 38
- [x] Design it (spec): `/architect Plattform`
- [ ] Build it: `/develop Events und kommende Kämpfe`
   - [ ] Events und Karten der Veranstalter mit Suche und Dublettenschutz, Ergebnisse (AC-1, AC-2, AC-5)
   - [ ] Teilnahmeanfragen mit Link und Clerk Einladung, eigene Ansetzungen (AC-3, AC-4)
   - [ ] Eventseite, Kalender, Live now (AC-6, AC-7, AC-8)
- [ ] Verify it: `/check verify Events und kommende Kämpfe`
- [ ] Test it: `/test Events und kommende Kämpfe`
Spec [0009d](../specs/0009-plattform/0009-events.md)

### 37. Zuschauerstreaming und Bezahlung · in-progress · GA
Zuschauer schauen Events live, gratis oder gegen Gebühr, mit Livestatistik neben dem Bild (basis: Ziel Z5, GA wegen Zahlungen).
**Done when:** ein Veranstalter legt einen Preis fest oder stellt das Event gratis, Zuschauer bezahlen und schauen, und die Livestatistik läuft neben dem Bild.
**Spec:** J Geld und Wetten, gemeinsam mit Feature 39, 40, 41 und 42
- [x] Design it (spec): `/architect Geld und Wetten`
- [ ] Build it: `/develop Zuschauerstreaming und Bezahlung`
   - [ ] Angebot des Veranstalters, Stripe Checkout und Webhook mit Nettobetrag (AC-1, AC-2)
   - [ ] Signierte Wiedergabe live und als Aufzeichnung, Streamseite mit Livestatistik (AC-3, AC-4, AC-5, AC-7)
   - [ ] Erstattung und Rückbuchung (AC-6)
- [ ] Verify it: `/check verify Zuschauerstreaming und Bezahlung`
- [ ] Test it: `/test Zuschauerstreaming und Bezahlung`
- [ ] Review it (fresh model): `/check review Zuschauerstreaming und Bezahlung`
- [ ] Document it: `/document Zuschauerstreaming und Bezahlung`
Spec [0010a](../specs/0010-geld-wetten/0010-streaming-bezahlung.md)

### 38. Produktkennzahlen · in-progress
Messen, wie die Plattform genutzt wird (Anmeldungen, Zuschauer, Wiederkehr), getrennt von der Fehlerüberwachung und nur mit Einwilligung (basis: Kennzahlen von Anfang an mitplanen).
**Done when:** die wichtigsten Nutzungszahlen sind in einer Übersicht sichtbar und werden nur mit Einwilligung erfasst.
**Spec:** I Plattform, gemeinsam mit Feature 33, 34, 35 und 36
- [x] Design it (spec): `/architect Plattform`
- [ ] Build it: `/develop Produktkennzahlen`
   - [ ] Zählung mit Zustimmung, fester Liste und Routenvorlagen (AC-1, AC-2, AC-5)
   - [ ] Übersicht 12.28 und Löschen nach 13 Monaten (AC-3, AC-4)
- [ ] Verify it: `/check verify Produktkennzahlen`
- [ ] Test it: `/test Produktkennzahlen`
Spec [0009e](../specs/0009-plattform/0009-kennzahlen.md)

## Slice 9: Wettanbindung

### 39. Datenfeed für Wettpartner · in-progress · GA
Ein Livefeed mit fairen Wahrscheinlichkeiten, Marktstatus und Ereignissen für den lizenzierten Wettanbieter, jede Nachricht mit fortlaufender Nummer (basis: Konzept 12.1, GA wegen Wetten).
**Done when:** der Partner bekommt jede Änderung in unter 200 Millisekunden, eine Sperre kommt immer vor der nächsten Quote an, Lücken in der Nummernfolge werden erkannt, und abgerechnet wird nur auf das offizielle Ergebnis.
**Spec:** J Geld und Wetten, gemeinsam mit Feature 37, 40, 41 und 42
- [x] Design it (spec): `/architect Geld und Wetten`
- [ ] Build it: `/develop Datenfeed für Wettpartner`
   - [ ] Ausgangsspeicher mit `feed_seq` an allen Schreibwegen, offizielles Ergebnis (AC-2, AC-5, AC-7)
   - [ ] WebSocket mit Abo, Reihenfolge, Herzschlag, Stand und Nachholen (AC-1, AC-3, AC-4)
   - [ ] Partnerkonsole 12.29 mit Schlüsseln und Testkanal (AC-6)
- [ ] Verify it: `/check verify Datenfeed für Wettpartner`
- [ ] Test it: `/test Datenfeed für Wettpartner`
- [ ] Review it (fresh model): `/check review Datenfeed für Wettpartner`
- [ ] Document it: `/document Datenfeed für Wettpartner`
Spec [0010b](../specs/0010-geld-wetten/0010-datenfeed.md)

### 40. Integritätsmonitor · in-progress · GA
Auffällige Kampfverläufe und Muster erkennen (etwa plötzlicher Leistungseinbruch vor einem Abbruch) und mit Wettbewegungen abgleichen. Auch als eigenes Angebot für Wettpartner (basis: Konzept 12.2).
**Done when:** auffällige Kämpfe werden automatisch markiert und mit Belegstellen im Video gemeldet.
**Spec:** J Geld und Wetten, gemeinsam mit Feature 37, 39, 41 und 42
- [x] Design it (spec): `/architect Geld und Wetten`
- [ ] Build it: `/develop Integritätsmonitor`
   - [ ] Meldung der Einsätze, drei Regeln mit Belegen und Neuprüfung (AC-1 bis AC-4, AC-7)
   - [ ] Ansicht 12.30 und Meldung an Partner (AC-5, AC-6)
- [ ] Verify it: `/check verify Integritätsmonitor`
- [ ] Test it: `/test Integritätsmonitor`
- [ ] Review it (fresh model): `/check review Integritätsmonitor`
- [ ] Document it: `/document Integritätsmonitor`
Spec [0010c](../specs/0010-geld-wetten/0010-integritaet.md)

### 41. Erlösaufteilung · in-progress · GA
Einnahmen aus Streaming, Daten und Gebühren automatisch zwischen Plattform, Veranstaltern und Kämpfern aufteilen, mit variablem Anteil je nach Volumen (basis: Konzept 2 und 17, Entscheidung vom 28.10.2026).
**Done when:** für jedes Event ist die Aufteilung nachvollziehbar berechnet und für alle Beteiligten einsehbar.
**Spec:** J Geld und Wetten, gemeinsam mit Feature 37, 39, 40 und 42
- [x] Design it (spec): `/architect Geld und Wetten`
- [ ] Build it: `/develop Erlösaufteilung`
   - [ ] Buchungen aus Stripe, Gebühren und Datenlizenz (AC-1)
   - [ ] Regeln, Wahl des Veranstalters, Aufteilung und Differenzzeilen (AC-2 bis AC-5)
   - [ ] Auszahlungskonten, Freigabe, sichere Überweisung, Ansicht 12.31 (AC-6, AC-7, AC-8)
- [ ] Verify it: `/check verify Erlösaufteilung`
- [ ] Test it: `/test Erlösaufteilung`
- [ ] Review it (fresh model): `/check review Erlösaufteilung`
- [ ] Document it: `/document Erlösaufteilung`
Spec [0010d](../specs/0010-geld-wetten/0010-erloese.md)

### 42. Wetten auf der Liveseite · in-progress · GA
Zuschauer wetten direkt auf der Liveseite: Märkte zum laufenden Kampf mit Livequoten und eigenem Wettschein, angenommen vom Wettpartner über unsere Partnerschnittstelle (zuerst das eigene Wettsystem auf Solana mit USDC, eigenes Projekt, Entscheidung vom 04.11.2026). Ergänzt Feed und APIs für Wettanbieter (basis: Entscheidung vom 29.10.2026, design.md 12.33).
**Done when:** auf der Liveseite lassen sich Wetten auf laufende Kämpfe platzieren, gesperrte Märkte nehmen keine Wetten an und zeigen den Grund, Ü18 und Standort werden vor der ersten Wette geprüft, und Jugendkämpfe haben nie Märkte.
**Spec:** J Geld und Wetten, gemeinsam mit Feature 37, 39, 40 und 41
- [x] Design it (spec): `/architect Geld und Wetten`
- [ ] Build it: `/develop Wetten auf der Liveseite`
   - [ ] Partnerschnittstelle als OpenAPI und Partner Attrappe (AC-1, AC-7)
   - [ ] Wettschein mit Wallet, Berechtigung und zwei Schritten (AC-2, AC-3, AC-6)
   - [ ] Sperren, Prüfung der Transaktion, Unterschrift und Status (AC-4, AC-5)
- [ ] Verify it: `/check verify Wetten auf der Liveseite`
- [ ] Test it: `/test Wetten auf der Liveseite`
- [ ] Review it (fresh model): `/check review Wetten auf der Liveseite`
- [ ] Document it: `/document Wetten auf der Liveseite`
Spec [0010e](../specs/0010-geld-wetten/0010-wetten-liveseite.md)
