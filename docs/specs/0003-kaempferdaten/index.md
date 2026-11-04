# 0003. Kämpferdaten: Import, Quellen und Abgleich, Vergleichsdaten

**Date**: 2026-10-29
**Status**: Proposed

## Summary

Dieses Spec legt fest, wie BoxingGPT Kämpfer, Kämpfe, Events und öffentliche Vergleichswerte aus allen erreichbaren Quellen sammelt. Jede Quelle ist ein eigener Anschluss (ein Stück Code, das eine Datei liest oder Seiten abruft); alle Anschlüsse schreiben über dasselbe Herkunftsmodell aus Spec 0002, finden denselben Kämpfer über Quellen hinweg wieder und legen Widersprüche in eine Prüfliste, die Claude abarbeitet. Die Herkunft jedes Werts wird gespeichert, aber nur intern über Befehle am Backend gezeigt, nie in Oberfläche, API oder Datenfeed. Zuerst kommt deine Deutschlanddatei (Slice 1), danach der eigene Abruf, Wikidata, Verbände, Kommissionen und die Vergleichsdaten (Slice 2).

## Structure

Ein Sammelspec für drei Scope Features (Spec C im Scope). Jedes Teilspec ist für sich baubar.

| Teilspec | Feature im Scope | Inhalt |
|---|---|---|
| [0003-import.md](0003-import.md) | 8 Kämpferdaten Import Deutschland | Ablauf jedes Imports, Rohdatensätze, Importläufe, Vereinheitlichung der Rohtexte, Abbildung der Deutschlanddatei auf Angaben, Befehle |
| [0003-quellen-abgleich.md](0003-quellen-abgleich.md) | 11 Kämpferdaten erweitern | Katalog aller Anschlüsse, eigener Abruf mit Zeitplan und Tiefe, Wikidata, Verbände, Abgleich von Kämpfern, Personen und Kämpfen über Quellen hinweg, Alter, Prüfliste |
| [0003-vergleichsdaten.md](0003-vergleichsdaten.md) | 13 Öffentliche Vergleichsdaten | Schlagzahlen, Punktzettel, Niederschläge, Abbruchzeit, Schlussquoten, Abdeckung und fehlende Werte, Vergleichsdatei, Kommissionen |

**Reihenfolge beim Bauen**: Import (Slice 1, im Durchstich mit Spec B) → Abruf und Wikidata (nur gemeinsame Kennungen) → Prüfliste → Abgleich über Namen mit dem ersten Verband → Vergleichsdaten und Kommissionen → weitere Anschlüsse nach dem Katalog. Für den Durchstich in Slice 1 reicht das Teilspec Import mit dem Anschluss für die Deutschlanddatei.

## Gemeinsame Verträge (gelten für alle Teilspecs)

**Anschluss** (`connector`): ein Eintrag im Anschlussregister (Konstante im Crate `ingest`) mit `code` (etwa `boxrec_file`), `source_code` (Zeile in `source`), `mode` (`file` oder `fetch`), `label` (neutrale Anzeige ohne Quellennamen, etwa „Profile import“), `record_kinds`, `parser_version` (Zahl, steigt bei jeder Änderung am Leser), Abruftempo und Zeitplan. Ein neuer Anschluss braucht nie eine Schemaänderung.

**Ablauf jedes Imports** (für Datei und Abruf gleich):
1. **Lesen**: Der Anschluss liefert Rohdatensätze (Kämpferprofil, Kampf, Event) mit externer Kennung.
2. **Rohstand merken**: `source_record` speichert den Rohdatensatz; ist die Prüfsumme gleich und `parser_version` unverändert, endet die Arbeit für diesen Datensatz hier.
3. **Vereinheitlichen**: Rohtext wird in Typen des Feldregisters übersetzt (Regeln im Teilspec Import); Unlesbares wird ein `import_issue`, nie eine geratene Angabe.
4. **Zuordnen**: über `external_ref` der Quelle, sonst über den Abgleich (Teilspec Quellen und Abgleich).
5. **Angaben schreiben**: über die Funktionen von Spec B (Angabe, Beziehungszeile, Auflöser); eine Angabe entsteht nur, wenn der vereinheitlichte Wert von der neuesten Angabe derselben Quelle und desselben Rohdatensatzes (`source_ref`) für dieses Feld abweicht; leere Werte schreiben nie eine Angabe.

Jeder Rohdatensatz wird in einer eigenen Transaktion verarbeitet (Kämpfer samt seiner Kämpfe, Events und Gegner). Je Quelle läuft höchstens ein Lauf gleichzeitig, gleich über welchen Anschluss.

**Wem welche Tabelle gehört (Ergänzung zu Spec 0002)**

| Spec | Tabellen |
|---|---|
| C (dieses Spec) | `import_run`, `import_issue`, `source_record`, `connector_state`, `match_candidate`, `bout_punch_stat`, `bout_knockdown`, `bout_closing_odds`, `reference_gap` |

Die vier Vergleichstabellen werden wie die Punktzettel aus Angaben aufgelöst; der Auflöser von Spec B schreibt sie über die Ziele im Feldregister.

**Quellen** (Startzeilen in `source`; Grundvertrauen 0 bis 100, Stufe nach Quellart laut Spec 0002)

| `code` | `kind` | `base_trust` | `license_status` |
|---|---|---|---|
| `boxrec` | `database` | 70 | `unclear` |
| `wikidata` | `database` | 60 | `open` |
| `dbv` | `federation` | 90 | `unclear` |
| `world_boxing` | `federation` | 90 | `unclear` |
| `nsac` | `commission` | 95 | `unclear` |
| `press` | `media` (neu) | 40 | `unclear` |
| `the_odds_api` | `bookmaker` (neu) | 50 | `licensed` |

Weitere Quellen des Katalogs (Teilspec Quellen und Abgleich) bekommen ihre Zeile mit ihrem Anschluss. Neue Quellarten: `media` (Presse und Berichte, Standardstufe `public_source_verified`), `bookmaker` (Quotenanbieter, Standardstufe `public_source_verified`).

**Quellen nur intern** (deine Entscheidung vom 29.10.2026): Herkunft (`source`, `source_ref`, Adressen von Fundstellen, Quellennamen in Rohdaten) wird gespeichert, erscheint aber in keiner HTTP Antwort, keiner Ansicht, keinem Export und keinem Datenfeed. Sichtbar bleiben je Feld nur die Vertrauensstufe und die Markierung „umstritten“. Importläufe zeigen das neutrale `label` des Anschlusses, Hinweise nur Code, Feld und Rohwert. Die Herkunft ist nur über die Befehle `api data …` und die Datenbank erreichbar.

**Befehle** (Unterbefehle des Programms `api`, wie `api migrate` aus Spec 0001; Bibliothek `clap`)

| Befehl | Zweck |
|---|---|
| `api data import <connector> <datei> [--force] [--as-of <datum>]` | Datei einspielen; ohne `--force` werden unveränderte Rohdatensätze übersprungen, mit `--force` alle neu verarbeitet |
| `api data crawl <connector> [--seed <land>] [--ids <liste>]` | Abruf anstoßen: legt Rohdatensätze als Saat an und reiht `data.fetch` ein; ruft selbst nichts ab |
| `api data status` | Stand je Anschluss: Pause, Abrufe heute, offene Abrufe je Tiefe, letzte Läufe |
| `api data claims <objektart> <id> [--field <feld>]` | alle Angaben mit Quelle, Fundstelle, Stufe |
| `api data review list [--kind conflict\|match]` | offene Prüfeinträge |
| `api data review merge\|reject <match_id> --reason <text>` | Abgleichsvorschlag entscheiden |
| `api data review resolve <conflict_id> (--claim <id>\|--value <json>) --reason <text>` | Widerspruch lösen (Funktion aus Spec B) |
| `api data gap <bout_id> <kind> <reason> [--note <text>]` | fehlenden Vergleichswert festhalten |
| `api data unlock <source>` | hängenden Lauf einer Quelle als `failed` beenden |
| `api data revert-run <run_id> --reason <text>` | alle Angaben eines Laufs zurückziehen und neu auflösen |

Jeder schreibende Befehl erzeugt einen Eintrag im Prüfpfad mit `actor_kind = cli` und Begründung.

**Code und Prozesse**: neues Bibliothekscrate `ingest` (Anschlussregister, Leser, Vereinheitlichung, Abruf, Abgleich); `api` nutzt es für die Befehle, `worker` für die Datenaufträge. Der `worker` startet mit `--role data` als Datenworker (nur Aufträge `data.*`, kein ffmpeg, keine Modelle) oder mit `--role analysis` (Standard) als Analyseworker aus Spec 0001. Auftragsarten: `data.schedule` (alle 15 Minuten, reiht fällige Abrufe ein), `data.fetch` (bis zu 50 Rohdatensätze eines Anschlusses), `data.link_people` (Ringrichter und Punktrichter zu Personen, nach jedem Lauf).

**Änderungen an Spec 0002** (dort eingetragen, mit Datum 29.10.2026)
1. **Ergänzen statt Widerspruch**: Teilfelder zusammengesetzter Angaben, die die gewinnende Angabe leer lässt, füllt der Auflöser aus einer übereinstimmenden niedrigeren Angabe; ein Widerspruch entsteht nur bei abweichenden gemeinsam gefüllten Teilfeldern.
2. **Aufstellung statt Ecken**: Die Feldregistereinträge `participant.red.fighter_id`, `participant.blue.fighter_id`, `participant.<ecke>.weigh_in_kg` und `participant.<ecke>.record_before` werden durch die zusammengesetzte Angabe `lineup` ersetzt: `{corners_known, fighters: [{fighter_id, corner, weigh_in_kg, record_before}]}`. Das Ergebnis nennt `winner_fighter_id` statt `winner_corner`, Punktzettel nennen Kämpfer statt Ecken. Rot und blau stammen aus der höchsten Angabe mit `corners_known = true`, sonst aus der höchsten Angabe überhaupt, dann ist Rot der Kämpfer mit der kleineren `fighter.id`. Ändert sich die aufgelöste Aufstellung, werden Ergebnis, Punktzettel und Vergleichswerte des Kampfes in derselben Transaktion neu aufgelöst und `change_seq` steigt. Eine Aufstellung mit nur einem Kämpfer wird ergänzt, nicht widersprochen. Sobald ein Analyselauf oder eine Korrektur existiert, tauschen die Ecken nur noch über die Lösung eines Widerspruchs.
3. **Altersangabe als Zeitraum**: neues Feld `fighter.age_as_of` `{age, as_of}` ohne Zielspalte. Jede Angabe zu `birth_date`, `birth_year` oder `age_as_of` ergibt einen Geburtszeitraum. `minor`, wenn das Regelwerk `u19`, `u17` oder `u15` hat oder irgendeine Angabe (jede Stufe) selbst im ältesten Fall ein Alter unter 18 am Kampftag ergibt; `adult_verified`, wenn das Regelwerk `pro` oder `elite` hat (nicht, wenn das Regelwerk nur aus einer Angabe der Quelle `promoter` stammt, Spec 0009d) oder eine Angabe ab `public_source_verified` selbst im jüngsten Fall mindestens 18 ergibt; sonst `unknown`.
4. **Altersregel nur für unsere Märkte**: `adult_eligible` sperrt nur Märkte und Wetten auf unserer eigenen Plattform (Spec G, Feature 42). Öffentliche Seiten, API und Datenfeed zeigen Jugendkämpfe und geben Altersstatus und `adult_eligible` nur als Information mit.
5. **Quellen nur intern**: AC-11 nennt je Feld Stufe und Umstritten Markierung, nicht mehr die Quelle; `GET /api/v1/fighters/{id}/claims` entfällt (ersetzt durch `api data claims`); `GET /api/v1/conflicts` zeigt Werte und Stufen ohne Quelle.
6. **Neue Quellarten und Felder**: `source.kind` um `media` und `bookmaker` ergänzt; Feldregister um `bout.punch_stats.<anbieter>`, `bout.knockdowns`, `bout.closing_odds.<anbieter>` (Ziele in den Tabellen dieses Specs) ergänzt.
7. **Prüfpfad und Zurückziehen**: `audit_log` bekommt `actor_kind` (`user`, `system`, `cli`) und die Aktionen `import.run`, `import.revert`, `match.merge`, `match.reject`, `person.create`, `reference.gap`; `claim` bekommt `retracted_at` (einzige erlaubte Änderung an einer Angabe). `bout_note` bekommt einen Schlüssel (`bout_id`, `source_id`, md5 von `text`). Personen dürfen über den Namensabgleich für Ringrichter und Punktrichter entstehen. Widersprechen sich Geburtszeiträume, entsteht ein Widerspruch am Feld `birth_date`.
8. **Kampfkennung bei unbekanntem Gegner**: `external_id = "<event kennung>:<kämpfer kennung>:tba"`; wird der Gegner bekannt, übernimmt der Import diesen Kampf (Kennung wird ersetzt), statt einen zweiten anzulegen.

**Änderungen an Spec 0001**: Crate `ingest` in der Tabelle „Aufbau des Backends“; `worker --role data`; PDF Anschlüsse prüfen beim Start `pdftotext` (Poppler, mindestens Version 24) wie ffmpeg.

**Beobachtung**: Jeder Lauf und jeder Abruf schreibt strukturierte Logs (Spec 0001) mit `connector`, `import_run_id`, `source_record_id`, Status und Dauer; Sperren und Pausen als Warnung. `api data status` fasst den Stand zusammen.

**Konfiguration** (in `.env.local`, nie eingecheckt)
- `CRAWLER_USER_AGENT`: Kennung jedes Abrufs, Standard `BoxingGPT/0.1 (+<CRAWLER_CONTACT>)`
- `CRAWLER_CONTACT`: Kontaktadresse im User Agent (Pflicht laut Wikimedia Regeln); du legst den Wert fest
- `BOXREC_USERNAME`, `BOXREC_PASSWORD`: optional, Konto für Seiten, die eine Anmeldung brauchen
- `BOXREC_MIN_INTERVAL_MS` (Standard 5000), `BOXREC_DAILY_LIMIT` (Standard 8000)
- `WIKIDATA_MIN_INTERVAL_MS` (Standard 2000)
- `THE_ODDS_API_KEY`: erst für den Quotenanschluss

## Decision

**Chosen option**: Option 1: Anschlüsse je Quelle in ein gemeinsames Herkunftsmodell, mit Rohdatensätzen, eigenem höflichem Abruf, regelbasiertem Abgleich und einer Prüfliste, die Claude über Befehle abarbeitet (Details in [rationale.md](rationale.md)).

**Implementation skills**: `rust-http-client` (`full-stack-skills/rust-skills`, `~/.claude/skills/rust-http-client/`) · `rust-concurrency` (`full-stack-skills/rust-skills`, `~/.claude/skills/rust-concurrency/`) · `rust-cli` (`full-stack-skills/rust-skills`, `~/.claude/skills/rust-cli/`) · `wikidata-search` (`kltng/humanities-skills`, `~/.claude/skills/wikidata-search/`) · `postgres` (`timescale/pg-aiguide`, `~/.claude/skills/postgres/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`) · `m06-error-handling` (`actionbook/rust-skills`, `~/.claude/skills/m06-error-handling/`)

## Consequences

**Positive**:
- Jede neue Quelle ist ein Anschluss mit Leser und Tests, ohne neue Tabellen; Widersprüche zwischen Quellen werden sichtbar statt still überschrieben.
- Ein verbesserter Leser wertet alle gespeicherten Rohdatensätze neu aus, ohne neuen Abruf.
- Gegner bis Stufe 2 und offizielle Altersklassen der Verbände machen Ratings und die Altersregel belastbar.
- Herkunft bleibt intern vollständig nachvollziehbar und ist nach außen unsichtbar.

**Negative / tradeoffs**:
- Der eigene BoxRec Abruf ist ein bewusstes Rechtsrisiko (deine Entscheidung): Die Nutzungsbedingungen waren nicht lesbar, laut einer Zweitquelle verbieten sie automatisches Auslesen seit 2018. BoxRec kann jederzeit sperren; dann bleibt nur der Dateiweg.
- Stufe 2 mit grob 30.000 Kämpfern braucht bei ein bis zwei Seiten je Kämpfer und 8.000 Abrufen am Tag etwa 4 bis 8 Tage; der genaue Wert steht nach den Beispielseiten fest.
- Verbands und Kommissionsformate (HTML und PDF) ändern sich ohne Ankündigung; jeder Leser braucht Beispieldateien und Pflege.
- Für Schlagzahlen je Runde und Niederschläge mit Uhrzeit gibt es keine offene Quelle; diese Werte entstehen aus Handarbeit (Claude) und bleiben lückenhaft.
- Daten Minderjähriger werden intern gespeichert und künftig öffentlich gezeigt; Feature 34 braucht dafür eine Datenschutzprüfung.

**Neutral**:
- Spec 0002 ändert sich an acht Stellen (oben), bevor es gebaut ist.
- Die Ansichten 12.5, 12.6, 12.7 und 12.10 in `design.md` zeigen keine Quellennamen mehr.

## Follow-up

- [x] Spec 0002 und Spec 0001 an den oben genannten Stellen angepasst (Änderungsvermerke dort).
- [x] `design.md` Ansichten 12.5, 12.6, 12.7, 12.10, 12.22 und 12.23 sowie der Hinweis im Claude Design Ordner an die neuen Regeln angepasst.
- [x] Spec F: prüfen, ob die Videosuche (Ansicht 12.9) Kanal und Rechteinhaber zeigen darf, nach der Regel „Quellen nur intern“ (erledigt in Spec 0006a: nein, nur in den Befehlen).
- [ ] Feature 34 (Spec I): Datenschutzprüfung für die öffentliche Anzeige von Daten Minderjähriger.
- [x] Konzept Abschnitte 0, 1, 9.1, 9.4, 12.2 und 17 sowie Feature 34 im Scope an die neue Jugendregel und die Quellenentscheidung angepasst.
- [ ] Neue Skills (`rust-http-client`, `rust-concurrency`, `rust-cli`, `wikidata-search`) im `## Agent skills` Abschnitt von `AGENTS.md` eintragen (`/audit` oder `/sync`); der Abruf betrifft nur `crates/ingest`, also ein verschachteltes `AGENTS.md` dort.
- [ ] Optionaler MCP Server für die Arbeit an Wikidata Abfragen: `zzaebok/mcp-wikidata` (nicht offiziell von Wikimedia, Code nicht geprüft); verbinden müsstest du ihn selbst.

## Rationale

Begründung, Optionen, Quellenüberblick und Belege: siehe [rationale.md](rationale.md).
