# 0002a. Kampftaxonomie und Regelwerke

## Summary

Hier steht, was BoxingGPT im Ring erkennt und wie es heißt: Schlagarten, Gliedmaße, Ziel, Ergebnis eines Schlags, Wucht und alle Kampfereignisse, jeweils mit Definition, Beispiel und Grenzfall. Alle Begriffe und Regelwerke (Profi, Amateur Elite, Jugend) sind Daten mit Version, Quelle und Prüfstatus statt fester Programmierung. Boxen ist voll beschrieben; Kickboxen, Muay Thai und MMA passen später ohne Umbau hinein.

## Requirements

**User stories**:
- Als Markierer und als Modell will ich für jeden Schlag eine eindeutige Einordnung, damit Daten vergleichbar sind.
- Als Analyst will ich unsere Zählung mit veröffentlichten Zahlen (Jab und Power) vergleichen können.
- Als System will ich Rundenzahl, Rundenlänge und Wertungsregeln eines Kampfes kennen, ohne sie im Code fest zu haben.

**Acceptance criteria**:
- **AC-1**: Die Taxonomie (Version 1) ist als Referenzdaten und als Vertrag `Taxonomy` verfügbar (`GET /api/v1/taxonomy`): Techniken, Gliedmaßen, Ziele, Ergebnisklassen, Wuchtstufen, Ereignistypen, Gründe für Pausen und Fouls, jeweils mit Definition, Beispiel und Grenzfall auf Englisch und Deutsch. `?version=1` liefert genau den Stand von Version 1, auch wenn es neuere gibt.
- **AC-2**: Jede Technik hat eine Einordnung `jab` oder `power`; eine Zählung nach Technik lässt sich ohne Zusatzwissen auf Jab und Power zurückführen.
- **AC-3**: Gliedmaßen für Beine, Knie und Ellbogen sowie die Disziplinen Kickboxen, Muay Thai, MMA und Bare Knuckle existieren schon; eine neue Technik oder ein neuer Begriff entsteht durch eine Datenmigration mit neuer Taxonomieversion (inklusive Erweiterung des Check Constraints), ohne neue Tabellen oder Spalten.
- **AC-4**: Regelwerke sind versionierte Datenzeilen mit Quelle und Prüfstatus; angelegt sind Profi Männer, Profi Frauen, Amateur Elite Männer, Amateur Elite Frauen, Amateur U19, U17, U15 sowie die Rückfallregelwerke `pro_default` und `amateur_default` für Importe ohne bekannte Altersklasse. Eine Änderung erzeugt eine neue Version, alte Kämpfe behalten ihre.
- **AC-5**: Die Profi Gewichtsklassen sind angelegt; Amateur Klassen kommen mit dem Import ([Spec 0003a](../0003-kaempferdaten/0003-import.md)).
- **AC-6**: Wucht ist eine Zahl von 0 bis 1; die Anzeigestufe folgt aus festen Grenzen (`low` unter 0,33, `medium` bis unter 0,66, `high` ab 0,66). Ist `missed` oder `unknown` das wahrscheinlichste Ergebnis, ist die Wucht leer.

## Decision

**Chosen option**: Taxonomie und Regelwerke als versionierte Referenzdaten in Postgres (`technique`, `taxonomy_term`, `ruleset`, `weight_class`), mit Texten in beiden Sprachen und einem Vertrag für Web und ML.

**Implementation skills**: `postgres` (`timescale/pg-aiguide`, `~/.claude/skills/postgres/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`)

## Feature design

### Begriffe (Taxonomie Version 1, Tabelle `taxonomy_term`)

| `kind` | Werte |
|---|---|
| `discipline` | `boxing`, `kickboxing`, `muay_thai`, `mma`, `bare_knuckle` |
| `limb` | `lead_hand`, `rear_hand`, `lead_leg`, `rear_leg`, `lead_knee`, `rear_knee`, `lead_elbow`, `rear_elbow`, `head` |
| `target` | `head`, `body`, `leg` (nur Kickboxen und später) |
| `outcome` | `landed_clean`, `landed_partial`, `blocked`, `parried`, `missed`, `unknown` |
| `impact_level` | `low`, `medium`, `high` |
| `corner` | `red`, `blue` |
| `stance` | `orthodox`, `southpaw`, `switch` |
| `rollup` | `jab`, `power` |
| `event_type` | siehe Ereignistypen unten |
| `defense_kind` | `slip`, `duck`, `roll`, `pull_back`, `block`, `parry` |
| `pause_reason` | `doctor`, `cut_check`, `glove`, `mouthpiece`, `ring`, `other` |
| `foul_reason` | `low_blow`, `holding`, `headbutt`, `rabbit_punch`, `hitting_on_break`, `pushing`, `other` |
| `segment_kind` (ab Version 2) | `live_ring`, `replay`, `crowd`, `closeup`, `graphic`, `other` |
| `ring_zone` (ab Version 2) | `center`, `mid`, `ropes`, `corner` |

### Techniken (Boxen, Version 1, Tabelle `technique`)

| Code | Gliedmaße | Einordnung | Definition | Beispiel | Grenzfall |
|---|---|---|---|---|---|
| `jab` | `lead_hand` | jab | gerader Schlag mit der Führhand | schneller Führhandstoß zum Kinn | gerade Führhand zum Körper bleibt `jab` mit Ziel `body` |
| `cross` | `rear_hand` | power | gerader Schlag mit der Schlaghand | rechte Gerade eines Rechtsauslegers | kurze Gerade im Clinch bleibt `cross` mit Kontext `in_clinch` |
| `hook` | beide Hände | power | gebeugter Arm, waagerechter Bogen | linker Haken zur Schläfe | halb aufwärts geführter Körperhaken (Shovel Hook) zählt als `hook` |
| `uppercut` | beide Hände | power | gebeugter Arm, senkrecht von unten | Aufwärtshaken unters Kinn | Winkel unter 30 Grad zur Senkrechten bleibt `uppercut`, sonst `hook` |
| `overhand` | `rear_hand` | power | Schlaghand im Bogen von oben über die Deckung | rechter Überhandschlag über die linke Deckung | gerade Rechte mit leichtem Bogen ohne Abwärtsbewegung bleibt `cross` |

Eine Finte (Ansatz ohne Streckung über die halbe Armlänge und ohne Gewichtsverlagerung) ist kein Schlag und wird nicht erfasst.

### Ergebnis eines Schlags

| Code | Definition | Grenzfall |
|---|---|---|
| `landed_clean` | Treffer mit der Schlagfläche des Handschuhs auf Kopf oder Rumpf, ohne Deckung dazwischen | streift die Deckung, trifft aber voll: `landed_clean` |
| `landed_partial` | Treffer, aber gestreift oder teilweise gedeckt | Treffer auf Schulter und Kopf zugleich: `landed_partial` |
| `blocked` | trifft Handschuhe, Unterarme oder Schultern | trifft die Deckung und schiebt sie ins Gesicht: `blocked` |
| `parried` | vom Gegner vor der vollen Streckung abgelenkt | Ablenkung erst nach Kontakt: `blocked` |
| `missed` | kein Kontakt | Kontakt nur mit den Haaren: `missed` |
| `unknown` | nicht entscheidbar (verdeckt, außerhalb des Bildes) | zählt in der Statistik nur als geworfen |

Das Modell liefert eine Wahrscheinlichkeit je Ergebnis; „gelandet“ ist `landed_clean` plus `landed_partial`.

### Wucht

Zahl 0 bis 1 aus Handschuhgeschwindigkeit, Technik, Ziel, Reaktion des Getroffenen und Aufprallgeräusch (Spec D). Anzeige: `low` unter 0,33, `medium` 0,33 bis unter 0,66, `high` ab 0,66. Leer, wenn `missed` oder `unknown` das wahrscheinlichste Ergebnis ist.

### Ereignistypen

`actor_corner` ist immer die handelnde Seite, `target_corner` die betroffene.

| Typ | Definition | Pflichtfelder neben Zeit | Grenzfall |
|---|---|---|---|
| `strike` | ein ausgeführter Schlag | `actor_corner`, Gliedmaße, Technik, Ziel, Ergebniswahrscheinlichkeiten (ab Version 2 dürfen Technik, Ziel und Ergebnis leer sein, wenn das Modell sie noch nicht einordnet; Spec 0004) | Doppeljab sind zwei `strike` |
| `defense` | Abwehr eines Schlags | `actor_corner` (Abwehrender), `defense_kind`, Bezug auf den Schlag | Block ohne erkannten Schlag: ohne Bezug erlaubt |
| `clinch` | Zeitspanne, in der die Kämpfer sich umklammern | Beginn, Ende | Halten nur einer Seite ist auch `clinch` |
| `knockdown` | Kämpfer berührt den Boden mit mehr als den Füßen durch einen erlaubten Treffer, oder der Ringrichter wertet es so | `target_corner` (Niedergeschlagener), `actor_corner` (Schlagender, leer wenn unklar) | Ausrutscher ohne Zählen ist kein `knockdown` |
| `standing_count` | Anzählen im Stand (Amateur) | `target_corner` | |
| `referee_break` | Ringrichter trennt | | |
| `referee_pause` | Unterbrechung | `pause_reason`, Beginn, Ende | |
| `warning` | Verwarnung | `target_corner`, `foul_reason` | |
| `point_deduction` | Punktabzug | `target_corner`, Punkte, `foul_reason` | |
| `round_start`, `round_end` | Gong oder Rundenzeit | Runde | Rundenende durch Abbruch: `bout_end` statt `round_end` |
| `bout_end` | Kampfende | Methode, Sieger Ecke | |
| `stance_switch` | Auslagewechsel | `actor_corner`, neue Auslage | |

Kontext eines Ereignisses (Vertrag `BoutEvent`, Feld `context`): `in_clinch` (bool), `on_ropes` (bool), `counter` (bool), `combo_index` (int), `foul` (`foul_reason` oder leer), `defense_kind`, `responds_to` (Ereigniskennung), `pause_reason`, `points` (int). Beleg (`evidence`): `{bbox: [x, y, w, h], frames: [von, bis], crop_keys: [...]}`.

### Regelwerke (Startdaten)

| Code | Disziplin, Ebene | Geschlecht | Altersklasse | Runden (max) | Rundenlänge | Pause | Richter | 10 zu 10 | Anzählen im Stand | Drei Knockdown Regel | Geprüft |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `pro_men` | Boxen, Profi | m | `pro` | 12 | 180 s | 60 s | 3 | ja | nein | nein (ABC Regel 8) | teilweise (ABC) |
| `pro_women` | Boxen, Profi | w | `pro` | 10 | 120 s | 60 s | 3 | ja | nein | nein | nein |
| `amateur_elite_men` | Boxen, Amateur | m | `elite` | 3 | 180 s | 60 s | 5 | nein | ja | nein | nein |
| `amateur_elite_women` | Boxen, Amateur | w | `elite` | 3 | 180 s | 60 s | 5 | nein | ja | nein | nein |
| `amateur_u19` | Boxen, Amateur | alle | `u19` | 3 | 180 s | 60 s | 5 | nein | ja | nein | nein |
| `amateur_u17` | Boxen, Amateur | alle | `u17` | 3 | 120 s | 60 s | 5 | nein | ja | nein | nein |
| `amateur_u15` | Boxen, Amateur | alle | `u15` | 3 | 90 s | 60 s | 5 | nein | ja | nein | nein |
| `pro_default` | Boxen, Profi | alle | `pro` | leer | leer | 60 s | 3 | ja | nein | nein | nein |
| `amateur_default` | Boxen, Amateur | alle | `unknown` | leer | leer | 60 s | leer | nein | ja | nein | nein |

Regeln:
- Ein Import weist `elite`, `u19`, `u17` oder `u15` nur zu, wenn die Quelle die Altersklasse nennt; sonst `amateur_default`. `amateur_default` gilt nie als volljährig (Teilspec Datenmodell, Altersstatus).
- Ohne angegebene Version gilt die neueste Version des Codes mit `valid_from` vor oder am Kampftag.
- Jeder Kampf speichert seine geplanten Runden und Rundenlänge selbst (etwa Amateur 3 mal 2 Minuten); die tatsächlichen Runden erkennt die Analyse (`round_segment`).

### Gewichtsklassen Profi (Startdaten, Obergrenze in Pfund)

Minimumweight 105, Light Flyweight 108, Flyweight 112, Super Flyweight 115, Bantamweight 118, Super Bantamweight 122, Featherweight 126, Super Featherweight 130, Lightweight 135, Super Lightweight 140, Welterweight 147, Super Welterweight 154, Middleweight 160, Super Middleweight 168, Light Heavyweight 175, Cruiserweight 200, Bridgerweight 224 (nur bei einzelnen Verbänden), Heavyweight ohne Grenze. Gespeichert in kg (Pfund × 0,45359237), mit Namensvarianten für den Import (etwa „Light Heavy“, „Super Welter“).

**Data model sketch**

| Tabelle | Felder | Schlüssel und Regeln |
|---|---|---|
| `taxonomy_term` | `kind`, `code`, `since_version`, `label_en`, `label_de`, `definition_en`, `definition_de`, `example`, `edge_case` | eindeutig (`kind`, `code`); Spalten mit diesen Werten haben einen Check Constraint, den jede Taxonomiemigration erweitert |
| `technique` | `code`, `since_version`, `discipline`, `limb_class` (`hand`, `leg`, `knee`, `elbow`), `rollup`, `label_en`, `label_de`, `definition_en`, `definition_de`, `example`, `edge_case` | eindeutig (`code`) |
| `ruleset` | `id`, `code`, `version`, `discipline`, `level` (`pro`, `amateur`), `sex` (`male`, `female`, `any`), `age_class` (`pro`, `elite`, `u19`, `u17`, `u15`, `unknown`), `max_rounds`, `round_length_s`, `break_length_s`, `judges_count`, `scoring_system` (`ten_point_must`), `allows_10_10`, `standing_count`, `three_knockdown_rule`, `mandatory_count_after_knockdown`, `open_scoring`, `extra` (jsonb für disziplinbezogene Regeln wie Clinchregel, erlaubte Ziele), `source_name`, `source_url`, `verified`, `valid_from`, `notes` | eindeutig (`code`, `version`); Zeilen werden nie geändert, nur neue Versionen angelegt |
| `weight_class` | `id`, `discipline`, `level`, `sex`, `name`, `aliases` (Textliste), `upper_limit_kg` (leer für ohne Grenze), `valid_from`, `valid_to`, `source_name` | eindeutig (`discipline`, `level`, `sex`, `name`, `valid_from`) |

Eine Taxonomieversion entsteht durch eine Migration, die neue Zeilen mit `since_version = n` anlegt und die Check Constraints erweitert. Eine bestehende Bedeutung wird nie umgedeutet. Die aktuelle Version ist das größte `since_version`.

**API surface**

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/taxonomy` | GET | `version` (optional, Standard aktuell) | Version, alle Begriffe und Techniken mit `since_version` kleiner oder gleich der Version, Texte, Wuchtgrenzen | angemeldet | 404 unbekannte Version |
| `/api/v1/rulesets` | GET | `cursor`, `limit` | Liste aller Regelwerke mit Version und Prüfstatus | angemeldet | |
| `/api/v1/weight-classes` | GET | `discipline`, `level`, `sex` | Liste | angemeldet | |

**Value sourcing**

| Aktion | Wert | Quelle |
|---|---|---|
| Taxonomie ausliefern | Begriffe, Texte | `taxonomy_term` und `technique` mit `since_version` kleiner oder gleich der angefragten Version |
| Taxonomie ausliefern | Wuchtgrenzen | Konstanten im Crate `domain` |
| Wuchtstufe | Stufe | Grenzen 0,33 und 0,66 |
| Kampf anlegen | Regelwerksversion | neueste Version des Codes mit `valid_from` vor oder am Kampftag |
| Kampf anlegen | Standardrunden und Rundenlänge | `ruleset`, überschreibbar je Kampf; leer, wenn das Regelwerk leer ist |

**Key invariants**
- Eine Taxonomieversion und eine Regelwerksversion werden nach dem Anlegen nie geändert.
- Jede Technik hat genau eine Einordnung `jab` oder `power`.
- Kein Import setzt eine Altersklasse, die die Quelle nicht nennt.

**Security model**: Lesen für alle Angemeldeten; Änderungen nur über Migrationen (neue Versionen), nicht über die API. Jede solche Migration schreibt einen Eintrag in den Prüfpfad.

**Critical test scenarios**:
- Happy path: `GET /api/v1/taxonomy` liefert Version 1 mit fünf Boxtechniken, beide Sprachen, verifies **AC-1**, **AC-2**.
- Erweiterung: Testmigration fügt eine Kicktechnik und ein neues Ergebnis als Version 2 hinzu; `?version=1` liefert sie nicht, `?version=2` schon, verifies **AC-1**, **AC-3**.
- Regelwerk: neue Version von `amateur_elite_men` lässt bestehende Kämpfe auf der alten Version, verifies **AC-4**.
- Wucht: 0,329 ergibt `low`, 0,33 `medium`, 0,66 `high`; wahrscheinlichstes Ergebnis `missed` ergibt leere Wucht, verifies **AC-6**.

## Build plan

1. Migration für `taxonomy_term`, `technique`, `ruleset`, `weight_class` mit Startdaten (Taxonomie Version 1, alle Regelwerke inklusive Rückfallregelwerke, Profi Gewichtsklassen), satisfies **AC-2**, **AC-3**, **AC-4**, **AC-5**
2. Wuchtgrenzen und Taxonomie Abfrage im Crate `domain`, Vertrag `Taxonomy`, satisfies **AC-1**, **AC-6**
3. Endpunkte `taxonomy`, `rulesets`, `weight-classes`, satisfies **AC-1**, **AC-4**, **AC-5**

## Consequences

**Positive**: Eine gemeinsame Sprache für Markieren, Modell, Statistik und Oberfläche; Erweiterung ohne neues Schema; alte Versionen bleiben abrufbar.
**Negative / tradeoffs**: Jede Taxonomieerweiterung ist eine Migration (Daten plus Check Constraint); Grenzfälle bleiben Auslegungssache, der Markierleitfaden (Spec F) schärft sie mit Bildbeispielen.
**Neutral**: Regelwerkswerte außer den ABC Punkten sind bis zur Prüfung als ungeprüft markiert.

Kurze Begründung: Regeln ändern sich (World Boxing hat sie 2024 mehrfach angepasst) und unterscheiden sich je Verband; als versionierte Daten bleiben alte Kämpfe korrekt. Ausführlich in [rationale.md](rationale.md).
