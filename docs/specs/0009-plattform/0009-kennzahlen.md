# 0009e. Produktkennzahlen

## Summary

BoxingGPT zählt seine Nutzung selbst, in der eigenen Datenbank und nur mit Zustimmung: Seitenaufrufe, Profil und Eventaufrufe, gesehene Liveminuten, Anträge. Konten und Anmeldungen zählt der Server ohnehin. Eine schlichte interne Übersicht (12.28) zeigt aktive Nutzer, Anmeldungen, Zuschauer je Event und Wiederkehr. Getrennt von der Fehlerüberwachung; Ereignisse werden nach 13 Monaten gelöscht.

## Requirements

**User stories**:
- Als Projektinhaber will ich sehen, wie viele Menschen die Plattform nutzen, wiederkommen und Livekämpfe schauen.

**Acceptance criteria**:
- **AC-1**: `POST /api/v1/telemetry` nimmt bis zu 20 Ereignisse je Aufruf an, nur mit Namen aus der festen Liste (`page_view`, `profile_view`, `event_view`, `live_view_minute`). Ob gezählt wird, entscheidet allein das Cookie `bgpt_consent=1`; ohne es verwirft der Endpunkt alles mit 204. Begrenzt auf 60 Aufrufe je Minute und Adresse und je anonymer Kennung.
- **AC-2**: Die anonyme Kennung (`bgpt_aid`, zufällig, 12 Monate) setzt die Seite erst nach der Zustimmung; angemeldet kommt die Nutzerkennung dazu. Die Zeit eines Ereignisses ist die Empfangszeit des Servers. `live_view_minute` sendet die Seite einmal je gesehener Minute mit der Kennung des Kampfes; je Person, Kampf und Minute zählt höchstens eines.
- **AC-3**: Ansicht 12.28 (für `admin` und `analyst`, Daten über `GET /api/v1/metrics`) zeigt für einen wählbaren Zeitraum: aktive Personen je Tag, Woche und Monat (verschiedene Personen mit einem Ereignis; Person = Nutzerkennung, sonst anonyme Kennung), neue Konten je Woche (aus `app_user`), offene und bestätigte Ansprüche (aus `account_claim`), Zuschauer und Zuschauerminuten je Event, Wiederkehr als Wochenkohorten über 12 Wochen, meistbesuchte Seiten. Gerechnet beim Lesen; bei 1 Million Ereignissen höchstens 2 s.
- **AC-4**: Der Auftrag `telemetry.prune` löscht täglich Ereignisse, die älter als 13 Monate sind.
- **AC-5**: Nutzungszahlen laufen nie über die Fehlerüberwachung. Ereignisse enthalten keine Namen, Mails oder freien Texte: `path` wird nur angenommen, wenn er zu einer öffentlichen Route passt, und als Vorlage gespeichert (etwa `/[lang]/fighters/[slug]`, ohne Abfrageteil); Pfade unter `/camera`, `/invite` und `/app` werden verworfen; `props` nur mit festen Schlüsseln je Name und Kennungen als Werte.

## Decision

**Chosen option**: Eine Tabelle zum Anhängen in Postgres, ein Endpunkt mit fester Liste, Auswertung beim Lesen, eigene schlichte Übersicht.

Kurze Begründung: Deine Wahl; kein neuer Dienst, die Zahlen liegen neben den übrigen Daten, und bei der erwarteten Menge reicht Rechnen beim Lesen. Zweitbeste Wahl wäre ein Dienst wie PostHog gewesen; mehr Auswertungen fertig, aber ein weiterer Anbieter.

## Feature design

### Datenmodell

`product_event` (nur anhängen): `id` (uuid v7), `occurred_at` (Empfangszeit), `name`, `anonymous_id`, `user_id`, `person_key` (Nutzerkennung, sonst anonyme Kennung), `path` (Routenvorlage), `props` (jsonb, je Name feste Schlüssel, etwa `bout_id`, `event_id`, `fighter_id`, `lang`); Indizes (`occurred_at`), (`name`, `occurred_at`), (`person_key`, `occurred_at`); eindeutig (`person_key`, `props.bout_id`, Minute) für `live_view_minute`.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/telemetry` | POST | Liste von Ereignissen | 204 | offen, begrenzt | 413 (über 20), 429 |
| `/api/v1/metrics` | GET | `from`, `to` | Zahlen nach AC-3 | `admin`, `analyst` | 403 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Zählen erlaubt | Zustimmung | Cookie `bgpt_consent` |
| Aktive Personen | Kennung | `person_key` |
| Neue Konten | Anzahl | `app_user.created_at` |
| Zuschauer je Event | Personen, Minuten | `live_view_minute` mit `props.bout_id`, Kampf zu Event über `bout.event_id` |
| Wiederkehr | Kohorte | Woche des ersten Ereignisses je Kennung |

### Key invariants

- Kein Ereignis ohne Zustimmung, keine persönlichen Angaben in Ereignissen.

### Security model

Schreiben offen mit Begrenzung, Lesen nur intern.

### Critical test scenarios

- Ohne Zustimmung: 204, nichts gespeichert, verifies **AC-1**.
- Mit Zustimmung und Anmeldung: Ereignis mit beiden Kennungen, verifies **AC-2**.
- Übersicht mit Testdaten: Kohorten und Zuschauerminuten stimmen, unter 2 s bei 1 Million Zeilen, verifies **AC-3**.
- Altes Ereignis nach 13 Monaten gelöscht, verifies **AC-4**.
- Unbekannter Name, freier Text oder Pfad `/camera/...`: abgelehnt, verifies **AC-5**.
- Gleiche Liveminute doppelt gesendet: einmal gezählt, verifies **AC-2**.

## Build plan

Slice 8:
1. Migration `product_event`, Endpunkt mit Liste, Zustimmung und Begrenzung, Kennung nach Zustimmung, satisfies **AC-1**, **AC-2**, **AC-5**
2. Übersicht 12.28 mit Abfragen und Indizes, satisfies **AC-3**
3. `telemetry.prune`, satisfies **AC-4**
