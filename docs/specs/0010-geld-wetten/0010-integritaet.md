# 0010c. Integritätsmonitor

## Summary

Feste Regeln suchen auffällige Kampfverläufe: ein plötzlicher Leistungseinbruch vor einer Niederlage oder einem Abbruch, ein Abbruch ohne vorherigen Schaden, und Einsätze, die auffällig vor einer großen Bewegung der Wahrscheinlichkeit kommen. Jeder Fund wird mit Belegstellen im Video gemeldet, vom Team geprüft und, für Partner mit diesem Produkt, über den Feed gemeldet.

## Requirements

**User stories**:
- Als Team will ich auffällige Kämpfe automatisch markiert bekommen, mit Stellen im Video.
- Als Wettpartner will ich Hinweise auf Manipulation früh erhalten.

**Acceptance criteria**:
- **AC-1**: Regel `output_collapse`: Fallen die geworfenen Schläge je Minute eines Kämpfers in einer Runde unter 50 % seines Mittels der vorigen Runden (ab Runde 3) und verliert er diese Runde (Mehrheitswahrscheinlichkeit der Rundenwertung, Spec 0005c, unter 0,5; ohne Rundenwertung weniger gelandete als kassierte Schläge) oder den Kampf innerhalb der nächsten Runde, entsteht ein Fund. Runden mit einer Sperre `no_data` (Spec 0007) zählen nicht. Live geprüft bei jedem `round_end`, abschließend nach dem Kampf.
- **AC-2**: Regel `stoppage_without_damage`: Endet ein Kampf durch KO, TKO oder Aufgabe und liegt der Schaden des Verlierers in den 60 s davor (`D`, mit derselben Funktion wie in Spec 0007a aus den Ereignissen gerechnet) unter dem 10. Perzentil aller Abbrüche im Korpus derselben Ebene und gab es in den 30 s davor keinen Knockdown, entsteht ein Fund. Gibt es weniger als `min_corpus_n` (Standard 50) Abbrüche dieser Ebene, prüft die Regel nicht.
- **AC-3**: Regel `betting_anomaly` (nur Siegmarkt): Liegen die gemeldeten Einsätze (`bet_activity`) auf einen Ausgang in einer Minute über dem Fünffachen des Medians der Minuten mit Einsätzen in diesem Kampf (erst ab `min_minutes`, Standard 5) und über `min_stake` aus `integrity.toml`, und steigt die Wahrscheinlichkeit dieses Ausgangs innerhalb der folgenden 3 Minuten um mindestens 0,15, entsteht ein Fund.
- **AC-4**: Jeder Fund (`integrity_alert`) nennt Regel, Schwere (`low`, `medium`, `high` nach Regel und Wert), Wert, Belege (Ereignisse, Runden und Videozeiten, Wahrscheinlichkeitsverlauf, Einsätze) und hat den Status `open`, bis das Team ihn mit Notiz auf `cleared` oder `escalated` setzt (Prüfpfad). Ändert eine Korrektur die Grundlage (`change_seq`), wird die Regel neu geprüft und derselbe Fund aktualisiert oder als `cleared` mit Grund `correction` geschlossen.
- **AC-5**: Ansicht 12.30 (nur `admin` und `analyst`) listet Funde mit Grund, Schwere (Text plus `--warn`), Belegstellen mit Sprung ins Video und Prüfstatus.
- **AC-6**: Funde ab `medium` gehen als `integrity_alert` an Partner mit dem Produkt `integrity` (Teilspec Datenfeed, geschrieben in der Transaktion des Fundes oder seiner Prüfung); eine spätere Prüfung folgt als Aktualisierung derselben Kennung.
- **AC-7**: `POST /feed/v1/bet-activity` nimmt vom Partner Einsätze je Kampf, Markt, Ausgang und Minute (UTC, auf die Minute abgeschnitten) an: Summe in EUR Cent (der Partner rechnet USDC zum Zeitpunkt der Meldung um) und Anzahl; eine Wiederholung derselben Minute ersetzt sie.

## Decision

**Chosen option**: Drei feste, erklärbare Regeln mit Schwellen in einer Datei, geprüft live und nach dem Kampf, Einsätze vom Partner gemeldet.

Kurze Begründung: Feste Regeln lassen sich jedem Partner und Prüfer erklären und brauchen keine Trainingsdaten zu Manipulation, die es noch nicht gibt. Die Daten dafür sind schon da (Kennzahlen, Rundenwertung, Schaden aus Spec 0007). Zweitbeste Wahl wäre ein Modell für Ausreißer gewesen; ohne bekannte Fälle nicht prüfbar.

## Feature design

### Datenmodell

`integrity_alert`: `id`, `bout_id`, `rule`, `severity`, `score`, `evidence` (jsonb), `status` (`open`, `cleared`, `escalated`), `reviewed_by`, `reviewed_at`, `note`, `created_at`, `updated_at`; eindeutig (`bout_id`, `rule`, Runde) für offene Funde.

`bet_activity`: `partner_id`, `bout_id`, `market`, `outcome`, `minute` (Beginn der Minute), `stake_total` (EUR in Cent), `bet_count`, `received_at`; Primärschlüssel (`partner_id`, `bout_id`, `market`, `outcome`, `minute`).

Auftrag `integrity.check` (bei `round_end`, nach `bout_end` und nach jeder Meldung von Einsätzen, je Kampf entdoppelt).

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/integrity/alerts` | GET | `status`, `severity`, `cursor`, `limit` | Funde | `admin`, `analyst` | 403 |
| `/api/v1/integrity/alerts/{id}` | PATCH | `status`, `note` | Fund | `admin`, `analyst` | 404, 409 |
| `/feed/v1/bet-activity` | POST | Liste von Minuten | 204 | Partnerschlüssel | 401, 422 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| `output_collapse` | Schläge je Minute | Kennzahlen je Runde (Spec 0002c) |
| `output_collapse` | Runde verloren | Mehrheitswahrscheinlichkeit der Rundenwertung (Spec 0005c) |
| `stoppage_without_damage` | Schaden | Merkmal `D` aus Spec 0007a |
| `stoppage_without_damage` | Vergleich | Perzentile aller Abbrüche des Korpus je Ebene, nachts berechnet |
| `betting_anomaly` | Einsätze | `bet_activity` |
| `betting_anomaly` | Bewegung | `inplay_tick` (Spec 0007) |
| Schwellen | Werte | `backend/config/integrity.toml` |

### Key invariants

- Jeder Fund hat Belege mit Videozeit.
- Ein Fund wird nie gelöscht, nur geprüft.

### Security model

GA Feature: Funde nur für das Team und Partner mit Produkt `integrity`; Prüfungen im Prüfpfad; Einsätze nur vom Partnerschlüssel.

### Configuration required

- `backend/config/integrity.toml`: Schwellen der drei Regeln, `min_stake`

### Critical test scenarios

- Kampf mit Einbruch in Runde 5 und Abbruch in Runde 6: Fund `output_collapse`, verifies **AC-1**.
- KO ohne Schaden und ohne Knockdown davor: Fund, verifies **AC-2**.
- Großer Einsatz zwei Minuten vor einem Knockdown in diese Richtung: Fund, verifies **AC-3**.
- Prüfung `cleared` mit Notiz im Prüfpfad, Partner bekommt die Aktualisierung, verifies **AC-4**, **AC-6**.
- 12.30 springt zur Belegstelle im Video, verifies **AC-5**.

## Build plan

Slice 9:
1. Migration `integrity_alert`, `bet_activity`; Meldung der Einsätze, satisfies **AC-7**
2. Drei Regeln mit `integrity.check` und Belegen, satisfies **AC-1**, **AC-2**, **AC-3**, **AC-4**
3. Ansicht 12.30, Meldung an Partner über den Feed, satisfies **AC-5**, **AC-6**
