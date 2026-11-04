# 0010e. Wetten auf der Liveseite

## Summary

Auf der Stream und Live Seite sitzt ein eigener Wettschein im Designsystem: Märkte zum laufenden Kampf mit den Quoten des Partners, Bestätigung in zwei Schritten. Die Wette nimmt immer der Partner an, zuerst das eigene Wettsystem eurer Firma (eigenes Projekt, Solana mit USDC). Dafür legt BoxingGPT eine Partnerschnittstelle fest, die jeder Partner bereitstellt: Berechtigung prüfen (Alter, Standort), Quote holen, Wette abgeben (direkt angenommen oder als Transaktion, die der Nutzer mit seiner Wallet unterschreibt), Status. Gesperrte Märkte und Jugendkämpfe nehmen nie Wetten an.

## Requirements

**User stories**:
- Als Fan will ich auf den laufenden Kampf wetten, ohne die Seite zu verlassen.
- Als Wettpartner will ich Wetten nur annehmen, wenn der Markt offen und der Nutzer berechtigt ist.

**Acceptance criteria**:
- **AC-1**: Partnerschnittstelle `betting_partner_api_v1` (von BoxingGPT festgelegt, vom Partner bereitgestellt, Adresse in `feed_partner.betting_api_url`; der Browser ruft sie über eine Weiterleitung im Web auf, `/api/betting/*`, die die Adresse des Besuchers als `X-Forwarded-For` mitgibt, damit es weder CORS noch eine eigene Freigabe in der Content Security Policy braucht): `GET /v1/eligibility?wallet=` (berechtigt ja oder nein mit Gründen `age_unverified`, `location_blocked`, `wallet_missing`, dazu Adresse zur Prüfung beim Partner), `GET /v1/markets?bout_id=` (angebotene Quoten je Markt und Ausgang mit Status), `POST /v1/quotes` (Kampf, Markt, Ausgang, Einsatz, Wallet und die `seq` des Ticks, auf dem die Anzeige beruht; Antwort Quote, Höchsteinsatz, Ablauf höchstens bis `valid_until` dieses Ticks), `POST /v1/bets` (Quote, Wallet; Antwort `accepted` oder `requires_signature` mit unsignierter Transaktion). Verbindliche Regel für Partner: Eine Wette wird abgelehnt (`rejected`, Grund `market_locked`), wenn im Feed nach der `seq` der Quote eine Sperre dieses Marktes kam oder die Quote abgelaufen ist; `POST /v1/bets/{id}/submitted` (Signatur), `GET /v1/bets/{id}` und `GET /v1/bets?wallet=` (Status `pending`, `accepted`, `rejected` mit Grund, `settled` mit Auszahlung). Das Format steht als OpenAPI Datei unter `/docs/betting-partner-api`.
- **AC-2**: Der Wettschein erscheint auf 12.25 und 12.32 nur für Kämpfe mit `adult_eligible = true`, die der Partner anbietet, und schließt sich, wenn der Wert sich während des Kampfes ändert; Märkte: Sieger, Methode, Runde, Gewinner der laufenden Runde (Spec 0007). Am Desktop seitlich, auf dem Handy als Blatt von unten; Bestätigung in zwei Schritten (Auswahl und Einsatz, dann „Wette abgeben“ mit Quote und möglichem Gewinn).
- **AC-3**: Vor der ersten Wette verbindet der Nutzer seine Wallet (Solana Wallet Standard, etwa Phantom, Solflare, Backpack) und der Wettschein fragt die Berechtigung ab; ohne Berechtigung zeigt er den Grund und den Weg zur Prüfung beim Partner und nimmt keine Wette an.
- **AC-4**: Ist ein Markt nach unserem Status gesperrt oder geschlossen (Spec 0007, über `GET /api/v1/public/live` und die WebSocket Meldungen, mit Ablauf nach `valid_until`), oder meldet der Partner ihn als gesperrt, sind die Quoten ausgegraut mit Grund in `--warn`, und der Knopf ist aus. Wird während der Bestätigung gesperrt, bricht der Wettschein ab.
- **AC-5**: Bei `requires_signature` entschlüsselt der Wettschein die Transaktion vor der Unterschrift und bricht ab, wenn sie andere Programme als `feed_partner.allowed_programs` enthält, einen anderen Token als USDC bewegt oder mehr als den Einsatz der Quote; angezeigt werden die entschlüsselten Werte (Einsatz, Token, Empfänger), nicht Texte des Partners. Danach lässt er die Transaktion von der verbundenen Wallet unterschreiben und senden, meldet die Signatur an den Partner und zeigt den Status bis `accepted` oder `rejected`; abgelaufene Quoten führen zu einer neuen Quote mit Hinweis, nie zu einer stillen Annahme.
- **AC-6**: Der Wettschein zeigt die offenen und abgerechneten Wetten der verbundenen Wallet (`GET /v1/bets?wallet=`).
- **AC-7**: BoxingGPT speichert keine Wetten und kein Guthaben; Abrechnung macht der Partner auf das offizielle Ergebnis aus dem Feed (Teilspec Datenfeed AC-5). Einsätze meldet der Partner über `POST /feed/v1/bet-activity` (Teilspec Integrität), Gebühren über `POST /feed/v1/fees` (Teilspec Erlöse).

## Decision

**Chosen option**: Eigener Wettschein in der Next.js App gegen eine von BoxingGPT festgelegte Partnerschnittstelle, die sowohl direkte Annahme als auch das Unterschreiben mit einer Solana Wallet abdeckt; der Partner hält Konten, Guthaben, Prüfungen und Abrechnung.

Kurze Begründung: Der Wettschein steht so direkt und einheitlich in der App, und weil eure Firma selbst der erste Partner ist, kann die Schnittstelle genau zu ihrem Solana System passen; fremde Partner können dieselbe Schnittstelle später bedienen. BoxingGPT bleibt frei von Wetten und Guthaben, wie die Trennung der Firmen es vorsieht. Zweitbeste Wahl wäre der eingebettete Wettschein des Partners gewesen; weniger Arbeit, aber kein einheitliches Bild.

## Feature design

### Ablauf einer Wette

1. Wallet verbinden, `GET /v1/eligibility`.
2. Markt und Ausgang wählen (Quoten aus `GET /v1/markets`, alle 2 s abgefragt, solange der Wettschein offen ist), Einsatz eingeben, `POST /v1/quotes`.
3. „Wette abgeben“: unser Status muss offen sein; `POST /v1/bets`.
4. `requires_signature`: Wallet unterschreibt und sendet, `POST /v1/bets/{id}/submitted`; Status abfragen bis zum Ergebnis. `accepted`: sofort bestätigt.

Wallet im Browser über `@solana/react` mit `@solana/kit-plugin-wallet` (Wallet Standard), wie es der Skill `solana-dev` empfiehlt; die Transaktion baut der Partner, der Wettschein unterschreibt und sendet sie nur.

### Datenmodell

Keine neue Tabelle; die Adresse der Schnittstelle steht in `feed_partner.betting_api_url`, der aktive Partner für den Wettschein in `BETTING_PARTNER_ID`.

### API surface (BoxingGPT)

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/public/betting-config` | GET | | Adresse der Partnerschnittstelle, unterstützte Märkte | offen | |
| `/docs/betting-partner-api` | GET | | OpenAPI der Partnerschnittstelle | offen | |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Wettschein sichtbar | Jugend | `adult_eligible` der öffentlichen API (Spec 0009) |
| Wettschein | Quoten | `GET /v1/markets` des Partners |
| Sperre | unser Status | `market_status` aus Spec 0007 über die öffentliche Liveabfrage, Ablauf `valid_until` |
| Berechtigung | Alter, Standort | `GET /v1/eligibility` des Partners |
| Wette | Annahme, Signatur | `POST /v1/bets` des Partners, Wallet des Nutzers |
| Quote | Bezug | `seq` und `valid_until` des neuesten Ticks aus der öffentlichen Liveabfrage |
| Prüfung der Transaktion | erlaubte Programme | `feed_partner.allowed_programs` über `/api/v1/public/betting-config` |

### Key invariants

- Kein Knopf „Wette abgeben“ bei gesperrtem, geschlossenem oder abgelaufenem Status oder bei Jugendkämpfen.
- BoxingGPT hält keine Wetten und kein Guthaben.

### Security model

GA Feature: Die Wallet unterschreibt nur im Gerät des Nutzers; BoxingGPT sieht keine Schlüssel; die Partnerschnittstelle wird nur über `https` und aus dem Browser aufgerufen; die Seite zeigt vor jeder Unterschrift Einsatz, Quote und Empfänger.

### Configuration required

- `BETTING_PARTNER_ID`: aktiver Partner für den Wettschein

### Critical test scenarios

- Partner Attrappe mit `requires_signature`: Wallet unterschreibt, Wette `accepted`, verifies **AC-1**, **AC-5**.
- Knockdown während der Bestätigung: Wettschein bricht ab, Grund sichtbar, verifies **AC-4**.
- Nicht berechtigte Wallet: Grund und Weg zur Prüfung, keine Wette, verifies **AC-3**.
- Jugendkampf: kein Wettschein, verifies **AC-2**.
- Abgelaufene Quote: neue Quote mit Hinweis, verifies **AC-5**.
- Transaktion mit fremdem Programm oder höherem Betrag: Abbruch vor der Unterschrift, verifies **AC-5**.
- Sperre nach der Quote: Partner lehnt mit `market_locked` ab, verifies **AC-1**.

## Build plan

Slice 9:
1. OpenAPI der Partnerschnittstelle und eine Partner Attrappe für Tests, satisfies **AC-1**, **AC-7**
2. Wettschein mit Wallet, Berechtigung, Quote und zwei Schritten, satisfies **AC-2**, **AC-3**, **AC-6**
3. Sperren aus unserem Status und vom Partner, Unterschrift und Status, satisfies **AC-4**, **AC-5**
