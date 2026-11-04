# 0003a. Import und Deutschlanddatei

## Summary

Hier steht, wie jeder Import abläuft (für Dateien und Abrufe gleich) und wie deine Deutschlanddatei vollständig eingelesen wird. Rohtext wie „5′ 10½″ / 179cm“, „172lb“, „2/6“ oder `W-RSCI` wird in feste Werte übersetzt; was sich nicht lesen lässt, wird als Hinweis gemeldet statt geraten. Ein erneuter Import ändert nichts, ein neuerer Import schreibt nur, was sich wirklich geändert hat. Jeder Lauf ist in der Oberfläche sichtbar, ohne Quellennamen.

## Requirements

**User stories**:
- Als Analyst will ich alle Kämpfer und Kämpfe aus der Deutschlanddatei genau einmal im System haben, Profis und Amateure im selben Schema.
- Als Analyst will ich angesetzte Kämpfe als kommende Kämpfe sehen.
- Als Claude will ich jeden Import per Befehl starten und an Zählungen und Hinweisen sehen, was passiert ist.
- Als Betreiber will ich, dass ein späterer, besserer Leser die Daten neu auswerten kann, ohne neu abzurufen.

**Acceptance criteria**:
- **AC-1**: `api data import boxrec_file <datei>` liest die Deutschlanddatei vom 28.10.2026 vollständig: Die 1.287 Profileinträge ergeben 1.274 Kämpfer mit Profil (13 Personen stehen in beiden Listen und haben den Status `both`); die 2.800 Gegner ohne eigenes Profil entstehen als Kämpfer mit Name, Status und Kennung; die 5.538 Kampfeinträge ergeben 5.004 Kämpfe mit beiden Kämpfern und 22 angesetzte Kämpfe ohne bekannten Gegner; der eine Eintrag ohne Gegner, aber mit Ergebnis, erscheint als Hinweis `opponent_missing` und erzeugt keinen Kampf; es entstehen 2.292 Events. Die Zählungen aller Objektarten (auch Personen, Titel, Notizen, Aliase) und die Hinweise je Code aus dem ersten Lauf werden geprüft und als Sollwerte im Test festgehalten.
- **AC-2**: Ein zweiter Import derselben Datei läuft normal durch (ohne `--force` überspringt er unveränderte Rohdatensätze, mit `--force` verarbeitet er alle neu) und erzeugt keine neue Angabe, keinen neuen Kämpfer, Kampf oder Event; der Lauf zählt alles als unverändert. Ein Import einer neueren Datei schreibt nur Werte, die sich gegenüber der neuesten Angabe derselben Quelle und desselben Rohdatensatzes (`source_ref` = Kennung des Rohdatensatzes) geändert haben; ein leerer oder fehlender Wert in der Datei schreibt nie eine Angabe. Kämpfe, die in der neueren Datei fehlen, bleiben unverändert stehen.
- **AC-3**: Alle Ergebniscodes der Datei (Profi und Amateur) werden nach der Tabelle unten auf ein gemeinsames Ergebnis abgebildet, mit dem Sieger als Kämpfer; ein unbekannter Code ergibt die Methode `unknown` und den Hinweis `result_code_unknown`.
- **AC-4**: Größe und Reichweite (Zentimeter), Gewicht (Kilogramm, eine Nachkommastelle), Runden (Ende, angesetzt, Rundenlänge), Datum, Namen, Nationalität (ISO Ländercode) und Ort werden nach den Regeln unten vereinheitlicht; ein unlesbarer Wert ergibt einen Hinweis mit Feld und Rohwert und keine Angabe.
- **AC-5**: Jeder Wert entsteht als Angabe der Quelle `boxrec` mit `retrieved_at` gleich dem Dateidatum (`meta.date`, 00:00 UTC) und der Stufe `public_source_verified`. Der Rohdatensatz jedes Profils liegt in `source_record`; die Datei selbst wird nicht aufbewahrt, nur ihr Name und ihre Prüfsumme im Lauf.
- **AC-6**: Kämpfe mit Ergebnis `VS` haben den Status `scheduled` und erscheinen über `GET /api/v1/bouts?status=scheduled&from=<heute>` als kommende Kämpfe, solange sie im neuesten Rohstand mindestens eines ihrer Kämpferprofile stehen (oder von Hand angelegt sind); ein angesetzter Kampf, der dort nicht mehr steht, bleibt gespeichert, zählt aber nicht mehr als kommend. Ein angesetzter Kampf ohne Gegner wird später zum selben Kampf ergänzt, sobald der Gegner bekannt ist; gibt es den Kampf des Paares schon, werden beide zusammengeführt. Es bleibt immer genau ein Kampf.
- **AC-7**: Der Text im Feld `event` wird erkannt: Titel werden Titelzeilen (Verband, Titel wie gelistet, Art, `vacant` als Status), Aufsicht, Senderhinweise und alle übrigen Texte werden Notizen (nur intern sichtbar, die öffentliche Anzeige entscheidet Spec I), „scheduled bouts subject to change“ wird verworfen, Amateurtexte werden der Name des Events.
- **AC-8**: Amateurkämpfe bekommen ihre Altersklasse streng nach der Wortliste unten aus dem Eventnamen (Jugend schlägt Elite, ohne Treffer bleibt `amateur_default`); Profikämpfe bekommen `pro_men`, wenn beide Kämpfer `male` sind, `pro_women`, wenn beide `female` sind, sonst `pro_default`; Rundenzahl und Rundenlänge stehen am Kampf. Eine Altersangabe im Profil wird die Angabe `age_as_of`.
- **AC-9**: Ringrichter stehen als Platz 0 mit dem Namen wie gelistet am Kampf und werden nach der Regel unten einer Person zugeordnet, neu angelegt oder als Abgleichsvorschlag gemeldet.
- **AC-10**: Jeder Lauf erscheint in Ansicht 12.7 mit neutralem Namen, Zeit, Dauer, Status und Zählungen je Objektart (neu, geändert, unverändert, übersprungen) sowie seinen Hinweisen, gruppiert nach Code; nirgends steht ein Quellenname oder eine Quelladresse.
- **AC-11**: Ein fehlerhafter Datensatz stoppt den Lauf nicht: Er wird zurückgerollt, als Hinweis `record_failed` gemeldet, und der Lauf endet `partial`. Ein erneuter Lauf verarbeitet ihn wieder. Ein zweiter Lauf derselben Quelle (auch über einen anderen Anschluss, etwa Datei und Abruf von BoxRec), während einer läuft, wird abgelehnt; `api data unlock <source>` beendet einen hängenden Lauf als `failed`. Rückgabewerte der Befehle: 0 `succeeded`, 2 `partial`, 1 `failed`, 3 Anschluss belegt.
- **AC-12**: Kämpfe aus Quellen ohne Eckenwissen tragen die Aufstellung mit `corners_known = false`; Rot ist der Kämpfer mit der kleineren `fighter.id`. Die beiden Einträge eines gespiegelten Kampfes ergänzen sich zu einer Aufstellung (Gewicht und Bilanz beider Kämpfer), ohne einen Widerspruch zu erzeugen.
- **AC-13**: `api data revert-run <run_id> --reason <text>` zieht alle Angaben dieses Laufs zurück (`claim.retracted_at`, Spec 0002), löst die betroffenen Felder neu auf und steht im Prüfpfad; zurückgezogene Angaben zählen nie mehr.

## Decision

**Chosen option**: Ein gemeinsamer Ablauf in fünf Schritten (lesen, Rohstand merken, vereinheitlichen, zuordnen, Angaben schreiben) mit einer Transaktion je Rohdatensatz; die Deutschlanddatei ist der erste Anschluss `boxrec_file`. Läuft als Befehl `api data import` im Prozess des Befehls, nicht über die Warteschlange.

Kurze Begründung: Ein Befehl im Prozess reicht für eine Datei von wenigen Megabyte und zeigt Fehler sofort; Abrufe laufen dagegen lange und gehören in den Datenworker (Teilspec Quellen und Abgleich). Eine Transaktion je Profil hält den Lauf robust, ohne halbe Kämpfer zu hinterlassen.

## Feature design

### Datenmodell (Tabellen dieses Teilspecs)

`import_run`
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid | ja | |
| `connector` | text | ja | Code aus dem Anschlussregister |
| `source_id` | uuid | ja | Fremdschlüssel `source` |
| `mode` | text | ja | `file`, `fetch` |
| `file_name`, `file_sha256` | text | nein | nur bei `file` |
| `data_as_of` | timestamptz | ja | Dateidatum oder Zeitpunkt des Abrufs |
| `status` | text | ja | `running`, `succeeded`, `partial`, `failed` |
| `counts` | jsonb | ja | je Objektart `created`, `updated`, `unchanged`, `skipped`; dazu `issues` |
| `error` | text | nein | bei `failed` |
| `actor_kind` | text | ja | `cli`, `system` |
| `started_by` | uuid | nein | `app_user`, falls über die Oberfläche (später) |
| `started_at`, `finished_at` | timestamptz | ja, nein | |
| `last_progress_at` | timestamptz | ja | nach jedem abgeschlossenen Datensatz gesetzt |

Eindeutiger Teilindex auf `source_id` für `status = 'running'` (ein Lauf je Quelle, gleich über welchen Anschluss). Ein Lauf mit `last_progress_at` älter als 30 Minuten gilt beim nächsten Start als abgebrochen und wird `failed` mit `error = stale`; `api data unlock <source>` tut das sofort. Ein Abruflauf ist genau ein `data.fetch` Auftrag (bis zu 50 Datensätze); einen Prüfpfadeintrag `import.run` schreiben nur Befehle, Abrufläufe nicht (der Lauf selbst ist ihr Nachweis). `error` ist ein Code (etwa `file_unreadable`, `stale`, `database_unavailable`), nie ein Fehlertext mit Adressen.

`import_issue` (wird in einer eigenen Transaktion geschrieben, damit er ein Zurückrollen des Datensatzes überlebt): `id`, `import_run_id`, `source_record_id` (optional), `severity` (`warning`, `error`), `code`, `field` (optional), `raw_value` (optional, höchstens 500 Zeichen, nie aus Adressfeldern), `entity_type`, `entity_id` (optional), `created_at`. Index (`import_run_id`, `code`).

`source_record`
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid | ja | |
| `source_id` | uuid | ja | |
| `record_kind` | text | ja | etwa `fighter_pro`, `fighter_amateur`, `event`, `card_pdf`, `entity` |
| `external_id` | text | ja | Kennung in der Quelle |
| `entity_type`, `entity_id` | text, uuid | nein | zugeordnetes Objekt, sobald bekannt |
| `state` | text | ja | `mention` (nur als Verweis bekannt), `fetched` |
| `raw` | jsonb | nein | letzter Rohstand; leer bei `mention` |
| `raw_sha256` | text | nein | |
| `parser_version` | int | nein | Version des Lesers beim letzten Verarbeiten |
| `depth` | int | ja | 0 eigene Saat, 1 Gegner, 2 Gegner der Gegner |
| `priority` | int | ja | höher kommt zuerst (Teilspec Quellen und Abgleich) |
| `fetch_status` | text | ja | `pending`, `ok`, `not_found`, `blocked`, `error` |
| `fetch_error`, `attempts` | text, int | nein, ja | |
| `first_seen_run_id`, `last_seen_run_id` | uuid | ja | |
| `last_fetched_at`, `next_fetch_at` | timestamptz | nein | |
| `created_at`, `updated_at` | timestamptz | ja | |

| `listed_bout_ids` | uuid[] | nein | Kämpfe, die im neuesten Rohstand dieses Profils stehen (für „kommend“, AC-6) |

Eindeutig (`source_id`, `record_kind`, `external_id`). Indizes (`source_id`, `fetch_status`, `next_fetch_at`), (`entity_type`, `entity_id`), GIN auf `listed_bout_ids`. `raw_sha256`, `parser_version`, `listed_bout_ids` und `last_seen_run_id` werden in derselben Transaktion wie die Angaben des Datensatzes geschrieben; scheitert sie, bleibt der alte Stand, und der nächste Lauf verarbeitet den Datensatz wieder. Für die 13 Personen in beiden Listen gibt es zwei Rohdatensätze (`fighter_pro`, `fighter_amateur`), beide behalten ihren Rohstand und schreiben ihre Angaben. Bei der Deutschlanddatei ist jedes Profil ein Rohdatensatz; Kämpfe und Events sind Teil davon und bekommen nur ihr `external_ref` (Spec 0002).

`connector_state`: `connector` (Primärschlüssel), `paused_until`, `pause_reason`, `last_request_at`, `requests_day` (Datum), `requests_today`, `cursor` (jsonb), `updated_at`.

**Lauf Zustände**: `running` → `succeeded` (keine Fehler) | `partial` (mindestens ein `record_failed`) | `failed` (Datei unlesbar, Datenbank weg, `stale`).

### Anschluss `boxrec_file`

Akzeptiert ein JSON Objekt mit Listen unter Schlüsseln, die auf `_pro` oder `_amateur` enden (etwa `germany_pro`, `usa_amateur`), und optional `meta.date`. Fehlt `meta.date`, bricht der Befehl ab, außer `--as-of <datum>` ist gesetzt. Ein Profil ohne `boxer_id` oder `name` wird übersprungen (`profile_invalid`). Taucht dieselbe `boxer_id` in derselben Liste zweimal auf, zählt der letzte Eintrag (`duplicate_profile`). Zusätzlich liest `api data import boxrec_ids <datei>` eine Liste von Kennungen (wie deine `*_MISSING_IDS.json`) und legt sie als `mention` mit Tiefe 0 für den Abruf an.

Leere Werte: Ein Feld, das fehlt oder `null` ist, schreibt keine Angabe; wird ein vorher gefüllter Wert leer, entsteht ebenfalls keine Angabe (das Fehlen in der Quelle ist kein Beleg). Ein Datensatz wird mit `--force` oder bei neuer `parser_version` auch bei gleicher Prüfsumme neu verarbeitet.

Kennungen: `boxer_id` ist dieselbe Person für Profi und Amateur (`record_kind` `fighter_pro` oder `fighter_amateur`, beide zeigen auf denselben Kämpfer; `external_ref` mit `external_id = boxer_id`). Event: Zahl aus `event_url` (`/en/event/960008` → `960008`). Kampf: `"<event>:<kleinere boxer_id>:<größere boxer_id>"` (Kennungen als Zahlen verglichen), ohne Gegner `"<event>:<boxer_id>:tba"`. Wird der Gegner eines `tba` Kampfes bekannt und gibt es den Kampf des Paares noch nicht, ersetzt der Import die Kennung; gibt es ihn schon, wandern Angaben, Zeilen und `external_ref` des `tba` Kampfes zu ihm, und der `tba` Kampf wird gelöscht (als angesetzter Kampf ohne Gegner hat er weder Videos noch Läufe; hat er doch welche, entsteht stattdessen ein Abgleichsvorschlag der Art `bout`). Gegner: Zahl aus `opponent_url`, Status aus dem Pfad (`box-pro` → `pro`, `box-am` → `amateur`).

**Abbildung der Profilfelder**
| Feld in der Datei | Ziel |
|---|---|
| `name` | Angabe `display_name` (vereinheitlicht) |
| `birth_name` | `fighter_alias` Art `birth_name` |
| `alias` | `fighter_alias` Art `nickname` |
| `sex` | Angabe `sex` (`male`, `female`); leer ergibt keine Angabe |
| `birth_date` | Angabe `birth_date` |
| `age` | Angabe `age_as_of` `{age, as_of: meta.date}` |
| `nationality` | Angabe `nationality` (ISO alpha 2) |
| `residence`, `birth_place` | gleichnamige Angaben |
| `stance` | Angabe `stance` |
| `height`, `reach` | Angaben `height_cm`, `reach_cm` |
| `debut` | Angabe `debut_date` |
| `division` | nur bei Profis: Angabe `division_weight_class_id` über die Aliase der Profi Gewichtsklassen (ein Test bildet alle Profiwerte der Datei ab: `Light`, `Super Light`, `Welter`, `Super Welter`, `Middle`, `Super Middle`, `Light Heavy`, `Cruiser`, `Heavy`, `Super Feather`); bei Amateuren nur Rohstand |
| `wins`, `losses`, `draws`, `ko_wins`, `ko_losses`, `bouts` | Angabe `record` (fehlende Teile `null`) |
| `type` | Angabe `status`: `both`, wenn für dieselbe Kennung Rohdatensätze `fighter_pro` und `fighter_amateur` mit Profil (`state = fetched`) existieren, gleich aus welchem Lauf; sonst `pro` oder `amateur` |
| `career`, `last_fight_date`, `rounds_total`, `ko_pct`, `ranking_global`, `ranking_country`, `profile_url` | nur Rohstand (deine Entscheidung: Ranglisten und KO Quote rechnet BoxingGPT selbst) |

**Abbildung je Kampfeintrag**
| Feld | Ziel |
|---|---|
| `date` | Angabe `bout.date`; Event `date`, wenn das Event neu ist |
| `opponent`, `opponent_id`, `opponent_url` | Gegner als Kämpfer; nur wenn er neu ist, entstehen `mention` (Tiefe Elternteil plus 1) und die Angaben `display_name` und `status` aus dem Pfad; einen bestehenden Kämpfer ändert eine Erwähnung nie |
| `opponent_record` | `lineup`: `record_before` des Gegners |
| `weight`, `opponent_weight` | Profi: `lineup` `weigh_in_kg` je Kämpfer; widersprechen sich die beiden Einträge eines gespiegelten Kampfes, gilt für jeden Kämpfer das Gewicht aus seinem eigenen Profil (`weight`), Hinweis `mirror_mismatch`. Amateur: sind beide gleich und liegen höchstens 0,3 kg an einer Klassengrenze, die am Kampftag gilt, wird es die Angabe `weight_class_id`; sonst `weigh_in_kg`. „Höchstens 0,3 kg an“ heißt: Grenze minus 0,3 bis Grenze. Ist das Geschlecht beider unbekannt und passt die Grenze zu Männer und Frauenklassen (60, 65, 70, 75, 80), gibt es keine Klasse, außer der Eventname nennt „Women“, „Frauen“ oder „Female“ |
| `result` | Angabe `result` laut Ergebnistabelle; `VS` ergibt kein Ergebnis |
| `rounds` | `result.end_round`, Angaben `scheduled_rounds`, `scheduled_round_length_s` |
| `location` | Event `city`, `venue`, `country` nach den Ortsregeln |
| `event` | Profi: Titel, Notiz oder verworfen nach den Textregeln. Amateur: Event `name`. Event Felder (`date`, `name`, `city`, `venue`, `country`, `kind`) werden aus jedem Eintrag als Angaben geschrieben; gleiche Werte erzeugen keine neue Angabe |
| `referee` | `bout_official` Platz 0, `name_as_listed`; nennt der gespiegelte Eintrag einen anderen Namen, bleibt der erste, Hinweis `mirror_mismatch` |
| `event_url` | Event Kennung; Event `kind`: aus der Profiliste `pro_card`, aus der Amateurliste `amateur_tournament`, wenn ein Eventname vorliegt, sonst `amateur_card`; erscheint ein Event in beiden Listen, gilt `pro_card` |

**Aufstellung**: `{corners_known: false, fighters: [{fighter_id, corner: null, weigh_in_kg, record_before}, …]}`. Beim Schreiben ergänzt der Import fehlende Teile aus der neuesten `lineup` Angabe derselben Quelle für denselben Kampf (der gespiegelte Eintrag liefert die Werte des anderen Kämpfers), statt sie zu leeren. Ergebnis: `winner_fighter_id` ist beim Präfix `W` der Profilkämpfer, bei `L` der Gegner, bei `D` und `NC` leer.

### Ergebniscodes

| Code (nach dem Präfix `W`, `L`, `D` oder `NC`) | `method` |
|---|---|
| `KO` | `ko` |
| `TKO` | `tko` |
| `RTD`, `RET` | `rtd` |
| `UD`, `MD`, `SD`, `PTS` | `ud`, `md`, `sd`, `pts` |
| `DQ` | `dq` |
| `TD`, `TD-S` | `td` |
| `RSC`, `RSCH`, `RSCOS` | `rsc` |
| `RSCI` | `rsci` |
| `WO` | `wo` |
| `NC-NC` | `nc` |
| `?` | `unknown`, ohne Sieger, Kampf gilt als `completed` |
| `VS` | kein Ergebnis, Status `scheduled` |

Sieger: `W` der Profilkämpfer, `L` der Gegner, auch bei `WO` und `DQ`; `D` und `NC` ohne Sieger, Methode bleibt. `method_as_listed` speichert den Code wie gelistet. Bei Abbruch und Aufgabe ist `end_round` die Zahl vor dem Schrägstrich; bei Punktentscheidungen ebenso. `end_time_s` liefert die Datei nicht (bleibt leer, Teilspec Vergleichsdaten).

### Vereinheitlichung der Rohtexte

| Feld | Regel | Hinweis bei Fehler |
|---|---|---|
| Alle Texte | vor jeder Regel geschützte Leerzeichen zu Leerzeichen, Leerraum zusammenfassen, außen kürzen | |
| Namen | einen Stern am Ende entfernen (Rohstand behält ihn), Schreibweise bleibt | |
| Größe, Reichweite | Zentimeterzahl hinter dem Schrägstrich; nur Zoll vorhanden: mal 2,54, gerundet | `height_unreadable`, `reach_unreadable` |
| Gewicht | Muster Zahl plus optional `¼`, `½`, `¾` plus `lb`; mal 0,45359237, auf 0,1 kg gerundet | `weight_unreadable` |
| Runden | Muster `<ende>/<angesetzt>` mit optional `x<minuten>` oder `x<sekunden>s`; `?` als Ende heißt unbekannt; Ende größer als angesetzt: Ende leer | `rounds_unreadable`, `rounds_inconsistent` |
| Datum | `JJJJ-MM-TT`; ungültig: Kampf übersprungen | `date_invalid` |
| Nationalität | englischer oder deutscher Ländername zu ISO alpha 2 über eine eingebaute Ländertabelle (Crate `domain`) | `country_unknown` |
| Ort | Teile an Kommas trennen, doppelte Teile entfernen. Erster Teil `Berlin` oder `Hamburg`: Land `DE`, Stadt gleich dem ersten Teil, zweiter Teil ist der Stadtteil (verworfen), Rest Halle. Erster Teil sonst ein deutsches Bundesland (Tabelle mit englischer und deutscher Schreibweise, `Bremen` eingeschlossen): Land `DE`, zweiter Teil Stadt, Rest Halle; nur das Bundesland: Land `DE`, keine Stadt. Sonst: drei oder mehr Teile ergeben Region, Stadt, Halle; zwei Teile Stadt, Halle; einer Stadt. Land nur, wenn ein Teil ein bekannter Ländername ist, sonst leer (nie geraten) | |

**Texte im Feld `event` bei Profikämpfen** (vorher Leerraum zusammenfassen)
1. „scheduled bouts subject to change“: verwerfen.
2. Beginnt mit „view on“: Notiz (Senderhinweis).
3. Enthält ein Verbandskürzel aus der Liste als ganzes Wort mit genauer Groß und Kleinschreibung (`WBO`, `WBA`, `WBC`, `IBF`, `IBO`, `WBF`, `WBU`, `GBC`, `GBU`, `UBO`, `UBF`, `GBA`, `IBU`, `BDB`, `EBU`, `EBA`, `WBFed`, `WIBF`) oder einen vollen Verbandsnamen aus der Namenstabelle (etwa „World Boxing Union“ → `WBU`, „Global Boxing Council“ → `GBC`, „Universal Boxing Organization“ → `UBO`, „Universal Boxing Federation“ → `UBF`, „German Boxing Association“ → `GBA`, „World Boxing Organization“ → `WBO`; Tabelle als Konstante, beim Bau aus allen Werten der Datei vervollständigt): Titelzeile. `status = vacant`, wenn der Text mit „vacant“ beginnt, sonst `unknown`. Art: „Youth“ → `youth`, „interim“ → `interim`, „World“ → `world`, „Inter-Continental“, „Intercontinental“, „European“, „Continental“ → `continental`, „International“ → `regional`, „German“ oder ein Ländername → `national`, sonst `other`. Ein Zusatz „(supervisor: …)“ wird abgetrennt und eine Notiz. Der Verband wird über das Kürzel einer Organisation der Art `sanctioning_body` zugeordnet (Startliste aus der Kürzelliste).
4. Sonst: Notiz.

**Altersklasse aus dem Eventnamen** (nur Amateurkämpfe; Wortgrenzen, ohne Groß und Kleinschreibung; Liste als Konstante mit Versionsnummer)
| Treffer | Klasse |
|---|---|
| `U15`, `Kadetten`, `Cadet`, `Cadets`, `Schoolboy`, `Schoolgirl`, `Schüler` | `u15` |
| `U17`, `Junior`, `Juniors`, `Junioren`, `Juniorinnen` | `u17` |
| `U18`, `U19`, `Youth`, `Jugend` | `u19` |
| `Elite`, `U21`, `U22`, `U23`, `Olympic` | Elite |

Altersmarken werden mit optionalem Bindestrich oder Leerzeichen erkannt (`U-19`, `U 19`, `U19`; in der Datei kommen `U-19`, `U-17`, `U-18`, `U-21`, `U-22`, `U-23` und die Formen ohne Bindestrich vor). `U18` zählt vorsichtshalber als `u19`, weil es 17jährige einschließt.

Die Klassen `u15`, `u17`, `u19` ergeben die Regelwerke `amateur_u15`, `amateur_u17`, `amateur_u19` (Spec 0002a). Mehrere Jugendtreffer: die jüngste Klasse. Ein Jugendtreffer schlägt jeden Elitetreffer. Kein Treffer: `amateur_default`. Elite ergibt `amateur_elite_women`, wenn der Eventname „Women“, „Frauen“ oder „Female“ enthält oder beide Kämpfer `female` sind, sonst `amateur_elite_men`. Die Angabe `ruleset_id` nimmt die neueste Version des Codes mit `valid_from` vor oder am Kampftag (Spec 0002).

### Amateur Gewichtsklassen (Startdaten)

Zeilen in `weight_class` (Spec 0002) mit `level = amateur`, `discipline = boxing`, `valid_from = 2025-01-01`, `source_name = World Boxing`; Name ist die Obergrenze in Kilogramm.
- Männer: 50, 55, 60, 65, 70, 75, 80, 85, 90, über 90.
- Frauen: 48, 51, 54, 57, 60, 65, 70, 75, 80, über 80.

Die Frauenklassen 65 und über 80 sind nur über Ausschreibungen belegt (die Regeln vom November 2024 nennen über 81); beim Bau gegen die aktuellen Wettkampfregeln prüfen. Ältere Klassen (AIBA bis 2024) kommen mit dem Anschluss für Verbandsergebnisse; bis dahin bekommen Amateurkämpfe vor 2025 keine Klasse, sondern das Gewicht wie gelistet.

### Ringrichter zu Personen (`data.link_people`, nach jedem Lauf)

Der Befehl `api data import` führt diesen Schritt am Ende selbst aus; nach Abrufen reiht der Datenworker ihn als Auftrag ein.


Name vereinheitlicht und gefaltet (Akzente entfernt, `ß` → `ss`, Kleinschreibung). Gibt es Personen mit gleichem gefaltetem Namen: der Platz bekommt die älteste davon. Sonst wird eine neue Person angelegt (Prüfpfad `person.create`, `actor_kind = system`) und zugeordnet; hat eine bestehende Person eine Ähnlichkeit ab 0,8 (Trigramm), entsteht zusätzlich ein Abgleichsvorschlag der Art `person` zwischen beiden. Der Schritt ist wiederholbar (ein schon zugeordneter Platz bleibt) und läuft unter der Laufsperre der Quelle. Er ersetzt die frühere Regel aus Spec 0002, dass Personen nie aus einem bloßen Namen entstehen (dort geändert).

### API surface (Seitenregel aus Spec 0002)

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/import-runs` | GET | `status`, `cursor`, `limit` | `id`, `label`, `mode`, `status`, `started_at`, `finished_at`, `counts` | angemeldet | |
| `/api/v1/import-runs/{id}` | GET | | Lauf plus Hinweise je Code mit Anzahl | angemeldet | 404 |
| `/api/v1/import-runs/{id}/issues` | GET | `code`, `cursor`, `limit` | `severity`, `code`, `field`, `raw_value`, `entity_type`, `entity_id` | angemeldet | 404 |

Sortierung der Läufe nach `started_at` absteigend, `id`; Hinweise nach `created_at`, `id`. Kein Feld nennt Quelle, Anschlusscode oder Adresse. Befehle siehe Sammelspec.

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Import | `retrieved_at` jeder Angabe | `meta.date` der Datei (00:00 UTC) oder `--as-of` |
| Import | Stufe | Standard der Quellart `database` → `public_source_verified` |
| Import | Kämpferkennung | `boxer_id`, `opponent_id` über `external_ref` (`source = boxrec`) |
| Import | Kampfkennung | `event_url` Zahl plus beide `boxer_id` (oder `tba`) |
| Import | Tiefe eines Gegners | Tiefe des Profils plus 1 |
| Import | Rot und blau | kleinere `fighter.id` ist Rot (Aufstellung ohne Eckenwissen) |
| Import | Sieger | Präfix des Ergebniscodes relativ zum Profilkämpfer |
| Import | Regelwerk | Wortliste (Amateur) oder Geschlecht (Profi), Version nach Kampftag |
| Import | Klassengrenze Amateur | `weight_class` mit `level = amateur`, gültig am Kampftag |
| Import | neu, geändert, unverändert | Vergleich mit `source_record.raw_sha256` und der neuesten Angabe derselben Quelle |
| Lauf anzeigen | `label` | Anschlussregister |
| Kommende Kämpfe | Liste | `bout.status = scheduled` und `bout.date` ab heute (Spec 0002) |

### Key invariants
- Je Quelle, Rohdatensatzart und Kennung genau ein `source_record`; je Quelle höchstens ein laufender Lauf.
- Anlegen von Kämpfern, Events und Kämpfen über `INSERT … ON CONFLICT` auf den Kennungen; bei einer Eindeutigkeitsverletzung wird der Datensatz einmal wiederholt. Kämpfer werden in der Reihenfolge ihrer `id` gesperrt.
- Ein unveränderter Rohdatensatz mit gleicher `parser_version` erzeugt keine Angabe.
- Eine Angabe entsteht nur, wenn sich der vereinheitlichte Wert gegenüber der neuesten Angabe derselben Quelle für dieses Feld ändert.
- Kein Hinweis und keine API Antwort enthält Quellennamen oder Quelladressen. Die Endpunkte nutzen eigene Antworttypen ohne Felder für Quelle, Fundstelle, Dateiname oder Fehlertext; ein Vertragstest durchläuft das OpenAPI Schema und echte Antworten aller Endpunkte nach Schlüsseln wie `source`, `source_ref`, `url` (außer Kämpferlinks) und nach den Zeichenfolgen `boxrec`, `wikidata`, `http`.
- Ein Datensatz wird ganz oder gar nicht geschrieben (eine Transaktion).

### Security model
Befehle nur mit Zugang zur Datenbank (`DATABASE_URL` in `.env.local`); jeder schreibende Befehl steht im Prüfpfad. HTTP Endpunkte nur für angemeldete Nutzer (`admin`, `analyst`), nur lesend. Rohdaten enthalten personenbezogene Daten auch Minderjähriger; sie bleiben intern und verlassen das Backend nie über die API.

### Critical test scenarios
- Happy path: die Deutschlanddatei einspielen ergibt die Zahlen aus AC-1; zweiter Lauf zählt alles als unverändert, verifies **AC-1**, **AC-2**, **AC-5**.
- Neuere Datei: eine Datei mit einem geänderten Gewicht und einem fehlenden Kampf schreibt genau eine neue Angabe und lässt den Kampf stehen, verifies **AC-2**.
- Gespiegelter Kampf: beide Einträge ergeben einen Kampf mit Gewicht und Bilanz beider Kämpfer, kein Widerspruch, verifies **AC-12**.
- Rohtext: Tabellengetriebene Tests für jedes Muster aus der Datei (`5′ 10½″ / 179cm`, `169¾lb`, `?/3x2`, `3/3x90s`, `4/3`, `W-TD-S`, `L-RSCOS`, `?`), verifies **AC-3**, **AC-4**.
- Altersklasse: „Brandenburg Youth Cup“ → `u19`; „German U23 Championships“ → Elite; „Elite Youth Mixed“ → `u19`; „Chemnitzer Tournament“ → `amateur_default`, verifies **AC-8**.
- Titel: „vacant BDB German Middle“ ergibt Titel `national`, `vacant`; „WBO World Cruiser (supervisor: Istvan Kovacs)“ ergibt Titel `world` plus Notiz, verifies **AC-7**.
- Angesetzt ohne Gegner: erst `tba`, eine spätere Datei mit Gegner ergänzt denselben Kampf, verifies **AC-6**.
- Fehler: ein Profil mit kaputtem Wert, der in der Datenbank scheitert, wird zurückgerollt, Lauf `partial`, zweiter Lauf schreibt es, verifies **AC-11**.
- Gleichzeitig: `boxrec_file` Start während eines `boxrec_web` Laufs endet mit Code 3; `api data unlock boxrec` beendet einen hängenden Lauf, verifies **AC-11**.
- Zurückziehen: Lauf mit falschem `--as-of` zurückziehen ergibt wieder die alten Werte, verifies **AC-13**.
- Kommend: angesetzter Kampf verschwindet aus dem neuesten Profil beider Kämpfer und fällt aus der Liste der kommenden Kämpfe, bleibt aber gespeichert, verifies **AC-6**.
- Altersmarken: alle Eventnamen der Datei mit `U-19`, `U-18`, `U-17`, `Youth`, `Junior` ergeben Jugendklassen; Zählung je Klasse als Sollwert, verifies **AC-8**.
- Sichtbarkeit: keine Antwort der drei Endpunkte enthält `boxrec` oder eine Adresse, verifies **AC-10**.

## Build plan

Slice 1 (Durchstich, nach den Stammdaten aus Spec 0002):
1. Migration `import_run`, `import_issue`, `source_record`, `connector_state`; Startzeilen in `source` (Sammelspec) und Amateur Gewichtsklassen, satisfies **AC-5**, **AC-11**
2. Crate `ingest`: Anschlussregister, Ablauf in fünf Schritten mit Transaktion je Datensatz, Zählung, Laufsperre, satisfies **AC-2**, **AC-11**
3. Vereinheitlichung: Namen, Größe, Gewicht, Runden, Datum, Länder und Bundesländertabellen, Ergebniscodes, mit Tabellentests aus der Datei, satisfies **AC-3**, **AC-4**
4. Anschluss `boxrec_file` und `boxrec_ids`: Profile, Kämpfe, Events, Gegner, Aufstellung mit Ergänzung, Titel und Notizen, Altersklasse, Regelwerk, satisfies **AC-1**, **AC-6**, **AC-7**, **AC-8**, **AC-12**
5. Befehle `api data import`, `api data claims`, `api data unlock`, `api data revert-run`; `data.link_people` für Ringrichter, satisfies **AC-1**, **AC-9**, **AC-11**, **AC-13**
6. Endpunkte der Importläufe und Ansicht 12.7 (Teil Läufe), satisfies **AC-10**
7. Abnahme: Deutschlanddatei einspielen und Zahlen aus AC-1 prüfen, satisfies **AC-1**, **AC-2**
