# 0002b. Datenmodell

## Summary

Das Datenmodell speichert Kämpfer, Personen, Organisationen, Events, Kämpfe, Ergebnisse, Titel, Offizielle und Punktzettel. Einzelne öffentliche Fakten kommen als Angaben mit Quelle und Vertrauensstufe herein; angezeigt wird die vertrauenswürdigste, Widersprüche landen in einer Prüfliste. Videos hängen über die Arbeitskopie an Kämpfen, jede Analyse ist ein eigener Lauf mit unveränderlichen Ereignissen. Ein Kampf gilt nur als Ü18, wenn beide Kämpfer nachweislich volljährig sind; im Zweifel gibt es darauf auf unserer Plattform keine Wetten.

**Geändert am 29.10.2026** durch [Spec 0003](../0003-kaempferdaten/index.md): Aufstellung mit Kämpfern statt Ecken, Altersangaben als Geburtszeitraum, Altersregel nur für unsere eigenen Märkte, Quellen nur intern, neue Quellarten und Vergleichsfelder.

## Requirements

**User stories**:
- Als Analyst will ich jeden Kämpfer und jeden Kampf genau einmal im System haben, egal aus wie vielen Quellen sie kommen.
- Als Analyst will ich zu jeder Angabe sehen, woher sie stammt und wie vertrauenswürdig sie ist.
- Als System will ich zu jedem erkannten Ereignis Kampf, Video, Zeitpunkt und Runde kennen.
- Als Betreiber will ich sicher sein, dass auf unserer Plattform nie auf Kämpfe mit Minderjährigen gewettet wird.

**Acceptance criteria**:
- **AC-1**: Pro Quelle ist eine externe Kennung eindeutig; ein erneuter Import mit derselben Kennung ergänzt Angaben am bestehenden Kämpfer, Kampf, Event, Person oder Organisation statt eine Dublette anzulegen. Ein Kampf, den die Quelle aus Sicht beider Kämpfer listet, entsteht genau einmal.
- **AC-2**: Zwei Kämpfer, Personen oder Organisationen lassen sich zusammenführen: alle Verweise, Angaben und externen Kennungen wandern zum Ziel, der alte Datensatz zeigt auf das Ziel (`merged_into`, immer nur eine Stufe), offene Prüfeinträge des alten Datensatzes werden geschlossen, der Vorgang steht im Prüfpfad; Abfragen nach dem alten Datensatz liefern das Ziel. Stehen beide Kämpfer im selben Kampf, wird mit 409 abgelehnt. Seit Spec 0009 wandern auch `account_claim` und `bout_participation_request` mit; treffen zwei bestätigte Ansprüche auf einen Kämpfer aufeinander, bleibt der ältere, der andere wird `pending` mit `contested`.
- **AC-3**: Jeder einzelne öffentliche Fakt (Feldregister unten) wird als `claim` mit Quelle, Abrufzeit und Vertrauensstufe gespeichert und nie überschrieben; zusammengehörige Werte (Ergebnis, Punktzettel eines Richters) sind eine gemeinsame Angabe.
- **AC-4**: Der angezeigte Wert eines Feldes ist die Angabe mit der höchsten Vertrauensstufe, bei Gleichstand der Quelle mit dem höheren Grundvertrauen, dann die neueste; eine leere Angabe schlägt nie eine nicht leere. Weichen die Werte der am höchsten eingestuften Angaben voneinander ab, ist das Feld als umstritten markiert und hat einen offenen Prüfeintrag; kommt später eine eindeutig höher eingestufte Angabe, schließt er sich automatisch.
- **AC-5**: Jedes erkannte Ereignis zeigt auf Kampf, Video (Arbeitskopie), Analyselauf, Videozeit in Sekunden, Runde und Rundenzeit; Ereignisse werden nach dem Schreiben nie geändert.
- **AC-6**: Ein Kampf ist auf unserer Plattform wettfähig (`adult_eligible`), wenn beide Teilnehmer `adult_verified` sind; sonst gibt es keine Märkte. Regeln stehen unter Altersstatus; die Altersklasse `unknown` und jeder Hinweis auf unter 18 schließen Wetten aus. Öffentliche Seiten, API und Datenfeed zeigen auch Jugendkämpfe und geben Altersstatus und `adult_eligible` nur als Information mit.
- **AC-7**: Ringrichter und Punktrichter haben feste Plätze am Kampf; eine Person ist nur zugeordnet, wenn bekannt. Punktzettel hängen am Richterplatz, nennen Punkte je Kämpfer und funktionieren auch ohne Person; Richter einer Quelle werden über den Namen den Plätzen zugeordnet, bevor sie gespeichert werden. Auch reine Endsummen je Richter lassen sich speichern.
- **AC-8**: Ein Kampf kann null, einen oder mehrere Titel tragen (Titelverband falls bekannt, Titel wie gelistet, Art, Status).
- **AC-9**: Ein Video löschen bricht laufende Analysen dieses Videos ab und entfernt Original, Arbeitskopie, Clips, Bildausschnitte und Posedaten aus dem Speicher; Ereignisse, Statistik, Ergebnisse und alle anderen öffentlichen Fakten bleiben, die Ereignisse tragen danach `evidence_available = false`; der Vorgang steht im Prüfpfad.
- **AC-10**: Pro Kampf gibt es höchstens ein Hauptvideo (`is_primary`); Statistik und Prognose nutzen nur dessen aktuellen Analyselauf. Videos lassen sich über die API mit Kämpfen verknüpfen, als Hauptvideo setzen und Läufe festhalten.
- **AC-11**: Kämpfer, Kämpfe und Events lassen sich seitenweise (Cursor) auflisten und filtern; die Suche `q` findet Kämpfer über Namen und Aliase ohne Groß und Kleinschreibung; Einzelabrufe liefern die aufgelösten Werte samt Vertrauensstufe und Umstritten Markierung je Feld; die Quelle bleibt intern und ist nur über die Befehle aus Spec 0003 sichtbar.
- **AC-12**: Die Bilanz eines Kämpfers kommt aus der Angabe `record`, wenn vorhanden, sonst aus seinen abgeschlossenen Kämpfen; die Antwort nennt, woher (`record_source`).

## Decision

**Chosen option**: Angaben mit Herkunft (`claim`) für einzelne Fakten über ein festes Feldregister, Beziehungen als Zeilen mit Quelle und natürlichem Schlüssel, aufgelöste Werte in den Stammtabellen, unveränderliche Ereignisse je Analyselauf, Altersstatus beim Lesen berechnet.

**Implementation skills**: `postgres` (`timescale/pg-aiguide`, `~/.claude/skills/postgres/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`) · `neon-postgres` (`neondatabase/agent-skills`, `~/.claude/skills/neon-postgres/`) · `axum-web-framework` (`manutej/luxor-claude-marketplace`, `~/.claude/skills/axum-web-framework/`)

## Feature design

### Herkunft der Angaben

**Grundsatz**: Einzelne Fakten werden als `claim` angegeben und aufgelöst. Beziehungen mit mehreren Einträgen (Titel, Offizielle, Aliase, Links, Verein, externe Kennungen, Notizen) sind Zeilen mit `source_id` und natürlichem Schlüssel; sie werden direkt geschrieben und über den Schlüssel entdoppelt, nicht aufgelöst.

**Vertrauensstufen** (aufsteigend): `model_inferred` < `self_reported` < `promoter_confirmed` < `public_source_verified` < `official`. Standard je Quellart: `model` → `model_inferred`, `fighter` → `self_reported`, `promoter` → `promoter_confirmed`, `database`, `media` und `bookmaker` → `public_source_verified`, `federation` und `commission` → `official`, `manual` → `official`. Ein Import darf die Stufe nur senken, nie anheben.

`source`: `id`, `code` (eindeutig: `boxrec`, `wikidata`, `dbv`, `promoter`, `fighter`, `boxinggpt_model`, `manual`), `kind` (`database`, `federation`, `commission`, `promoter`, `fighter`, `model`, `manual`, `media`, `bookmaker`), `base_trust` (0 bis 100; `manual` = 100; Startwerte in Spec 0003), `license_status` (`licensed`, `open`, `unclear`), `notes`.

`claim` (nur anhängen)
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid | ja | |
| `entity_type` | text | ja | `fighter`, `person`, `organization`, `event`, `bout` (Check) |
| `entity_id` | uuid | ja | ohne Fremdschlüssel (wechselnde Zieltabellen) |
| `field` | text | ja | aus dem Feldregister |
| `value` | jsonb | ja | Typ laut Feldregister; `null` heißt „Quelle hat keinen Wert“ |
| `source_id` | uuid | ja | |
| `source_ref` | text | nein | Adresse oder externe Kennung |
| `retrieved_at` | timestamptz | ja | vom Import geliefert (Ausnahme zur `now()` Regel) |
| `verification` | text | ja | Vertrauensstufe |
| `import_run_id` | uuid | nein | Lauf aus Spec 0003; der Fremdschlüssel kommt mit dessen Migration |
| `submitted_by` | uuid | nein | Konto, das die Angabe eingetragen hat (Kämpfer oder Veranstalter, Spec 0009); leer bei Importen und nach Löschung des Kontos |
| `created_by` | uuid | nein | `app_user` bei manueller Angabe |
| `created_at` | timestamptz | ja | |
| `retracted_at` | timestamptz | nein | gesetzt, wenn ein Lauf zurückgezogen wird (Spec 0003); zurückgezogene Angaben zählen nie |

Index auf (`entity_type`, `entity_id`, `field`). Pro Quelle zählt die neueste Angabe eines Feldes (`retrieved_at`, dann `created_at`, dann `id`).

**Feldregister** (Konstante im Crate `domain`: Objekt, Feld, JSON Typ, Zielspalte). Ein unbekanntes Feld oder ein falscher Typ wird mit 422 abgelehnt. Gleichheit ist jsonb Gleichheit normalisierter Werte (Normalisieren ist Aufgabe von Spec C).

| Objekt | Feld | Typ | Ziel |
|---|---|---|---|
| `fighter` | `display_name`, `residence`, `birth_place`, `nationality` | Text | gleichnamige Spalte |
| `fighter` | `sex`, `stance`, `status` | Aufzählung | Spalte |
| `fighter` | `birth_date`, `debut_date` | Datum | Spalte |
| `fighter` | `birth_year` | Zahl | Spalte (für Ratings; Geburtszeitraum für den Altersstatus) |
| `fighter` | `age_as_of` | `{age, as_of}` | keine Spalte; Geburtszeitraum für den Altersstatus |
| `fighter` | `height_cm`, `reach_cm` | Zahl | Spalte |
| `fighter` | `division_weight_class_id` | uuid | Spalte |
| `fighter` | `record` | `{wins, losses, draws, ko_wins, ko_losses, bouts}` | Spalte `record` (jsonb) |
| `person` | `name`, `country` | Text | Spalte |
| `organization` | `name`, `country`, `kind` | Text, Aufzählung | Spalte |
| `event` | `name`, `date`, `start_at`, `timezone`, `venue`, `city`, `country`, `promoter_id`, `kind`, `cancelled` | passend | Spalte |
| `bout` | `date`, `ruleset_id`, `weight_class_id`, `contracted_weight_kg`, `scheduled_rounds`, `scheduled_round_length_s`, `card_order`, `cancelled` | passend | Spalte |
| `bout` | `lineup` | `{corners_known, fighters: [{fighter_id, corner, weigh_in_kg, record_before}]}` | `bout_participant` |
| `bout` | `result` | `{method, winner_fighter_id, end_round, end_time_s, method_as_listed}` | `bout_result` |
| `bout` | `scorecard.<platz>` | Liste `[{round, fighter_id, score, deduction}]` | `scorecard_round` |
| `bout` | `scorecard_total.<platz>` | Liste `[{fighter_id, total}]` | `bout_official.total_red`, `total_blue` |
| `bout` | `punch_stats.<anbieter>`, `knockdowns`, `closing_odds.<anbieter>` | siehe Spec 0003c | `bout_punch_stat`, `bout_knockdown`, `bout_closing_odds` (Spec 0003) |

**Auflösung**: Bei jeder neuen Angabe bestimmt der Auflöser in derselben Transaktion den Feldwert neu (Reihenfolge nach AC-4) und schreibt ihn in die Zielspalte.

**Ergänzen statt Widerspruch** (zusammengesetzte Angaben wie `result`, `lineup`, `scorecard_total`): Teilfelder, die die gewinnende Angabe leer lässt, füllt der Auflöser aus der nächsthöheren Angabe, die in allen gemeinsam gefüllten Teilfeldern übereinstimmt. Ein Widerspruch entsteht nur, wenn gemeinsam gefüllte Teilfelder abweichen (Beispiel: `tko` in Runde 3 ohne Zeit und `tko` in Runde 3 mit 1:34 ergeben ein Ergebnis mit Zeit, keinen Widerspruch).

**Aufstellung und Ecken**: Zusammengesetzte Angaben nennen Kämpfer über `fighter_id`, nie über Ecken; Ecken stehen nur in `lineup`. Für die Ecken zählt die höchste `lineup` Angabe mit `corners_known = true`, sonst die höchste überhaupt; ohne Eckenwissen ist Rot der Kämpfer mit der kleineren `fighter.id`. Gewicht und Bilanz je Kämpfer kommen aus der höchsten Angabe, die diesen Kämpfer mit Wert nennt. Zwei Aufstellungen widersprechen sich, wenn ihre Kämpferpaare verschieden sind, oder, wenn beide `corners_known = true` haben, ihre Ecken; eine Aufstellung mit nur einem Kämpfer (Gegner unbekannt) ist kein Widerspruch zu einer vollständigen, die diesen Kämpfer enthält, sondern wird von ihr ergänzt. Sobald für den Kampf ein Analyselauf oder eine Korrektur existiert, wechseln die aufgelösten Ecken nicht mehr von selbst: Eine Aufstellung, die die Ecken tauschen würde, legt einen Widerspruch am Feld `lineup` an, und erst dessen Lösung tauscht (Ereignisse behalten ihre Bildecken, die Zuordnung zu Kämpfern folgt der Aufstellung). Ändert sich die aufgelöste Aufstellung, löst der Auflöser Ergebnis, Punktzettel und Vergleichswerte des Kampfes in derselben Transaktion neu auf und erhöht `change_seq`. Weichen die Werte der höchsten Rangstufe ab, wird ein offener `conflict` angelegt; die Spalte zeigt dann die neueste dieser Angaben und das Feld gilt als umstritten.

`conflict`: `id`, `entity_type`, `entity_id`, `field` (eindeutig für `status = open`), `status` (`open`, `resolved`), `resolution` (`manual`, `superseded`, `merged`), `resolution_claim_id`, `resolved_by` (leer bei automatischer Lösung), `resolved_at`. Die beteiligten Angaben werden beim Lesen ermittelt (alle Angaben der höchsten Rangstufe mit abweichendem Wert), nicht gespeichert.

Lösen: `POST /api/v1/conflicts/{id}/resolve` schreibt immer eine neue Angabe mit Quelle `manual`, Stufe `official` und dem gewählten Wert; sie gewinnt durch `base_trust` 100. Kommt eine Angabe mit strikt höherem Rang, schließt sich der Eintrag mit `resolution = superseded`.

### Personen und Organisationen

`fighter`: `id`, `display_name` (Pflicht), `sex`, `birth_date`, `birth_year`, `debut_date`, `nationality` (ISO 3166 alpha 2), `stance`, `height_cm`, `reach_cm`, `status` (`pro`, `amateur`, `both`), `residence`, `birth_place`, `division_weight_class_id`, `record` (jsonb), `merged_into`, `created_at`, `updated_at`. Alle Felder außer `id`, `merged_into` und Zeitstempeln sind aufgelöst.

`fighter_alias` (`fighter_id`, `name`, `kind`: `birth_name`, `ring_name`, `nickname`, `spelling`, `script`, `source_id`; eindeutig `fighter_id`, `name`, `kind`), `fighter_link` (`fighter_id`, `kind`: `instagram`, `x`, `tiktok`, `youtube`, `website`, `url`, `source_id`; eindeutig `fighter_id`, `url`), `fighter_portrait` (`fighter_id`, `media_asset_id`, `license`: `fighter_provided`, `promoter_provided`, `licensed`, `approved_by`, `approved_at`; nur mit Lizenz angezeigt).

`person` (Ringrichter, Punktrichter, Trainer): `id`, `name`, `country`, `merged_into`, `created_at`. Personen entstehen manuell oder über den Namensabgleich für Ringrichter und Punktrichter aus Spec 0003 (geändert am 29.10.2026).

`organization`: `id`, `kind` (`promoter`, `federation`, `commission`, `sanctioning_body`, `club`, `gym`), `name`, `country`, `merged_into`, `created_at`.

`fighter_affiliation`: `fighter_id`, `organization_id` oder `person_id`, `role` (`club`, `gym`, `coach`, `promoter`), `valid_from`, `valid_to`, `source_id`.

`external_ref`: `entity_type`, `entity_id`, `source_id`, `external_id`, `url`; eindeutig (`source_id`, `entity_type`, `external_id`). Für Kämpfe ohne eigene Kennung bildet der Import `external_id = "<event kennung>:<kleinere kämpfer kennung>:<größere kämpfer kennung>"`, bei unbekanntem Gegner `"<event kennung>:<kämpfer kennung>:tba"`; wird der Gegner bekannt, ersetzt der Import diese Kennung am selben Kampf.

### Events und Kämpfe

`event`: `id`, `name` (optional; Anzeige sonst „Datum · Stadt“), `date`, `start_at`, `timezone` (optional, aus `country` abgeleitet, wenn das Land nur eine Zone hat, etwa `DE` → `Europe/Berlin`), `venue`, `city`, `country`, `promoter_id`, `kind` (`pro_card`, `amateur_tournament`, `amateur_card`, `sparring_session`), `status`, `created_at`.

`bout`
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid | ja | |
| `event_id` | uuid | nein | |
| `date` | date | ja | Kalendertag am Austragungsort, wie von der Quelle gelistet |
| `discipline` | text | ja | Standard `boxing` |
| `ruleset_id` | uuid | ja | eine Version; ohne Wissen `pro_default` oder `amateur_default` |
| `weight_class_id`, `contracted_weight_kg` | | nein | |
| `scheduled_rounds`, `scheduled_round_length_s` | int | nein | leer, wenn unbekannt (Altdaten) |
| `card_order` | int | nein | |
| `status` | text | ja | `scheduled`, `live`, `completed`, `cancelled`; Regeln unten |
| `change_seq` | bigint | ja | Änderungszähler (Teilspec Korrekturen) |
| `structure_seq` | bigint | ja | Wert von `change_seq` beim letzten Wechsel von Hauptvideo oder aktuellem Lauf |
| `feed_seq` | bigint | ja | Zähler des Partnerfeeds (Spec 0010b), Standard 0; steigt als letzte Anweisung vor dem Commit, nach `change_seq` |
| `created_at`, `updated_at` | timestamptz | ja | |

Status: `completed`, sobald ein Ergebnis aufgelöst ist; `cancelled` über die Angabe `cancelled`; `live` setzt nur Spec H; sonst `scheduled`.

`bout_participant` (aufgelöst aus `lineup`): `bout_id`, `corner`, `fighter_id` (leer nur bei `status = scheduled`, etwa unbekannter Gegner), `weigh_in_kg`, `record_before`; eindeutig (`bout_id`, `corner`) und (`bout_id`, `fighter_id`). `outcome` wird aus `bout_result` abgeleitet, nie angegeben.

`bout_result` (aufgelöst aus `result`): `bout_id`, `method` (`ko`, `tko`, `rtd`, `ud`, `md`, `sd`, `pts`, `td`, `rsc`, `rsci`, `dq`, `wo`, `nc`, `unknown`), `winner_corner` (aus `winner_fighter_id` über die aufgelöste Aufstellung; leer bei Unentschieden und `nc`), `end_round`, `end_time_s`, `method_as_listed`. Abbildung der Quellcodes: `RET` → `rtd`; `RSCH`, `RSCOS` → `rsc`; `TD`, `TD-S` → `td`; `D-…` → Methode, Sieger leer; `?` → `unknown`; `VS` → kein Ergebnis, Status `scheduled`.

`bout_title` (Zeile mit Quelle): `bout_id`, `sanctioning_body_id` (optional), `title_as_listed`, `kind` (`world`, `interim`, `regional`, `continental`, `national`, `youth`, `other`), `status` (`vacant`, `defended`, `won`, `unknown`), `source_id`; eindeutig (`bout_id`, `title_as_listed`).

`bout_official` (Zeile mit Quelle): `bout_id`, `role` (`referee`, `judge`), `slot` (0 Ringrichter, 1 bis 7 Punktrichter), `person_id` (optional), `name_as_listed` (optional), `total_red`, `total_blue` (aufgelöst aus `scorecard_total`), `source_id`; eindeutig (`bout_id`, `role`, `slot`). Ein Import ordnet Richter einer Quelle über `name_as_listed` den bestehenden Plätzen zu, bevor er Punktzettel angibt.

`scorecard_round` (aufgelöst aus `scorecard.<platz>`, Kämpfer über die Aufstellung auf Ecken abgebildet): `bout_id`, `judge_slot`, `round`, `score_red`, `score_blue`, `deduction_red`, `deduction_blue`; eindeutig (`bout_id`, `judge_slot`, `round`).

`bout_note` (Zeile mit Quelle): `bout_id`, `text` (etwa „down 0:56 of round 1“, „Catchweight 75.5 KG“), `source_id`, `created_at`; eindeutig (`bout_id`, `source_id`, md5 von `text`). Notizen sind intern; ob und welche öffentlich erscheinen, entscheidet Spec I.

### Altersstatus (beim Lesen berechnet)

Jede Angabe zu `birth_date`, `birth_year` oder `age_as_of` ergibt einen Geburtszeitraum (genaues Datum: ein Tag; Jahr J: 1. Januar bis 31. Dezember; Alter A am Tag D: einen Tag nach D minus (A plus 1) Jahre bis D minus A Jahre). Daraus folgt je Angabe das jüngste und das älteste mögliche Alter am Kampftag. Berechnet wird das an genau einer Stelle (Funktion `birth_window` im Crate `domain`).

Widerspruch der Zeiträume: Überschneiden sich die Zeiträume zweier Angaben ab `public_source_verified` nicht, legt der Auflöser einen Widerspruch am Feld `birth_date` an; beteiligt sind die Angaben dieser Zeiträume. Lösen schreibt eine manuelle Angabe `birth_date` (wenn das Datum belegt ist) oder `birth_year`; danach zählen Angaben, deren Zeitraum dem gelösten widerspricht, für den Altersstatus nicht mehr.

Je Teilnehmer:
- `minor`, wenn das Regelwerk `age_class` `u19`, `u17` oder `u15` hat, oder irgendeine Angabe (gleich welcher Stufe) selbst im ältesten Fall ein Alter unter 18 am Kampftag ergibt.
- sonst `adult_verified`, wenn das Regelwerk `age_class` `pro` oder `elite` hat, oder eine Angabe mit Stufe `public_source_verified` oder höher selbst im jüngsten Fall mindestens 18 ergibt.
- sonst `unknown` (auch bei `age_class = unknown`).

Kampf: `adult_eligible = true` nur, wenn beide Teilnehmer `adult_verified` sind. Nur unsere eigenen Märkte und Wetten (Spec G, Spec J Feature 42) prüfen diesen Wert; öffentliche Seiten (Spec I), API und Datenfeed zeigen alle Kämpfe und geben Altersstatus und `adult_eligible` als Information mit.

### Video und Analyse

`bout_video`: `id`, `bout_id`, `media_asset_id` (Arbeitskopie; bei Löschung leer), `start_s`, `end_s` (Kampf im Video, für Abendaufnahmen), `is_primary` (höchstens eines je Kampf, Teilindex), `link_confidence`, `linked_by` (`upload`, `video_search`, `evening_split`, `user`, `live`), `live_session_id` (nur bei `live`, Spec 0008; `media_asset_id` bleibt dort bis `live.finalize` leer), `deleted_at`, `created_at`; eindeutig (`bout_id`, `media_asset_id`); höchstens ein laufender Livekampf je `live_session_id` (Teilindex für leeres `end_s`).

`analysis_run`: `id`, `bout_video_id`, `mode` (`offline`, `live`, `eval`; `eval` ergänzt am 30.10.2026 durch Spec 0006: Prüflauf, Check `mode <> 'eval' OR (is_current = false AND pinned = false)`, schreibt keine Ereignisse oder Runden in die Datenbank), `status` (`queued`, `running`, `succeeded`, `failed`, `cancelled`), `pipeline_version`, `model_versions` (jsonb), `taxonomy_version`, `artifacts` (jsonb: Pfade zu Posedaten, Clips und Ausschnitten im Medienspeicher), `stages` (jsonb, Stand je Stufe mit Hinweisen, Spec 0004), `from_stage` (Stufe, ab der neu gerechnet wurde), `corner_map` (jsonb, Gruppe zu Ecke mit Methode und Sicherheit), `needs_corner_confirmation` (bool), `is_current` (höchstens einer je `bout_video`, Teilindex), `pinned`, `job_id`, `error` (Code), `started_at`, `finished_at`.

Zustände: `queued` → `running` → `succeeded` | `failed` | `cancelled`. Ein Offline Lauf wird beim Erfolg aktuell, sofern kein anderer Lauf `pinned` ist. Ein Live Lauf wird beim Start aktuell, wenn kein anderer Lauf aktuell oder `pinned` ist. Ein Wiederholungsversuch ist immer ein neuer Lauf. Der Wechsel des aktuellen Laufs geschieht zusammen mit der Übertragung der Korrekturen in einer Transaktion (Teilspec Korrekturen).

`round_segment`: `id`, `analysis_run_id`, `round`, `start_s`, `end_s`, `break_end_s`, `source` (`model`, `manual`), `confidence`. Der Worker schreibt alle Runden eines Laufs vor dessen Ereignissen; im Live Lauf eine Runde, sobald sie beginnt.

`bout_event` (unveränderlich)
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid | ja | |
| `bout_id`, `bout_video_id` | uuid | ja | |
| `analysis_run_id` | uuid | nein | leer nur bei manuell hinzugefügten Ereignissen |
| `seq` | bigint | nein | je Lauf eindeutig und steigend, vom Worker vergeben; leer bei manuellen Ereignissen |
| `type` | text | ja | Ereignistyp |
| `t_video_s` | float8 | ja | Zeit im Video (Arbeitskopie) |
| `t_end_s` | float8 | nein | Ende bei Zeitspannen |
| `round`, `t_round_s` | int, float8 | nein | aus `round_segment` des Laufs; bei manuellen Ereignissen leer (die Sicht leitet sie ab) |
| `actor_corner`, `target_corner` | text | nein | Bedeutung je Typ laut Taxonomie |
| `limb`, `technique`, `target` | text | nein | bei `strike` |
| `outcome_probs` | jsonb | nein | Wahrscheinlichkeit je Ergebnis, Summe 1 |
| `p_landed` | float8 | nein | `landed_clean` plus `landed_partial` |
| `impact` | float8 | nein | 0 bis 1, leer laut Taxonomie |
| `context` | jsonb | nein | laut Taxonomie |
| `confidence` | float8 | ja | |
| `source` | text | ja | `model`, `manual` |
| `taxonomy_version`, `schema_version` | int | ja | |
| `evidence` | jsonb | nein | laut Taxonomie |
| `evidence_available` | bool | ja | `false` nach Löschung des Videos |
| `created_at` | timestamptz | ja | |

Eindeutig (`analysis_run_id`, `seq`). Schreibweg: Der Worker (Spec D) schreibt Läufe, Runden und Ereignisse über die Funktionen dieses Specs im Crate `db`; andere Specs schreiben Tabellen von B nur über diese Funktionen oder die API.

### Video löschen

`DELETE /api/v1/media/{id}` (Admin): für jedes `bout_video` dieses Mediums werden wartende und laufende Aufträge abgebrochen (`job` `cancelled`, Lauf `cancelled` mit `error = media_deleted`); dann werden Original, Arbeitskopie und alle in `analysis_run.artifacts` und `bout_event.evidence` genannten Dateien aus dem Speicher entfernt, die `media_asset` Zeilen gelöscht, `bout_video.media_asset_id` geleert und `deleted_at` gesetzt (das Hauptvideo bleibt Hauptvideo, bis ein Admin ein anderes wählt), `evidence_available = false` gesetzt, ein Auftrag `media.deleted` eingereiht (damit spätere Specs eigene Kopien entfernen) und ein Prüfpfadeintrag geschrieben.

### Zusammenführen

`POST /api/v1/fighters/{id}/merge` mit `into_id`: Quelle und Ziel werden gesperrt (`FOR UPDATE`); stehen beide im selben Kampf: 409 `same_bout`. Dann werden `bout_participant`, `claim`, `external_ref`, `fighter_alias`, `fighter_link`, `fighter_portrait`, `fighter_affiliation` umgehängt, Datensätze mit `merged_into = Quelle` auf das Ziel umgestellt (nur eine Stufe), offene Prüfeinträge der Quelle mit `resolution = merged` geschlossen, der Auflöser läuft für das Ziel, `merged_into` wird gesetzt, ein Prüfpfadeintrag entsteht. Jeder Schreibweg für Angaben folgt vorher `merged_into` und sperrt das Ziel. Korrekturen sind nicht betroffen (sie verweisen auf Ereignisse und Ecken, nicht auf Kämpfer). Für Personen und Organisationen gilt dasselbe Muster.

### Gemeinsame Tabellenregeln

- Fremdschlüssel standardmäßig `ON DELETE RESTRICT`. Ausnahmen mit `SET NULL`: `bout_video.media_asset_id`, `fighter_portrait.media_asset_id`, `analysis_run.job_id`. Ohne Fremdschlüssel: `claim.entity_id` (Check auf `entity_type`); `claim.import_run_id` bekommt ihn mit der Migration von Spec 0003.
- Indizes: `bout_event (analysis_run_id, round, actor_corner)`, `bout_event (bout_id, type)`, `bout_event (analysis_run_id, t_video_s)`, `external_ref (entity_type, entity_id)`, `bout_participant (fighter_id, bout_id)`, `bout (date)`, `bout (event_id, card_order)`, `fighter (merged_into)`, Trigrammindex (`pg_trgm`) auf `fighter.display_name` und `fighter_alias.name`.

**API surface** (Listen nach der Seitenregel in index.md)

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/fighters` | GET | `q`, `status`, `nationality`, `sort` (`name` Standard, `rating` mit `level`, Spec 0005), `level`, `cursor`, `limit` | Liste mit Name, Bilanz, `record_source`, Status, Rating mit Spanne | angemeldet | 422 (`sort=rating` ohne `level`) |
| `/api/v1/fighters/{id}` | GET | | aufgelöste Felder je mit Stufe und `disputed`; Aliase, Links, Verein; `age_basis`, `age_min`, `age_max` (Spec 0003b) | angemeldet | 404; zusammengeführt: Ziel plus `merged_from` |
| `/api/v1/fighters` | POST | `display_name` (Pflicht), weitere Felder | neuer Kämpfer mit Angaben der Quelle `manual` | angemeldet | 422 |
| `/api/v1/fighters/{id}` | PATCH | Felder, `reason` | neue manuelle Angaben, aufgelöste Werte | angemeldet | 404, 422 |
| `/api/v1/fighters/{id}/merge` | POST | `into_id` | Ziel | Admin | 404, 409 (`same_bout`, Ziel zusammengeführt) |
| `/api/v1/events` | GET | `from`, `to`, `cursor`, `limit` | Liste | angemeldet | |
| `/api/v1/events/{id}` | GET | | Event mit Kampfkarte | angemeldet | 404 |
| `/api/v1/bouts` | GET | `fighter_id`, `from`, `to`, `status`, `has_video`, `cursor`, `limit` | Liste | angemeldet | |
| `/api/v1/bouts/{id}` | GET | | Teilnehmer, Ergebnis, Regelwerk, Titel, Offizielle, Punktzettel, Notizen, Videos, Altersstatus je Teilnehmer, `adult_eligible`, `change_seq` | angemeldet | 404 |
| `/api/v1/bouts` | POST | `date`, `red_fighter_id`, `blue_fighter_id` (Pflicht), `ruleset_code`, `event_id`, `scheduled_rounds`, `scheduled_round_length_s` | neuer Kampf | angemeldet | 409 (gleiches Datum und Kämpferpaar existiert), 422 |
| `/api/v1/bouts/{id}/videos` | POST | `media_asset_id` (Pflicht), `start_s`, `end_s`, `is_primary` | `bout_video` | angemeldet | 404, 409 (schon verknüpft) |
| `/api/v1/bout-videos/{id}` | PATCH | `is_primary`, `start_s`, `end_s` | `bout_video`, neuer `change_seq` | angemeldet | 404, 409 |
| `/api/v1/analysis-runs/{id}/pin`, `/unpin`, `/make-current` | POST | | Lauf, neuer `change_seq` | Admin | 404, 409 (Lauf nicht `succeeded`) |
| `/api/v1/conflicts` | GET | `status`, `entity_type`, `cursor`, `limit` | Prüfliste mit beteiligten Werten und Stufen, ohne Quelle | angemeldet | |
| `/api/v1/conflicts/{id}/resolve` | POST | `claim_id` oder `value`, `reason` | gelöster Eintrag | Admin | 404, 409 (schon gelöst) |
| `/api/v1/media/{id}` | DELETE | `reason` | Bestätigung | Admin | 404 |

Gültige Ereignisse und Statistik: siehe Teilspec Korrekturen.

**Value sourcing**

| Aktion | Wert | Quelle |
|---|---|---|
| Kämpfer anzeigen | jedes Feld, `disputed` | aufgelöste Spalte; Stufe aus der gewinnenden Angabe; `disputed` aus offenem `conflict` |
| Kämpfer anzeigen | Bilanz | Angabe `record`, sonst Zählung abgeschlossener Kämpfe; `record_source` = `claimed` oder `computed` |
| Auflösen | Reihenfolge | `claim.verification`, dann `source.base_trust`, dann `retrieved_at`, `created_at`, `id` |
| Auflösen | Stufe einer neuen Angabe | Standard der Quellart, vom Import nur senkbar |
| Kampf anlegen | Regelwerksversion | neueste Version des Codes mit `valid_from` vor oder am `bout.date` |
| Kampf entdoppeln | Schlüssel | `external_ref` des Kampfes; manuell: `date` plus Kämpferpaar |
| Altersstatus | Alter am Kampftag | Geburtszeiträume aus `birth_date`, `birth_year`, `age_as_of` und `bout.date` |
| Ecken | Rot und blau | aufgelöste `lineup`, ohne Eckenwissen kleinere `fighter.id` |
| Altersstatus | Altersklasse | `ruleset.age_class` |
| Ereignis schreiben | `seq` | Worker, je Lauf |
| Ereignis schreiben | `round`, `t_round_s` | `round_segment` des Laufs, das `t_video_s` enthält |
| Ereignis schreiben | `p_landed` | Summe aus `outcome_probs` |
| Kampfstatus | Status | aufgelöstes Ergebnis, Angabe `cancelled`, Spec H für `live` |
| Video löschen | betroffene Dateien | `analysis_run.artifacts`, `bout_event.evidence`, `media_asset` |

**Key invariants**
- Pro Quelle, Objektart und externer Kennung genau ein `external_ref`.
- `claim` und `bout_event` werden nie geändert oder gelöscht (Ausnahmen: `claim.retracted_at` beim Zurückziehen eines Laufs; `evidence_available` und `evidence` beim Löschen eines Videos).
- Höchstens zwei Teilnehmer je Kampf, verschiedene Kämpfer, verschiedene Ecken; beide Kämpfer gesetzt, sobald der Kampf nicht mehr `scheduled` ist.
- Höchstens ein Hauptvideo je Kampf, höchstens ein aktueller Lauf je Video.
- Ein Kampf ist nie `adult_eligible`, wenn irgendeine Angabe auf einen minderjährigen Teilnehmer hinweist.

**Security model**: Alle Endpunkte nur für angemeldete Nutzer (Spec 0001). Lesen, Anlegen und Ändern: `admin` und `analyst`. Zusammenführen, Konflikte lösen, Läufe festhalten oder aktuell setzen, Videos löschen: nur `admin`. Personenbezogene Daten der Kämpfer intern sichtbar; öffentliche Anzeige regelt Spec I, Jugendkämpfe eingeschlossen. Herkunft (Quelle, Fundstelle) erscheint in keiner HTTP Antwort, nur über die Befehle aus Spec 0003.

**Critical test scenarios**:
- Happy path: Kämpfer aus BoxRec importieren, erneut importieren, eine Angabe des Veranstalters ergänzen; ein Datensatz, angezeigt wird die höhere Stufe, verifies **AC-1**, **AC-3**, **AC-4**.
- Gespiegelter Kampf: derselbe Kampf aus Sicht beider Kämpfer importiert ergibt genau einen `bout`, verifies **AC-1**.
- Konflikt: zwei Quellen gleicher Stufe widersprechen sich beim Ergebnis (Methode und Runde als ein Objekt); ein offener Eintrag, Feld umstritten; eine `official` Angabe schließt ihn automatisch, verifies **AC-3**, **AC-4**.
- Leere Angabe: eine `official` Angabe ohne Wert verdrängt keinen vorhandenen Wert, verifies **AC-4**.
- Zusammenführen: Dublette zusammenführen, alte Kennung liefert das Ziel; beide im selben Kampf ergibt 409; Analyst bekommt 403, verifies **AC-2**.
- Ü18: U19 Kampf nicht wettfähig; Elitekampf ohne Geburtsdaten wettfähig; `amateur_default` ohne Geburtsdatum nicht wettfähig; `amateur_default` mit Angabe „34 am 28.10.2026“ (Stufe `public_source_verified`) für einen Kampf 2025 wettfähig; Elitekampf, bei dem eine `self_reported` Angabe Alter 17 ergibt, nicht wettfähig; ein Jugendkampf erscheint trotzdem in der Kampfliste, verifies **AC-6**.
- Offizielle: Amateurkampf mit fünf unbekannten Punktrichtern speichert fünf Punktzettel je Runde; eine zweite Quelle mit anderer Richterreihenfolge erzeugt keine falschen Konflikte, verifies **AC-7**.
- Löschen während einer laufenden Analyse: Lauf abgebrochen, Dateien weg, Statistik unverändert, verifies **AC-9**.
- Video: Video verknüpfen, als Hauptvideo setzen, `change_seq` steigt, verifies **AC-10**.

## Build plan

Durchstich zuerst: Slice 1 braucht Stammdaten, Kämpfe, Videos und Ereignisse; Korrekturen kommen später.

1. Migration Herkunft und Stammdaten: `source` mit Startquellen, `claim`, `conflict`, `fighter` samt Alias, Link, Porträt, `person`, `organization`, `fighter_affiliation`, `external_ref`; Feldregister und Auflöser; Kämpfer Endpunkte mit Suche, satisfies **AC-1**, **AC-3**, **AC-4**, **AC-11**, **AC-12**
2. Migration Events und Kämpfe: `event`, `bout`, `bout_participant`, `bout_result`, `bout_title`, `bout_official`, `scorecard_round`, `bout_note`; Altersstatus; Event und Kampf Endpunkte, satisfies **AC-1**, **AC-6**, **AC-7**, **AC-8**, **AC-11**
3. Migration Video und Analyse: `bout_video`, `analysis_run`, `round_segment`, `bout_event`; Schreibfunktionen für den Worker; Video Endpunkte, satisfies **AC-5**, **AC-10**
4. Zusammenführen und Konflikte lösen, satisfies **AC-2**, **AC-4**
5. Video löschen, satisfies **AC-9**

## Consequences

**Positive**: Mehrere Quellen ohne Dubletten und ohne Datenverlust; jede Angabe erklärbar; Wettfähigkeit an einer Stelle und im Zweifel streng entschieden; die Deutschlanddatei passt vollständig hinein.
**Negative / tradeoffs**: Feldregister und Auflöser sind zusätzliche Logik bei jedem Import; viele Felder existieren doppelt (Angabe und aufgelöster Wert); Altkämpfe ohne Altersklasse bleiben ohne Märkte, bis ein Geburtsdatum oder eine sichere Altersangabe belegt ist.
**Neutral**: Posedaten, Clips und Ausschnitte liegen im Medienspeicher und sind über `analysis_run.artifacts` erfasst, nicht als eigene `media_asset` Zeilen.

Kurze Begründung: Der Deutschlanddatensatz zeigt schon jetzt gespiegelte Kämpfe, fehlende Geburtsdaten und Rohtext aus einer einzigen Quelle; spätere Quellen werden sich widersprechen. Ausführlich in [rationale.md](rationale.md).
