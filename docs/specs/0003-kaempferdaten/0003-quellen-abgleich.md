# 0003b. Quellen, Abruf und Abgleich

## Summary

BoxingGPT holt Daten aus allen erreichbaren Quellen selbst: BoxRec über einen eigenen, langsamen Abruf, Wikidata über Abfragen, Verbände und Kommissionen über ihre Ergebnisseiten und PDFs. Der Abruf geht von unseren Kämpfern zu ihren Gegnern und deren Gegnern, frischt kommende Kämpfe täglich auf und stoppt sofort, wenn eine Quelle sperrt; Schutzmaßnahmen werden nie umgangen. Derselbe Kämpfer aus zwei Quellen wird nur automatisch zusammengeführt, wenn es sicher ist, alles andere kommt in die Prüfliste, die Claude abarbeitet. Jeder Kämpfer hat danach ein belegtes Alter oder ausdrücklich „unbekannt“.

## Requirements

**User stories**:
- Als Analyst will ich für jeden Gegner unserer Kämpfer eine eigene Kampfhistorie, damit Ratings die Stärke der Gegner kennen.
- Als Analyst will ich denselben Kämpfer aus mehreren Quellen als einen Datensatz sehen.
- Als Betreiber will ich, dass jeder Kämpfer ein belegtes Alter hat oder ausdrücklich als unbekannt gilt.
- Als Claude will ich offene Widersprüche und unsichere Zuordnungen per Befehl prüfen und mit Begründung entscheiden.

**Acceptance criteria**:
- **AC-1**: Der BoxRec Abruf sendet höchstens eine Anfrage je `BOXREC_MIN_INTERVAL_MS` (Standard 5 s) plus 0 bis 2 s Zufall und höchstens `BOXREC_DAILY_LIMIT` (Standard 8.000) Anfragen am Tag, immer mit `CRAWLER_USER_AGENT`. Bei HTTP 403, 429 oder 503, bei einer Anmelde oder Prüfseite statt des erwarteten Inhalts oder nach drei Seiten mit unerwartetem Aufbau in Folge pausiert der Anschluss 24 Stunden (`connector_state`), der Lauf endet `partial` mit dem Hinweis `connector_blocked`, und `api data status` zeigt Grund und Ende der Pause. Captchas lösen, wechselnde Adressen oder Proxys, vorgetäuschte Browser und Headless Browser zum Umgehen von Prüfungen gibt es nicht.
- **AC-2**: Nach jedem abgerufenen Profil werden seine Gegner als Rohdatensätze der nächsten Tiefe eingereiht (höchstens Tiefe 2, Tiefe 3 nie automatisch). Abgerufen wird nach Priorität: zuerst kommende Kämpfe, dann Tiefe 0, dann Tiefe 1 vor Tiefe 2, innerhalb einer Tiefe zuerst, wer die meisten Kämpfe gegen Kämpfer kleinerer Tiefe hat. Fertig ist Stufe 1, wenn jeder Gegner eines Kämpfers der Tiefe 0 ein abgerufenes Profil oder den Status `not_found` hat.
- **AC-3**: Auffrischen: Kämpfer und Events mit einem angesetzten Kampf in den nächsten 60 Tagen täglich, Kämpfer mit einem Kampf in den letzten 365 Tagen wöchentlich, alle anderen monatlich; `not_found` nach 90 Tagen erneut; Fehler mit wachsender Wartezeit (1 Stunde, verdoppelt, höchstens 7 Tage).
- **AC-4**: Der Wikidata Anschluss findet für jeden Kämpfer mit BoxRec Kennung den Eintrag mit derselben Kennung (Eigenschaft P1967) ohne Namensabgleich und schreibt Geburtsdatum (taggenau als `birth_date`, sonst als `birth_year`), Geschlecht, Staatsangehörigkeit, Größe, Geburtsort und Namensvarianten als Angaben der Quelle `wikidata`. Mehrere verschiedene Werte gleichen Rangs ergeben den Hinweis `ambiguous_value` und keine Angabe.
- **AC-5**: Verbandsergebnisse (zuerst DBV, dann World Boxing) werden bestehenden Kämpfen zugeordnet, wenn das Datum höchstens einen Tag abweicht und beide Kämpfer zum selben Paar aufgelöst sind; sonst entsteht ein neuer Kampf. Die Altersklasse aus der Ausschreibung des Verbands wird eine Angabe der Stufe `official`.
- **AC-6**: Zwei Kämpfer werden automatisch zusammengeführt nur bei gemeinsamer Kennung über eine Verknüpfung, bei gleichem genauen Geburtsdatum und Namensähnlichkeit ab 0,85, oder bei mindestens zwei gemeinsamen Kämpfen (gleicher Tag plus oder minus ein Tag, gleicher Gegner) und Namensähnlichkeit ab 0,70; nie bei verschiedenem Geschlecht, verschiedenen genauen Geburtsdaten, mehr als einem Jahr Abstand im Geburtsjahr oder wenn beide im selben Kampf stehen. Paare mit Punktwert ab 0,55 kommen in die Prüfliste, ein abgelehntes Paar nie wieder. Bevor ein Anschluss automatisch zusammenführen darf, prüft Claude 200 Vorschläge dieses Anschlusses von Hand; die Regeln dürfen darunter keine falsche Zusammenführung erzeugen.
- **AC-7**: Widersprüche (Spec 0002) und Abgleichsvorschläge bilden die Prüfliste. `api data review list` zeigt sie nach Wirkung sortiert (Anzahl betroffener Kämpfe); jede Entscheidung über `api data review merge`, `reject` oder `resolve` braucht eine Begründung und steht im Prüfpfad mit `actor_kind = cli`. Ansicht 12.7 zeigt die Prüfliste mit Werten und Stufen ohne Quellen; Admins können dort zusammenführen, ablehnen und Werte wählen.
- **AC-8**: Jeder Kämpfer hat beim Lesen `age_basis` (`birth_date`, `birth_window` oder `unknown`) und, wenn bekannt, `age_min` und `age_max` am heutigen Tag; Profil und Liste zeigen das Alter, einen Bereich (etwa „33 bis 34“) oder „age unknown“. Widersprechen sich Geburtszeiträume verschiedener Angaben, entsteht ein Widerspruch am Feld `birth_date`.
- **AC-9**: `api data crawl boxrec_web --seed DE` und `--seed US` legen Profi und Amateurlisten des Landes als Tiefe 0 an und durchlaufen denselben Ablauf wie die Deutschlanddatei, mit demselben Leser für Profile.
- **AC-10**: Jeder Anschluss im Katalog hat Beispielseiten oder Beispieldateien als feste Testdaten, eine `parser_version` und einen Abbildungstest; ein neuer Anschluss braucht keine Schemaänderung. Ein Anschluss ohne gemeinsame Kennung mit bestehenden Quellen (etwa `dbv_web`, `world_boxing_pdf`, `nsac_pdf`, `reference_file` mit Namen) führt erst nach bestandener Prüfung aus AC-6 automatisch über Namen zusammen; Anschlüsse mit gemeinsamer Kennung (`boxrec_web`, `wikidata`) brauchen diese Prüfung nicht.
- **AC-11**: Keine HTTP Antwort, keine Ansicht und kein Export enthält Quellencode, Quellenname, `source_ref` oder eine Quelladresse; `api data claims` zeigt sie. Geprüft wird das mit dem Vertragstest aus dem Teilspec Import über alle Endpunkte.

## Decision

**Chosen option**: Ein Abruf je Quelle im Datenworker mit gemeinsamer Warteliste in `source_record`, festem Tempo und harter Pause bei jeder Sperre; Abgleich nach festen, erklärbaren Regeln mit Prüfliste statt eines lernenden Modells.

Kurze Begründung: Feste Regeln lassen sich jedem Vorschlag als Beleg beilegen und brauchen keine Trainingsdaten, die es noch nicht gibt; die von Claude geprüften Paare werden später zu Trainingsdaten, falls ein lernender Abgleich (etwa Jev, Konzept 8.6) nötig wird. Zweitbeste Wahl war ein probabilistischer Abgleich nach Fellegi und Sunter (etwa Splink), der aber Python in den Datenpfad bringen würde. Die gemeinsame Warteliste in `source_record` nutzt die Tabelle, die es für Rohstände ohnehin gibt, statt einer zweiten Warteschlange.

## Feature design

### Anschlusskatalog (Reihenfolge ist die Bauordnung)

| # | Anschluss | Quelle | Liefert | Weg | Slice |
|---|---|---|---|---|---|
| 1 | `boxrec_file`, `boxrec_ids` | `boxrec` | Profile, Kämpfe, Events (Datei); Kennungslisten für den Abruf | JSON | 1 |
| 2 | `boxrec_web` | `boxrec` | Profile Profi und Amateur, Events, kommende Kämpfe, Saat je Land | HTML | 2 |
| 3 | `wikidata` | `wikidata` | Geburtsdatum, Geschlecht, Staatsangehörigkeit, Größe, Namen | SPARQL | 2 |
| 4 | `dbv_web` | `dbv` | deutsche Amateurergebnisse mit Altersklasse (U15 bis U23, Elite), Vereine | HTML | 2 |
| 5 | `world_boxing_pdf` | `world_boxing` | internationale Amateurergebnisse | PDF | 2 |
| 6 | `nsac_pdf` | `nsac` | Profiergebnisse Nevada mit Punktrichtern und Summen | PDF | 2 (Teilspec Vergleichsdaten) |
| 7 | `reference_file` | je Zeile (meist `press`) | Vergleichswerte aus Berichten | JSON | 2 (Teilspec Vergleichsdaten) |
| 8 | `tapology_web` | `tapology` | Events, Ergebnisse, kommende Kämpfe | HTML | später |
| 9 | `wikipedia` | `wikipedia` | Kampftabellen bekannter Profis | API | später |
| 10 | `ebu_web` | `ebu` | Europameisterschaften, Ranglisten, angesetzte Titelkämpfe | HTML, PDF | später |
| 11 | `iba_web`, `eubc_web` | `iba`, `eubc` | Amateurergebnisse | HTML, PDF | später |
| 12 | `tdlr_pdf`, `csac_pdf` | `tdlr`, `csac` | Ergebnisse Texas und Kalifornien | PDF | später |
| 13 | `olympedia_web` | `olympedia` | olympische Kämpfe, Athletendaten | HTML | später |
| 14 | `boxstat_web`, `usa_boxing_web` | `boxstat`, `usa_boxing` | Ergebnisse, Bilanzen | HTML | später |
| 15 | `the_odds_api` | `the_odds_api` | Quoten (Teilspec Vergleichsdaten) | REST | später |

Jede neue Quelle bekommt ihre Zeile in `source` (Grundvertrauen: Verband und Kommission 90 bis 95, Datenbank 50 bis 70, Presse 40). Der Zugang zu den Quellen ab Nummer 8 ist nur teilweise geprüft (rationale.md); der Leser wird beim Bau mit echten Beispielseiten festgelegt.

**Rezept für jeden Anschluss**: Beispielseiten als Testdaten ablegen → Leser in die gemeinsame Rohform (für Profile dieselbe Form wie `boxrec_file`) → Abbildung auf Angaben und Zeilen → Tests → Zeile in `source` → automatisches Zusammenführen erst nach der Prüfung aus AC-6 (`auto_merge` im Anschlussregister).

### Abruf

**Ablauf**: Der Datenworker (`worker --role data`) reiht beim Start einen Auftrag `data.schedule` ein, und jeder `data.schedule` Auftrag reiht am Ende den nächsten mit `run_after` plus 15 Minuten ein (`dedupe_key = data.schedule`). Ein `data.schedule` Auftrag: je Anschluss ohne Pause wählt er fällige Rohdatensätze (`next_fetch_at` erreicht oder `state = mention`, Status nicht `blocked`), sortiert nach `priority` absteigend, dann `next_fetch_at`, und reiht `data.fetch` Aufträge zu 50 Datensätzen ein (`dedupe_key = <connector>:<erste id>`). Ein `data.fetch` Auftrag ruft nacheinander ab, hält das Tempo über `connector_state.last_request_at` ein und verarbeitet jeden Datensatz nach dem gemeinsamen Ablauf. Je Anschluss läuft höchstens ein Abruf gleichzeitig (Sperre über `connector_state`, `SELECT … FOR UPDATE SKIP LOCKED`).

**Priorität**: kommende Kämpfe (Event oder Kämpfer mit angesetztem Kampf in 60 Tagen) 5000; sonst `(2 minus depth) × 1000 + min(Kämpfe gegen Kämpfer kleinerer Tiefe, 999)`. Neu berechnet wird sie, wenn ein Elternprofil verarbeitet wird (für alle dort genannten Gegner) und nach jedem eigenen Abruf. Wird ein Datensatz über ein Profil kleinerer Tiefe erneut gefunden, sinkt seine Tiefe sofort, und die Priorität wird mit der neuen Tiefe berechnet; eine Tiefe steigt nie.

**Nächster Abruf nach Erfolg**: angesetzter Kampf in 60 Tagen plus 1 Tag; Kampf in den letzten 365 Tagen plus 7 Tage; sonst plus 30 Tage. `not_found` plus 90 Tage. Fehler: plus 1 Stunde, verdoppelt mit jedem weiteren Versuch, höchstens 7 Tage.

**Höflichkeit und Sperren**: nur Adressen auf der Hostliste des Anschlusses; `Retry-After` wird beachtet; Pause 24 Stunden bei den Fällen aus AC-1, bei fehlgeschlagener Anmeldung Grund `login_failed`. `pause_reason` ist immer ein Code (`http_403`, `http_429`, `http_503`, `challenge_page`, `layout_changed`, `login_failed`, `daily_limit`), nie ein Seitentext. Mit `BOXREC_USERNAME` meldet sich der Anschluss einmal je Auftrag über das normale Anmeldeformular an und hält die Sitzung im Cookie Speicher. Ohne Konto ruft er nur Seiten ab, die ohne Anmeldung erreichbar sind.

**Seitenarten `boxrec_web`**: Profil Profi, Profil Amateur, Eventseite (Kampfkarte, auch angesetzt), Länderliste (Saat). Profile werden in dieselbe Rohform wie ein Eintrag der Deutschlanddatei übersetzt und laufen durch dieselbe Abbildung (Teilspec Import); Eventseiten ergänzen Kampfkarte und Reihenfolge (`card_order`). Die genauen Seitenadressen, Seitenwechsel in Listen, das Verhalten bei Anmeldung und die Merkmale je Seitenart legt der Leser mit Beispielseiten fest; das Sammeln dieser Beispielseiten ist der erste Bauschritt. Dabei wird auch gemessen, wie viele Seiten ein Kämpfer im Schnitt braucht (erwartet ein bis zwei: Profil plus gelegentlich Eventseite).

### Wikidata

Abfrage an den SPARQL Dienst in Gruppen zu 200 BoxRec Kennungen (`VALUES`), höchstens eine Abfrage je `WIKIDATA_MIN_INTERVAL_MS`, wöchentlich für alle Kämpfer mit BoxRec Kennung, für neue innerhalb eines Tages.

| Wikidata | Angabe |
|---|---|
| Eintrag (Q Kennung) | `external_ref` der Quelle `wikidata` |
| P569 Geburtsdatum mit Genauigkeit | Genauigkeit Tag: `birth_date`; Monat oder Jahr: `birth_year` |
| P21 Geschlecht | `male` (Q6581097), `female` (Q6581072), sonst keine Angabe |
| P27 Staatsangehörigkeit über P297 | `nationality`; mehrere: `ambiguous_value` |
| P2048 Größe, normierter Wert in Metern | `height_cm` |
| P19 Geburtsort, Bezeichnung | `birth_place` |
| Bezeichnungen und Aliase (de, en) | `fighter_alias` Art `spelling` |

Es zählt der Wert mit bevorzugtem Rang, sonst der einzige normale Wert. Führt eine Kennung auf einen zusammengeführten Kämpfer, gilt das Ziel.

### Verbände

**DBV** (`dbv_web`): Ergebnisseiten je Turnier (deutsche Meisterschaften Elite und U15 bis U23, internationale Turniere). Je Kampf: Datum, Gewichtsklasse, beide Namen mit Verein oder Land, Ergebnis. Die Altersklasse kommt aus der Ausschreibung des Turniers und wird die Angabe `ruleset_id` mit Stufe `official`. Vereine werden Organisationen der Art `club` (Regel wie bei Personen), dazu `fighter_affiliation` mit Rolle `club`. Kampfkennung: Turnierkennung plus Kampfnummer, sonst `"<datum>:<gefalteter name a>:<gefalteter name b>"` (Namen sortiert).

**World Boxing** (`world_boxing_pdf`): Ergebnisbücher je Event als PDF, gelesen mit `pdftotext -layout` (Poppler, als Prozess wie ffmpeg), ein Leser je Aufbauversion mit Beispieldateien. Abbildung wie DBV, Länder als ISO Codes.

**Zuordnung von Kämpfen ohne gemeinsame Kennung**: erst beide Kämpfer abgleichen; ist das Paar aufgelöst und gibt es einen Kampf dieses Paares mit Datum höchstens einen Tag entfernt, bekommt er das `external_ref` der neuen Quelle; sonst entsteht ein neuer Kampf. Ist nur einer oder keiner aufgelöst, entsteht der Kämpfer neu und ein Abgleichsvorschlag, falls ein Kandidat den Prüfwert erreicht.

### Abgleich

**Namen falten**: Unicode Zerlegung, Akzente entfernen, `ß` → `ss`, `æ` → `ae`, `ø` → `o`, `ł` → `l`, `đ` → `d`, Kleinschreibung, Satzzeichen zu Leerzeichen, Wörter sortiert (so passt „Müller, Max“ zu „Max Mueller“); zusätzlich eine Variante mit `ä` → `ae`, `ö` → `oe`, `ü` → `ue`. Gefaltete Namen und Aliase liegen in einer Spalte mit Trigrammindex (`pg_trgm`, `unaccent`).

**Kandidaten**: Trigrammähnlichkeit ab 0,45 auf gefaltetem Namen oder Alias, höchstens 20 je Kämpfer.

**Belege je Paar**
| Beleg | Bedeutung |
|---|---|
| `shared_id` | eine Quelle verknüpft beide (etwa Wikidata Eintrag mit der BoxRec Kennung des anderen) |
| `birth_exact` | beide genauen Geburtsdaten gleich |
| `birth_year` | Geburtsjahre gleich |
| `shared_bouts` | Kämpfe am selben Tag (plus oder minus ein Tag) gegen denselben aufgelösten Gegner |
| `name_sim` | Jaro Winkler auf gefalteten, sortierten Namen, bester Wert über Aliase (Crate `strsim`) |
| `nationality` | gleiche Staatsangehörigkeit |
| `weight` | Gewichtsklassen höchstens eine Stufe auseinander |

**Ausschluss** (nie zusammen): Geschlecht beider bekannt und verschieden; genaue Geburtsdaten beider bekannt und verschieden; Geburtsjahre mehr als 1 auseinander; beide im selben Kampf.

**Entscheidung**: automatisch zusammenführen nach AC-6. Sonst Punktwert (die Gewichte sind Startwerte, die die Prüfung aus AC-6 mit den ersten 200 Vorschlägen einstellt) = 0,45 × `name_sim` + 0,20 × Geburt (1 bei `birth_exact`, 0,6 bei `birth_year`, sonst 0) + 0,15 × min(`shared_bouts`, 2) ÷ 2 + 0,10 × `nationality` + 0,10 × `weight`; ab 0,55 Abgleichsvorschlag, darunter getrennte Kämpfer. Zusammenführen nutzt die Funktion aus Spec 0002 und schreibt die Belege in den Prüfpfad.

**Personen, Organisationen, Events**: Personen und Organisationen nach der Namensregel aus dem Teilspec Import. Events derselben Quelle über die Kennung; über Quellen hinweg gleich, wenn Datum, gefaltete Stadt und mindestens ein gemeinsamer Kampf übereinstimmen, sonst Vorschlag.

`match_candidate`
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid | ja | |
| `entity_type` | text | ja | `fighter`, `person`, `organization`, `event`, `bout` |
| `a_id`, `b_id` | uuid | ja | `a_id` kleiner als `b_id` |
| `score` | float8 | ja | |
| `evidence` | jsonb | ja | Belege und Ausschlussprüfung |
| `status` | text | ja | `open`, `merged`, `rejected` |
| `decided_kind` | text | nein | `system`, `cli`, `user` |
| `decided_by` | uuid | nein | `app_user` bei `user` |
| `reason` | text | nein | Pflicht bei Entscheidung durch `cli` oder `user` |
| `created_run_id` | uuid | nein | |
| `created_at`, `decided_at` | timestamptz | ja, nein | |

Eindeutig (`entity_type`, `a_id`, `b_id`). Nach einer Zusammenführung zeigen offene Vorschläge des alten Datensatzes auf das Ziel; doppelte fallen zusammen, ein Vorschlag mit sich selbst wird geschlossen.

### Alter beim Lesen

Aus allen Angaben zu `birth_date`, `birth_year` und `age_as_of` ergibt sich je Angabe ein Geburtszeitraum (`age_as_of` mit Alter A am Tag D: frühestens einen Tag nach D minus (A plus 1) Jahre, spätestens D minus A Jahre; `birth_year` J: 1. Januar bis 31. Dezember von J). `age_basis`: `birth_date`, wenn ein aufgelöstes genaues Geburtsdatum existiert; sonst `birth_window` aus dem engsten Zeitraum der Angaben ab `public_source_verified`; sonst `unknown`. Überschneiden sich Zeiträume zweier Angaben nicht, legt der Auflöser einen Widerspruch am Feld `birth_date` an (Beteiligte und Lösung in Spec 0002). Zeiträume, Altersstatus und `age_basis` nutzen dieselbe Funktion `birth_window` im Crate `domain`; der Altersstatus je Kampf folgt der geänderten Regel in Spec 0002.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/match-candidates` | GET | `entity_type`, `status`, `cursor`, `limit` | Paar mit Anzeigewerten beider Seiten (Name, Alter, Land, Bilanz, drei Kämpfe), `score`, Belege | angemeldet | |
| `/api/v1/match-candidates/{id}/merge` | POST | `reason` (Pflicht) | Ziel | Admin | 404, 409 (`same_bout`, schon entschieden), 422 |
| `/api/v1/match-candidates/{id}/reject` | POST | `reason` (Pflicht) | Vorschlag | Admin | 404, 409, 422 |
| `/api/v1/review/summary` | GET | | offene Widersprüche und Vorschläge je Art | angemeldet | |
| `/api/v1/connectors` | GET | | je Anschluss `label`, pausiert bis, Grund, Abrufe heute, offene Datensätze je Tiefe, letzter Lauf | angemeldet | |
| `/api/v1/fighters/{id}` (Spec 0002) | GET | | zusätzlich `age_basis`, `age_min`, `age_max` | angemeldet | 404 |

Sortierung der Vorschläge nach Wirkung (Anzahl Kämpfe beider Seiten) absteigend, dann `created_at`, `id`. Kein Feld nennt Quelle oder Adresse.

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Abruf | Tempo | `BOXREC_MIN_INTERVAL_MS`, `WIKIDATA_MIN_INTERVAL_MS`, `connector_state.last_request_at` |
| Abruf | Tageszähler | `connector_state.requests_today` je `requests_day` (UTC) |
| Abruf | Reihenfolge | `source_record.priority`, `next_fetch_at` |
| Abruf | Tiefe | Tiefe des Profils, über das der Gegner gefunden wurde, plus 1 (kleinste bekannte zählt) |
| Abruf | Auffrischklasse | angesetzte Kämpfe in 60 Tagen, letzter Kampf in 365 Tagen (aus `bout`) |
| Wikidata | zu prüfende Kennungen | `external_ref` der Quelle `boxrec` an Kämpfern |
| Abgleich | Kandidaten | Trigrammindex auf gefalteten Namen und Aliasen |
| Abgleich | Belege | aufgelöste Spalten, Angaben, `bout_participant` |
| Abgleich | Wirkung | Anzahl `bout_participant` beider Seiten |
| Alter | Zeitraum | Angaben `birth_date`, `birth_year`, `age_as_of` mit Stufe |
| Alter | heute | Kalendertag UTC beim Lesen |
| Prüfliste | Begründung | Eingabe `reason` (Befehl oder Endpunkt) |

### Key invariants
- Ein pausierter Anschluss sendet keine Anfrage, bis `paused_until` vorbei ist.
- Kein Abruf verlässt die Hostliste seines Anschlusses.
- Tiefe 3 wird nie automatisch eingereiht.
- Ein Paar mit Ausschlussgrund wird nie automatisch zusammengeführt; ein abgelehntes Paar wird nie wieder vorgeschlagen.
- Ein Anschluss ohne bestandene Prüfung führt nie automatisch zusammen.

### Security model
Zusammenführen und Ablehnen über HTTP nur `admin`, über Befehl nur mit Datenbankzugang; jede Entscheidung mit Begründung im Prüfpfad. Zugangsdaten nur in `.env.local`. Der Abruf hält sich an die feste Hostliste je Anschluss (keine fremden Adressen aus Seiteninhalten). Das bewusste Risiko beim BoxRec Abruf steht im Sammelspec.

### Critical test scenarios
- Tempo: mit einem Testserver (`wiremock`) liegen zwischen zwei Anfragen mindestens 5 s; die Tagesgrenze stoppt den Abruf, verifies **AC-1**.
- Sperre: Antwort 429 mit `Retry-After`, eine Prüfseite und drei unerwartete Seiten führen je zur Pause; danach keine Anfrage bis zum Ende der Pause, verifies **AC-1**.
- Tiefe: ein Profil mit drei Gegnern reiht drei Datensätze der Tiefe 1 ein; deren Gegner Tiefe 2; Tiefe 3 entsteht nie; Reihenfolge nach Priorität, verifies **AC-2**.
- Auffrischen: Kämpfer mit Kampf in 30 Tagen hat `next_fetch_at` plus 1 Tag, ohne Kampf seit zwei Jahren plus 30 Tage, verifies **AC-3**.
- Wikidata: aufgezeichnete Antworten mit taggenauem und jahrgenauem Datum sowie zwei Staatsangehörigkeiten, verifies **AC-4**.
- Verband: DBV Testseite ergibt Kämpfe, die den BoxRec Kämpfen bei einem Tag Abstand zugeordnet werden; U17 Turnier ergibt `u17` mit Stufe `official`, verifies **AC-5**.
- Abgleich: gleiche Namen mit verschiedenem Geburtsdatum nie zusammen; „Müller, Max“ und „Max Mueller“ mit zwei gemeinsamen Kämpfen automatisch; Grenzfall in der Prüfliste; abgelehnt kommt nicht wieder, verifies **AC-6**.
- Prüfliste: `api data review merge` ohne Begründung wird abgelehnt; mit Begründung steht sie im Prüfpfad; Analyst bekommt beim HTTP Zusammenführen 403, verifies **AC-7**.
- Alter: „34 am 28.10.2026“ ergibt Bereich 33 bis 34 für einen Kampf 2026, verifies **AC-8**.
- Sichtbarkeit: Antworten aller Endpunkte dieses Specs enthalten weder `boxrec` noch `wikidata` noch eine Adresse, verifies **AC-11**.

## Build plan

Slice 2, zuerst alles, was über gemeinsame Kennungen läuft:
1. Beispielseiten für `boxrec_web` (Profil Profi und Amateur, Eventseite, Länderliste, Anmeldung) und aufgezeichnete Wikidata Antworten als Testdaten sammeln; Seiten je Kämpfer messen, satisfies **AC-9**, **AC-10**
2. Abrufrahmen: `worker --role data`, `data.schedule`, `data.fetch`, Priorität, Tiefe, Auffrischen, Tempo, Pause, Hostliste, `api data crawl`, `api data status`, `GET /api/v1/connectors`, satisfies **AC-1**, **AC-2**, **AC-3**
3. Anschluss `boxrec_web` mit Saat DE und US, Profil und Eventleser in die gemeinsame Rohform, satisfies **AC-1**, **AC-2**, **AC-9**
4. Anschluss `wikidata` mit Verknüpfung über P1967; Alter beim Lesen samt `age_basis` im Kämpferabruf, satisfies **AC-4**, **AC-8**
5. Prüfliste für Widersprüche: Befehle `api data review`, `GET /api/v1/review/summary`, Ansicht 12.7 (Teil Prüfliste), satisfies **AC-7**, **AC-11**

Danach, mit der ersten Quelle ohne gemeinsame Kennung:
6. Migration `match_candidate`; Faltspalte mit Trigrammindex; Abgleich für Kämpfer, Personen, Organisationen, Events, Kämpfe (Kandidaten, Belege, Ausschluss, Entscheidung, Zusammenführen über Spec 0002); Endpunkte für Vorschläge, satisfies **AC-6**, **AC-7**
7. Anschluss `dbv_web` mit Vereinen und Altersklassen, satisfies **AC-5**, **AC-10**
8. Prüfung der Zusammenführung für `dbv_web` (200 Vorschläge), Gewichte einstellen, danach `auto_merge` an, satisfies **AC-6**, **AC-10**
9. Anschluss `world_boxing_pdf` mit `pdftotext`, satisfies **AC-5**, **AC-10**

Danach, je nach Bedarf in Katalogreihenfolge: Anschlüsse 8 bis 14 nach dem Rezept, satisfies **AC-10**
