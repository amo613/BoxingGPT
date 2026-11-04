# 0010d. Erlösaufteilung

## Summary

Einnahmen eines Events (Streamverkäufe, Wettgebühren, Anteil an der Datenlizenz) werden monatlich automatisch zwischen Plattform, Veranstalter und Kämpfern aufgeteilt. Den Anteil der Plattform mit Stufen nach Volumen und die Grenzen für Veranstalter und Kämpfer gibst du in einer Datei vor; der Veranstalter wählt je Event innerhalb dieser Grenzen, wie viel an die Kämpfer geht und wie es sich auf die Kämpfe verteilt. Jede Zeile hält ihren Rechenweg fest; ausgezahlt wird nach Freigabe über Stripe Connect.

## Requirements

**User stories**:
- Als Veranstalter will ich festlegen, wie viel meine Kämpfer bekommen, und sehen, was mir zusteht.
- Als Kämpfer will ich meinen Anteil sehen und ausgezahlt bekommen.
- Als Betreiber will ich jede Zahl nachrechnen können.

**Acceptance criteria**:
- **AC-1**: Einnahmen werden als `revenue_entry` gebucht, jede mit eindeutiger `external_ref` je Quelle: Streamverkäufe (Nettobetrag aus der Stripe Buchung, Teilspec Streaming), Erstattungen (minus dem ursprünglichen Nettobetrag, `external_ref` = Kennung der Erstattung), Rückbuchungen (Kennung des Streitfalls), dabei verlorene Stripe Gebühren als eigene Quelle `fee_loss`, die nur die Plattform trägt; Wettgebühren je Kampf und Monat vom Partner (`POST /feed/v1/fees`, Partner aus dem Schlüssel, `external_ref` = Partner, Kampf, Monat; eine Wiederholung ersetzt den Betrag, solange der Monat noch nicht berechnet ist, danach wird die Differenz gebucht; der Partner meldet den Betrag in EUR, den er tatsächlich überweist); Datenlizenz je Monat vom Admin, gleichmäßig verteilt auf alle Kämpfe mit mindestens einem Livetick (`mode = live`) in diesem Monat.
- **AC-2**: `backend/config/revenue.toml` (eingecheckt, Werte von dir) legt je Quelle (`ppv`, `betting_fee`, `data_license`) den Anteil der Plattform in Basispunkten mit Stufen nach dem Volumen des Veranstalters im Kalendermonat (Summe seiner Einnahmen dieser Quelle) fest und die Grenzen für den Anteil der Kämpfer (`fighter_pool_bps_min`, `_max`, Basispunkte vom Nettobetrag). Ohne Veranstalter (eigene Events) geht dessen Teil an die Plattform.
- **AC-3**: Der Veranstalter legt im Angebot des Events `fighter_pool_bps` (ganze Zahl von 0 bis 10.000) innerhalb der Grenzen fest und optional Gewichte je Kampf seines Events; ohne Gewichte zählt jeder Kampf 1 und der Hauptkampf 2. Wettgebühren eines Kampfes gehen nur an die Kämpfer dieses Kampfes, Streamverkäufe und Datenlizenz an alle Kämpfer des Events nach Gewicht.
- **AC-4**: Aufteilung je Einnahme mit Nettobetrag N in Cent: Plattform `P = floor(N × plattform_bps / 10000)`, Kämpfertopf `F = floor(N × fighter_pool_bps / 10000)`, Veranstalter `N - P - F`; F je Kampf nach Gewicht abgerundet, je Kampf auf beide Kämpfer zu gleichen Teilen abgerundet; alle Restcents gehen an die Plattform. Damit ergibt die Summe immer genau N.
- **AC-5**: `payout.calculate` (monatlich am 3. Tag, oder vom Admin für ein Event) rechnet je Event und Beteiligtem den Sollbetrag aus allen bisherigen Einnahmen, löscht noch nicht freigegebene Zeilen und schreibt, wo Soll minus Summe aller übrigen Zeilen dieses Beteiligten nicht 0 ist, eine neue `payout_line` mit genau dieser Differenz (auch negativ) und Rechenweg (`basis`: Einnahmen je Quelle, Stufe, Anteile, Gewichte, Version der Regeln) im Status `calculated`. So gleicht die Summe aller Zeilen eines Events immer seinen Einnahmen, auch nach Erstattungen oder späten Meldungen.
- **AC-6**: Ein Admin gibt die Zeilen eines Events frei (`approved`). `payout.transfer` sperrt je Beteiligtem alle freigegebenen Zeilen (`FOR UPDATE SKIP LOCKED`), verrechnet positive und negative, überweist eine positive Summe an das verbundene Stripe Konto (getrennte Zahlungen und Überweisungen, `transfer_group` = Event, Stripe `Idempotency-Key` aus den Kennungen der Zeilen, sodass eine Wiederholung nach einem Absturz nie doppelt zahlt) und setzt `paid` mit der Überweisungskennung. Ist die Summe null oder negativ oder fehlt ein aktives Auszahlungskonto, bleiben die Zeilen `held`, bis spätere Zeilen sie decken oder das Konto aktiv ist.
- **AC-7**: Veranstalter (bestätigt, Spec 0009) und Kämpfer (bestätigt) legen ihr Auszahlungskonto über `POST /api/v1/me/payout-account` an (verbundenes Stripe Konto nach Accounts v2, Einrichtung auf der Seite von Stripe); Status `onboarding`, `active`, `restricted` kommt per Webhook.
- **AC-8**: Ansicht 12.31: Admins sehen je Event Einnahmen nach Quelle, Zeilen mit Rechenweg und Status; Veranstalter sehen das für ihre Events (`/api/v1/promoter/events/{id}/payouts`), Kämpfer ihre eigenen Zeilen im Konto (12.26).

## Decision

**Chosen option**: Buchungen und berechnete Anteile in eigenen Tabellen, Regeln mit Version in einer Datei, Wahl des Veranstalters innerhalb der Grenzen im Angebot des Events, Auszahlung per Stripe Connect nach Freigabe.

Kurze Begründung: Einnahmen und Anteile getrennt zu buchen macht jede Zahl nachrechenbar; die Regeln als Datei mit Version halten fest, was zu jedem Zeitpunkt galt. Die Freigabe vor der Auszahlung fängt Fehler, bevor Geld fließt. Zweitbeste Wahl wäre die direkte Aufteilung bei jeder Zahlung gewesen (Zieladresse in Stripe); Wettgebühren und Datenlizenz kommen aber nicht über Stripe und nur monatlich.

## Feature design

### Datenmodell

`revenue_entry`: `id`, `event_id`, `bout_id` (bei Wettgebühren und Datenlizenz), `source` (`ppv`, `betting_fee`, `data_license`, `refund`, `chargeback`, `fee_loss`), `allocates_as` (Quelle, nach deren Regeln aufgeteilt wird; bei `refund` und `chargeback` die ursprüngliche), `amount_cents` (mit Vorzeichen), `currency` (immer EUR), `month`, `external_ref` (eindeutig mit `source`), `created_at`, `updated_at`.

`payout_line`: `id`, `event_id`, `month` (Monat der Rechnung), `party_kind` (`platform`, `organization`, `fighter`), `party_id` (leer bei `platform`), `amount_cents` (auch negativ), `basis` (jsonb), `rules_version`, `status` (`calculated`, `approved`, `paid`, `held`), `stripe_transfer_id`, `approved_by`, `created_at`, `paid_at`.

`payout_account`: `id`, `party_kind` (`organization`, `fighter`), `party_id`, `stripe_account_id`, `status` (`onboarding`, `active`, `restricted`), `created_by`, `created_at`; eindeutig (`party_kind`, `party_id`).

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/feed/v1/fees` | POST | Kampf, Monat, Gebühr in Cent (EUR) | 204 | Partnerschlüssel | 401, 422 |
| `/api/v1/admin/data-license` | POST | Monat, Betrag | Buchungen | `admin` | 422 |
| `/api/v1/admin/payouts/calculate` | POST | `event_id` oder Monat | Zeilen | `admin` | 404 |
| `/api/v1/admin/payouts/approve` | POST | `event_id`, `month` | Zeilen | `admin` | 409 |
| `/api/v1/promoter/events/{id}/payouts` | GET | | Einnahmen, Zeilen mit Rechenweg | Veranstalter des Events | 403 |
| `/api/v1/admin/events/{id}/payouts` | GET | | dasselbe für Admins | `admin` | 403 |
| `/api/v1/me/payouts` | GET | | eigene Zeilen | Kämpfer, Veranstalter | |
| `/api/v1/me/payout-account` | POST | `party_kind` | Adresse der Stripe Einrichtung | Kämpfer, Veranstalter | 403, 409 (schon aktiv) |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Aufteilung | Plattformanteil, Stufe | `revenue.toml`, Volumen des Veranstalters im Monat (Summe seiner `revenue_entry`) |
| Aufteilung | Kämpferanteil, Gewichte | `event_offer.fighter_pool_bps`, `bout_weights`, sonst Standard (1, Hauptkampf 2) |
| Aufteilung | Hauptkampf | `bout.card_order` (Position 1) |
| Aufteilung | Kämpfer eines Kampfes | aufgelöste Aufstellung (Spec 0002) |
| Auszahlung | Konto | `payout_account` mit `active` |
| Datenlizenz | Kämpfe im Monat | Kämpfe mit mindestens einem `inplay_tick` mit `mode = live` im Monat (Spec 0007) |

### Key invariants

- Summe der Zeilen eines Events gleich seinen Einnahmen.
- Keine Auszahlung ohne Freigabe; eine ausgezahlte Zeile wird nie geändert.

### Security model

GA Feature: Freigabe und Datenlizenz nur Admin, jede Freigabe und Auszahlung im Prüfpfad (`payout.approve`, `payout.transfer`); Beteiligte sehen nur ihre eigenen Zeilen; Stripe Webhooks signiert.

### Configuration required

- `backend/config/revenue.toml`: Plattformanteile mit Stufen, Grenzen für Kämpfer (von dir eingetragen)
- Stripe Connect im Dashboard aktiviert

### Critical test scenarios

- Event mit 100 Käufen und Wettgebühren für zwei Kämpfe: Zeilen summieren sich zu den Einnahmen, Rechenweg vollständig, verifies **AC-1**, **AC-3**, **AC-4**.
- Veranstalter setzt den Kämpferanteil über die Grenze: 422, verifies **AC-2**, **AC-3**.
- Kämpfer ohne Konto: Zeile `held`, nach Einrichtung ausgezahlt, verifies **AC-5**, **AC-6**.
- Erstattung nach Auszahlung: nächster Lauf schreibt eine negative Zeile, die mit der nächsten positiven verrechnet wird, verifies **AC-5**, **AC-6**.
- Absturz nach der Stripe Überweisung: Wiederholung mit demselben Schlüssel zahlt nicht doppelt, verifies **AC-6**.
- 1.001 Cent auf zwei Kämpfer: Summe genau, Restcent an die Plattform, verifies **AC-4**.
- Partner meldet dieselbe Gebühr zweimal: eine Buchung, verifies **AC-1**.
- Kämpfer sieht nur eigene Zeilen, verifies **AC-7**.

## Build plan

Slice 9:
1. Migration `revenue_entry`, `payout_line`, `payout_account`; Buchungen aus Stripe, Gebühren und Datenlizenz, satisfies **AC-1**
2. `revenue.toml`, Wahl des Veranstalters, Aufteilung mit Restcents, `payout.calculate` mit Differenzzeilen und Rechenweg, satisfies **AC-2**, **AC-3**, **AC-4**, **AC-5**
3. Auszahlungskonten, Freigabe, `payout.transfer` mit Sperre, Verrechnung und Stripe Schlüssel, satisfies **AC-6**, **AC-7**
4. Ansicht 12.31 und eigene Zeilen im Konto, satisfies **AC-8**
