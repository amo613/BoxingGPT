# 0003c. Öffentliche Vergleichsdaten

## Summary

Vergleichsdaten sind veröffentlichte Werte, an denen wir unsere eigene Erkennung messen und mit denen wir trainieren: Schlagzahlen (etwa von CompuBox), Punktzettel je Richter, Niederschläge, Runde und Zeit eines Abbruchs und Schlussquoten. Sie kommen wie alle Fakten als Angaben mit Herkunft herein, über die Kommission Nevada, über Verbände und über eine Vergleichsdatei, in die Claude Werte aus Berichten einträgt. Für jeden Kampf mit Video zeigt BoxingGPT je Art, ob ein Wert vorliegt, mit Grund fehlt oder noch nicht gesucht wurde; nichts wird geschätzt.

## Requirements

**User stories**:
- Als Analyst will ich für jeden Kampf mit Video die veröffentlichten Schlagzahlen, Punktzettel, Niederschläge und den Abbruchzeitpunkt sehen, um unsere Zahlen damit zu vergleichen.
- Als ML Werkbank will ich diese Werte als schwache Markierungen fürs Training abrufen (Spec F).
- Als Claude will ich gefundene Werte mit Fundstelle als Datei einspielen und festhalten, wenn es keine gibt.

**Acceptance criteria**:
- **AC-1**: Schlagzahlen werden je Anbieter (`compubox`, `jabbr`, `punchstat`, `other`), Runde (leer heißt ganzer Kampf), Kämpfer und Kategorie (`total`, `jab`, `power`) mit geworfen und getroffen gespeichert; getroffen ist nie größer als geworfen. Für CompuBox gilt Power als jeder Schlag, der kein Jab ist. Fehlende Kategorien oder Runden bleiben leer und werden nie aus anderen Werten errechnet; eine Angabe trägt `rounds_complete`, wenn alle Runden vorliegen.
- **AC-2**: Punktzettel werden je Richterplatz gespeichert, je Runde oder nur als Summe, mit Punkten je Kämpfer (Spec 0002, geändert auf Kämpfer statt Ecke); der Richtername wird einem Platz zugeordnet (gleicher gefalteter Name ergibt denselben Platz, sonst der nächste freie von 1 bis 7) und nach der Personenregel einer Person.
- **AC-3**: Niederschläge werden je Kampf als Liste gespeichert: Runde, Zeit in der Runde falls bekannt, wer zu Boden ging, Art (`knockdown`, `standing_count`). Eine leere Liste aus einer Quelle heißt „keine Niederschläge“ und zählt als vorhanden.
- **AC-4**: Runde und Zeit des Abbruchs stehen im Ergebnis (`end_round`, `end_time_s` in Sekunden ab Rundenbeginn); eine neue Angabe mit Zeit ergänzt ein bestehendes Ergebnis ohne Zeit, ohne einen Widerspruch zu erzeugen, wenn Methode, Sieger und Runde gleich sind.
- **AC-5**: Schlussquoten werden je Anbieter mit Zeitpunkt, Ausgang (Kämpfer oder Unentschieden) und Dezimalquote gespeichert.
- **AC-6**: Je Kampf und Art (`punch_stats`, `scorecards`, `knockdowns`, `stoppage_time`, `closing_odds`) gibt es beim Lesen genau einen Status: `present` (Wert aufgelöst), `missing` mit Grund (`not_published`, `not_found`) aus `reference_gap`, `not_applicable` (Abbruchzeit bei Punktentscheidung, Punktzettel bei kampflosem Sieg oder Abbruch in Runde 1, oder ausdrücklich so festgehalten) oder `unchecked`. Ein vorhandener Wert schlägt einen früheren Fehleintrag.
- **AC-7**: `api data import reference_file <datei>` liest das Format `reference_v1`; jede Zeile benennt den Kampf über `bout_id`, über BoxRec Event und Kämpferkennungen oder über Datum und beide Namen. Eine Zeile, deren Kampf oder Kämpfer sich nicht eindeutig auflösen lässt, wird der Hinweis `bout_unresolved` oder `fighter_unresolved` und schreibt nichts.
- **AC-8**: Der Anschluss `nsac_pdf` liest die Ergebnis PDFs der Kommission Nevada: je Kampf Ergebnis mit Runde und Zeit, Ringrichter und Punktrichter mit Summen, als Angaben der Stufe `official`, zugeordnet zu bestehenden Kämpfen oder neu angelegt.
- **AC-9**: `GET /api/v1/bouts/{id}/reference` liefert alle Vergleichswerte des Kampfes mit Stufe und dem Status je Art; `GET /api/v1/reference/coverage` listet Kämpfe mit ihrem Status je Art, filterbar nach `has_video` und Status. Keine Antwort nennt Quelle oder Fundstelle.
- **AC-10**: Für die Abnahme von Feature 13 zeigt `GET /api/v1/reference/coverage?has_video=true&status=unchecked` keinen Kampf mehr.

## Decision

**Chosen option**: Vergleichswerte als zusammengesetzte Angaben im Feldregister von Spec 0002, aufgelöst in eigene Tabellen dieses Specs; Fehlen wird als eigene Zeile festgehalten, der Status je Art beim Lesen berechnet.

Kurze Begründung: So gelten Herkunft, Vertrauensstufe und Widerspruchsprüfung aus Spec 0002 auch hier, ohne zweite Logik. Der Anbieter steckt im Feldnamen (`punch_stats.compubox`), damit verschiedene Zähler sich nie widersprechen (sie zählen verschieden), zwei Berichte über dieselbe CompuBox Zahl aber schon. Zweitbeste Wahl waren einfache Tabellen mit Quellenspalte; sie hätten Widersprüche zwischen Berichten still überschrieben.

## Feature design

### Woher die Werte kommen

| Art | Hauptquelle | Weg |
|---|---|---|
| Schlagzahlen | Berichte mit CompuBox Zahlen (meist Summen je Kampf, selten je Runde); keine offene Datenquelle | Claude trägt sie mit Fundstelle in `reference_file` ein |
| Punktzettel | Kommission Nevada (Summen je Richter), World Boxing Ergebnisbücher (falls Wertungen enthalten), Berichte | `nsac_pdf`, `world_boxing_pdf`, `reference_file` |
| Niederschläge | Kampfberichte; keine strukturierte Quelle gefunden | `reference_file` |
| Abbruchzeit | Kommissionen, BoxRec Kampfseiten, Verbände, Berichte | `nsac_pdf`, `boxrec_web`, `dbv_web`, `reference_file` |
| Schlussquoten | The Odds API (bezahlter Schlüssel für ältere Quoten), Berichte | `the_odds_api` (später), `reference_file` |

Reihenfolge der Arbeit: zuerst Kämpfe mit Hauptvideo, darunter zuerst die, die Spec F für Messlatten auswählt.

### Datenmodell (Tabellen dieses Teilspecs, aufgelöst aus Angaben)

`bout_punch_stat` (aus `punch_stats.<anbieter>`): `bout_id`, `provider`, `round` (leer heißt ganzer Kampf), `fighter_id`, `category` (`total`, `jab`, `power`), `thrown`, `landed` (beide optional, Check `landed <= thrown`); eindeutig (`bout_id`, `provider`, `round` mit leer als 0, `fighter_id`, `category`).

`bout_knockdown` (aus `knockdowns`): `id`, `bout_id`, `ordinal` (Reihenfolge im Kampf), `round`, `time_s` (optional), `down_fighter_id`, `kind` (`knockdown`, `standing_count`); eindeutig (`bout_id`, `ordinal`).

`bout_closing_odds` (aus `closing_odds.<anbieter>`): `bout_id`, `provider`, `outcome` (`fighter`, `draw`), `fighter_id` (leer bei `draw`), `decimal_odds` (numeric 8,3, größer als 1), `observed_at`; eindeutig (`bout_id`, `provider`, `outcome`, `fighter_id`).

`reference_gap`: `bout_id`, `kind`, `reason` (`not_published`, `not_found`, `not_applicable`), `note` (optional), `checked_at`, `checked_kind` (`cli`, `system`), `import_run_id` (optional); eindeutig (`bout_id`, `kind`). Ein neuer Eintrag für dieselbe Art ersetzt den alten (Prüfpfad `reference.gap` mit altem und neuem Wert).

**Werte der Angaben** (Kämpfer immer als `fighter_id`, nie als Ecke)
| Feld | Wert |
|---|---|
| `punch_stats.<anbieter>` | `{rounds_complete, rows: [{round, fighter_id, category, thrown, landed}]}` |
| `knockdowns` | `[{round, time_s, fighter_id, kind}]` |
| `closing_odds.<anbieter>` | `{observed_at, outcomes: [{fighter_id, decimal}]}` (`fighter_id` leer heißt Unentschieden) |
| `result` (Spec 0002) | `end_round`, `end_time_s` |
| `scorecard.<platz>`, `scorecard_total.<platz>` (Spec 0002) | Punkte je Kämpfer |

Quelle einer Angabe ist, wo der Wert gelesen wurde (etwa `press` mit der Adresse des Berichts in `source_ref`); der Anbieter im Feldnamen ist, wer gezählt hat.

### Format `reference_v1`

```json
{
  "format": "reference_v1",
  "rows": [
    {
      "bout": {"boxrec_event": "960008", "boxrec_fighters": ["582826", "1194340"]},
      "kind": "punch_stats",
      "provider": "compubox",
      "value": {"rounds_complete": false, "rows": [
        {"round": null, "fighter": "582826", "category": "total", "thrown": 512, "landed": 140}
      ]},
      "source": {"code": "press", "ref": "https://…", "retrieved_at": "2026-10-29"}
    }
  ]
}
```

- `bout`: genau eine Form: `{"bout_id": …}`, `{"boxrec_event": …, "boxrec_fighters": [a, b]}` oder `{"date": …, "fighters": [name a, name b]}` (beide Namen über den Abgleich aufgelöst, Kampf dieses Paares höchstens einen Tag entfernt).
- `fighter` in Werten: BoxRec Kennung oder Name; ein Name muss gefaltet mit Ähnlichkeit ab 0,85 genau einem der beiden Kämpfer entsprechen.
- `kind`: `punch_stats`, `knockdowns`, `scorecard` (`{judge_name, rounds: [{round, points: {fighter: punkte}, deductions: {fighter: abzug}}]}`), `scorecard_total` (`{judge_name, totals: {fighter: summe}}`), `result_time` (`{end_round, end_time_s}`), `closing_odds`, `gap` (`{kind, reason, note}`).
- `source.code` muss in `source` existieren; `retrieved_at` ist Pflicht.

### Kommission Nevada (`nsac_pdf`)

Ergebnis PDFs je Kampfabend („Boxing Show Results“, 2000 bis 2026), gelesen mit `pdftotext -layout`, ein Leser je Aufbauversion mit Beispieldateien. Je Kampf: beide Namen, Ergebnis mit Methode, Runde und Zeit, Ringrichter, Punktrichter mit Summen. Kämpfe werden wie im Teilspec Quellen und Abgleich zugeordnet (Datum, Paar). Geschwärzte Felder ergeben keinen Wert und keinen Hinweis.

### Status je Art (beim Lesen)

1. Gibt es einen aufgelösten Wert dieser Art: `present` (bei Schlagzahlen zusätzlich `rounds_complete`).
2. Sonst `reference_gap` für die Art: `missing` mit Grund, oder `not_applicable`.
3. Sonst Regel: `stoppage_time` bei Punktentscheidung über die volle Distanz (`ud`, `md`, `sd`, `pts`) ist `not_applicable`; `scorecards` bei `wo` oder bei einem Abbruch (`ko`, `tko`, `rtd`, `rsc`, `rsci`, `dq`) in Runde 1 ist `not_applicable`.
4. Sonst `unchecked`.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/bouts/{id}/reference` | GET | | `punch_stats` je Anbieter, `scorecards` je Platz, `knockdowns`, `stoppage` (`end_round`, `end_time_s`), `closing_odds` je Anbieter, je Block `verification` und `disputed`; `coverage` je Art (Status, Grund, geprüft am) | angemeldet | 404 |
| `/api/v1/reference/coverage` | GET | `has_video`, `kind`, `status`, `cursor`, `limit` | Kämpfe mit Datum, Kämpfern, Status je Art | angemeldet | 422 (unbekannte Art) |

Sortierung der Abdeckung nach `bout.date` absteigend, `id`. `reference_gap.note` bleibt intern (nur `api data`). Der Vertragstest aus dem Teilspec Import deckt beide Endpunkte ab. Fehleinträge schreibt nur der Befehl `api data gap` oder eine Zeile `gap` in `reference_file`.

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Vergleichsdatei | Kampf | `bout_id`, `external_ref` (`boxrec`) oder Abgleich nach Datum und Namen |
| Vergleichsdatei | Kämpfer im Wert | BoxRec Kennung oder Name gegen die beiden Teilnehmer des Kampfes |
| Vergleichsdatei | Richterplatz | gleicher gefalteter Name an `bout_official`, sonst nächster freier Platz 1 bis 7 |
| Vergleichsdatei | Stufe | Standard der Quellart (`media` → `public_source_verified`) |
| Abdeckung | `present` | aufgelöste Zeilen in den Tabellen dieses Specs, `scorecard_round`, `bout_official.total_*`, `bout_result.end_time_s` |
| Abdeckung | `missing`, Grund | `reference_gap` |
| Abdeckung | `has_video` | `bout_video` mit `is_primary` und ohne `deleted_at` (Spec 0002) |
| Anzeige | Ecken | aufgelöste Aufstellung (Spec 0002) |

### Key invariants
- Kein Vergleichswert wird errechnet, geschätzt oder aus Teilwerten ergänzt.
- `landed <= thrown`; eine Niederschlagsrunde liegt nicht nach `end_round` (sonst Hinweis `knockdown_after_end` und keine Angabe); `end_time_s` liegt nicht über der Rundenlänge des Kampfes.
- Je Kampf und Art höchstens ein Fehleintrag.
- Kein Endpunkt nennt Quelle oder Fundstelle.

### Security model
Lesen für angemeldete Nutzer; Schreiben nur über Befehle mit Datenbankzugang und Prüfpfad. Fundstellen (Adressen von Berichten) bleiben intern.

### Critical test scenarios
- Schlagzahlen: CompuBox Summe für beide Kämpfer einspielen; zweiter Bericht mit anderer Zahl für denselben Anbieter erzeugt einen Widerspruch; Jabbr Zahlen daneben erzeugen keinen, verifies **AC-1**, **AC-7**.
- Teilwerte: nur Runden 1 bis 3 von 10 ergibt `rounds_complete = false` und keine Summe, verifies **AC-1**.
- Punktzettel: Summen von drei Richtern aus Nevada und dieselben Richter aus einem Bericht in anderer Reihenfolge ergeben drei Plätze ohne Widerspruch, verifies **AC-2**, **AC-8**.
- Niederschläge: leere Liste ergibt `present`; Niederschlag in Runde 7 bei Abbruch in Runde 5 ergibt `knockdown_after_end`, verifies **AC-3**.
- Abbruchzeit: Ergebnis `tko` Runde 3 aus BoxRec plus Zeit 1:34 aus Nevada ergibt `end_time_s = 94` ohne Widerspruch, verifies **AC-4**.
- Abdeckung: Punktentscheidung zeigt `stoppage_time` als `not_applicable`; `api data gap … not_published` ergibt `missing`; ein später gefundener Wert ergibt `present`, verifies **AC-6**.
- Auflösung: Zeile mit zwei Namen, von denen einer zu zwei Kämpfern passt, ergibt `fighter_unresolved`, verifies **AC-7**.
- Sichtbarkeit: Antworten enthalten keine Adresse eines Berichts, verifies **AC-9**.

## Build plan

Slice 2:
1. Migration `bout_punch_stat`, `bout_knockdown`, `bout_closing_odds`, `reference_gap`; Feldregister und Auflöserziele für `punch_stats`, `knockdowns`, `closing_odds` (Änderung an Spec 0002), satisfies **AC-1**, **AC-3**, **AC-4**, **AC-5**
2. Anschluss `reference_file` und Befehl `api data gap`, satisfies **AC-2**, **AC-6**, **AC-7**
3. Status je Art, beide Endpunkte, Ansicht 12.10, satisfies **AC-6**, **AC-9**
4. Anschluss `nsac_pdf`, satisfies **AC-8**
5. Laufende Arbeit: Claude sammelt für jeden Kampf mit Video die Werte oder hält ihr Fehlen fest, bis die Abdeckung keinen `unchecked` Kampf mehr zeigt, satisfies **AC-10**

Später: Anschluss `the_odds_api` (Momentaufnahmen alle 6 Stunden für Kämpfe der nächsten 14 Tage, am Kampftag stündlich; die letzte vor Kampfbeginn wird `closing_odds`), satisfies **AC-5**
