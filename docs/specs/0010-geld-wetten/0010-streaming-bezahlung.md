# 0010a. Zuschauerstreaming und Bezahlung

## Summary

Ein Veranstalter legt je Event einen Preis fest oder stellt es gratis. Zuschauer zahlen mit Stripe (Karte, Apple Pay, Google Pay) und schauen sofort; daneben läuft die Livestatistik. Bezahlte Streams sind über kurzlebige, signierte Wiedergabeadressen von Cloudflare geschützt; Käufer sehen das Event danach noch 30 Tage als Aufzeichnung. Rückerstattungen macht ein Admin.

## Requirements

**User stories**:
- Als Veranstalter will ich einen Preis festlegen oder mein Event gratis zeigen.
- Als Fan will ich mit wenigen Klicks bezahlen und sofort den Kampf mit Statistik sehen.

**Acceptance criteria**:
- **AC-1**: `PUT /api/v1/promoter/events/{id}/offer` legt für ein Event der eigenen Organisation den Preis fest (`price_cents`, 0 heißt gratis, Währung EUR) samt Verkaufsstart und Anteilen (Teilspec Erlöse; Grenzen aus `revenue.toml`, Gewichte nur für Kämpfe dieses Events). Sobald die erste Checkout Session entsteht, ist das Angebot gesperrt (`locked_at`, gesetzt in derselben Transaktion), Änderungen ergeben 409 `offer_locked`. Hat das Event schon einen Cloudflare Live Input ohne Signaturpflicht, schaltet das Speichern eines Preises sie über die Cloudflare API ein. Verkauft wird ab `sales_open_at` bis 30 Tage nach dem Event.
- **AC-2**: „Kaufen“ (angemeldet, Spec 0009) erzeugt über `POST /api/v1/me/events/{id}/checkout` eine Stripe Checkout Session (`mode = payment`, Währung EUR, automatische Steuer über Stripe Tax, `client_reference_id` = Kauf, `transfer_group` = Event) und leitet dorthin. Der Webhook `/api/v1/webhooks/stripe` (Signatur geprüft) setzt bei `checkout.session.completed` den Kauf per Upsert über die Session Kennung auf `paid`, holt den Nettobetrag aus der Buchung der Zahlung (PaymentIntent mit `latest_charge.balance_transaction`, nur EUR, sonst Hinweis an die Admins) und schreibt die Einnahme in derselben Transaktion (`external_ref` = Session). `checkout.session.expired` und `checkout.session.async_payment_failed` setzen `failed`. Kommt eine Erstattung oder Rückbuchung vor der Zahlungsmeldung an, wird erst die Zahlung nachgeholt. Je Konto und Event höchstens ein bezahlter Kauf (409 `already_purchased`).
- **AC-3**: Die Streamseite `/<sprache>/events/<slug>/watch` (12.25) holt für Berechtigte (gratis, bezahlter Kauf, Team, Veranstalter des Events) über `GET /api/v1/public/events/{id}/playback` (mit Anmeldung, wenn vorhanden) ein signiertes Wiedergabetoken für den Cloudflare Live Input der Sitzung (Spec 0008, `requireSignedURLs`), 1 Stunde gültig und von der Seite vor Ablauf erneuert; ohne Berechtigung 402 mit Preis. Gratis Events brauchen kein Konto.
- **AC-4**: Nach dem Event sehen Käufer die Aufzeichnung von Cloudflare 30 Tage lang über dieselbe Seite (gratis Events ohne Frist).
- **AC-5**: Neben dem Bild zeigt die Seite die Livestatistik: Rundenspiegel, Siegwahrscheinlichkeit und letzte Ereignisse aus `GET /api/v1/public/live` und den öffentlichen Kennzahlen (Spec 0009), auf dem Handy als Tabs unter dem Video.
- **AC-6**: Ein Admin erstattet einen Kauf über `POST /api/v1/admin/purchases/{id}/refund` (ganz, Grund Pflicht); die Aktion ruft nur Stripe auf (Prüfpfad `purchase.refund`), gebucht wird über den Webhook `charge.refunded`: Kauf `refunded`, keine neuen Tokens mehr (das letzte läuft spätestens nach einer Stunde ab), Einnahmen nach Teilspec Erlöse AC-1 (Kennung der Erstattung, verlorene Gebühr an die Plattform). Eine Rückbuchung der Bank (`charge.dispute.created`) wird ebenso gebucht und den Admins gemeldet.
- **AC-7**: Jugendkämpfe erscheinen im Stream wie alle anderen; die Wettangebote fehlen dort (Teilspec Wetten).

## Decision

**Chosen option**: Stripe Checkout für einmalige Zahlungen je Event mit Stripe Tax, Berechtigung in unserer Datenbank, signierte Cloudflare Tokens mit kurzer Laufzeit.

Kurze Begründung: Checkout liefert Karte, Apple Pay, Google Pay, Belege und Steuer ohne eigenes Zahlformular; dieselbe Stripe Plattform zahlt über Connect die Anteile aus (Teilspec Erlöse). Kurze Tokens machen eine Erstattung wirksam, ohne Verbindungen hart zu trennen. Zweitbeste Wahl wäre ein Abo für alle Events gewesen; der Scope verlangt Preise je Event, ein Abo kann später dazukommen.

## Feature design

### Datenmodell

`event_offer`: `event_id` (Primärschlüssel), `price_cents`, `currency`, `sales_open_at`, `fighter_pool_bps`, `bout_weights` (jsonb), `locked_at` (erster Verkauf), `updated_by`, `updated_at`.

`purchase`: `id`, `user_id`, `event_id`, `amount_cents`, `currency`, `status` (`pending`, `paid`, `refunded`, `failed`), `stripe_checkout_session_id` (eindeutig), `stripe_payment_intent_id`, `created_at`, `paid_at`, `refunded_at`; eindeutig (`user_id`, `event_id`) für `paid`.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/promoter/events/{id}/offer` | PUT | Preis, Verkaufsstart, Anteile | Angebot | Veranstalter des Events | 403, 409 `offer_locked`, 422 (Anteile außerhalb der Grenzen) |
| `/api/v1/me/events/{id}/checkout` | POST | | Adresse der Checkout Session | angemeldet | 404, 409 `already_purchased`, `sales_closed` |
| `/api/v1/webhooks/stripe` | POST | Stripe Ereignis | 200 | Stripe Signatur | 400 |
| `/api/v1/public/events/{id}/playback` | GET | | Wiedergabeadresse mit Token, Ablauf | offen oder angemeldet | 402 (mit Preis), 404, 409 (noch kein Stream) |
| `/api/v1/admin/purchases/{id}/refund` | POST | `reason` | Kauf | `admin` | 404, 409 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Kauf | Preis | `event_offer.price_cents` |
| Kauf | Nettobetrag | Stripe Buchung (`balance_transaction`) der Zahlung |
| Wiedergabe | Live Input | `live_session.viewer_playback_id` der Sitzung im Status `live` (Spec 0008) |
| Wiedergabe | Aufzeichnung | Cloudflare Aufzeichnung desselben Inputs (Video Kennung aus der Cloudflare API zum Input der beendeten Sitzung) |
| Token | Signatur | Cloudflare Signaturschlüssel (`CLOUDFLARE_STREAM_SIGNING_KEY_ID`, `..._PEM`) |
| Berechtigung | Kauf | `purchase.status = paid`, Aufzeichnung bis 30 Tage nach `event.date` |

### Key invariants

- Kein Token ohne Berechtigung; jedes Token höchstens 1 Stunde gültig.
- Jede Zahlung, Erstattung und Rückbuchung erzeugt genau eine Einnahme.

### Security model

GA Feature: Webhooks nur mit gültiger Stripe Signatur und wiederholbar; Preise nur vom Veranstalter des Events; Erstattungen nur Admin mit Prüfpfad; keine Kartendaten bei uns.

### Configuration required

- `STRIPE_SECRET_KEY`, `STRIPE_WEBHOOK_SECRET`; Stripe Tax im Dashboard aktiviert
- `CLOUDFLARE_STREAM_SIGNING_KEY_ID`, `CLOUDFLARE_STREAM_SIGNING_KEY_PEM`

### Critical test scenarios

- Veranstalter setzt 9,99 €, Fan kauft mit Testkarte, Stream startet mit Token, verifies **AC-1**, **AC-2**, **AC-3**.
- Webhook doppelt zugestellt: ein Kauf, eine Einnahme, verifies **AC-2**.
- Ohne Kauf: 402 mit Preis; gratis Event ohne Konto: Stream, verifies **AC-3**.
- Erstattung: kein neues Token, negative Einnahme, verifies **AC-6**.
- Aufzeichnung am Tag 29 sichtbar, am Tag 31 nicht, verifies **AC-4**.

## Build plan

Slice 8:
1. Migration `event_offer`, `purchase`; Angebot des Veranstalters mit Sperre nach erstem Verkauf, satisfies **AC-1**
2. Checkout, Webhook, Einnahme, satisfies **AC-2**
3. Signierte Wiedergabe live und als Aufzeichnung, Streamseite mit Livestatistik, satisfies **AC-3**, **AC-4**, **AC-5**, **AC-7**
4. Erstattung und Rückbuchung, satisfies **AC-6**
