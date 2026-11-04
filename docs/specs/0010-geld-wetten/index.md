# 0010. Geld und Wetten: Streaming mit Bezahlung, Datenfeed, Integrität, Erlösaufteilung, Wetten auf der Liveseite

**Date**: 2026-11-04
**Status**: Proposed

## Summary

Dieses Spec legt fest, wie mit BoxingGPT Geld verdient und wie gewettet wird. Zuschauer zahlen je Event über Stripe und schauen den Stream mit Livestatistik. Wettpartner bekommen einen lückenlosen Feed mit fairen Wahrscheinlichkeiten, Sperren und dem offiziellen Ergebnis. Ein Monitor markiert auffällige Kämpfe mit Belegen. Einnahmen werden monatlich nachvollziehbar zwischen Plattform, Veranstaltern und Kämpfern aufgeteilt und über Stripe Connect ausgezahlt. Auf der Liveseite sitzt ein eigener Wettschein, der über eine von uns festgelegte Schnittstelle mit dem Partner spricht; der erste Partner ist das eigene Wettsystem eurer Firma (eigenes Projekt, Solana mit USDC). BoxingGPT selbst hält keine Wetten und kein Guthaben.

## Structure

Ein Sammelspec für fünf Scope Features (Spec J im Scope), alle auf Stufe GA. Jedes Teilspec ist für sich baubar.

| Teilspec | Feature im Scope | Inhalt |
|---|---|---|
| [0010-streaming-bezahlung.md](0010-streaming-bezahlung.md) | 37 Zuschauerstreaming und Bezahlung | Preis je Event, Stripe Checkout, signierte Wiedergabe, Aufzeichnung, Erstattung |
| [0010-datenfeed.md](0010-datenfeed.md) | 39 Datenfeed für Wettpartner | WebSocket Feed mit Nummer je Kampf, Sperre vor Quote, Nachholen, offizielles Ergebnis, Partnerkonsole |
| [0010-integritaet.md](0010-integritaet.md) | 40 Integritätsmonitor | drei Regeln, Belege, Prüfung, Meldung an Partner, Einsätze vom Partner |
| [0010-erloese.md](0010-erloese.md) | 41 Erlösaufteilung | Buchungen, Regeln mit Stufen und Grenzen, Wahl des Veranstalters, monatliche Rechnung, Auszahlung |
| [0010-wetten-liveseite.md](0010-wetten-liveseite.md) | 42 Wetten auf der Liveseite | Partnerschnittstelle, eigener Wettschein mit Wallet, Sperren, Jugendregel |

**Reihenfolge beim Bauen**: Streaming mit Bezahlung in Slice 8 (gehört zur öffentlichen Plattform); Datenfeed, Integrität, Erlöse und Wettschein in Slice 9.

## Gemeinsame Verträge (gelten für alle Teilspecs)

**Grenze zur Wettfirma**: Konten der Spieler, Guthaben, Alters und Standortprüfung, Annahme und Abrechnung von Wetten gehören dem Partner, zuerst dem eigenen Projekt eurer Wettfirma (Solana, USDC, Vault oder Orderbuch auf Basis unseres Feeds). BoxingGPT liefert Feed, Partnerschnittstelle, Wettschein und Ergebnis und nimmt Einsätze und Gebühren als Meldungen entgegen. Wettgebühren meldet der Partner in EUR, so wie er sie überweist.

**Partner**: Jeder Wettpartner ist ein `feed_partner` mit Schlüssel (nur als Hash), gebuchten Produkten und der Adresse seiner Partnerschnittstelle. Alle Partnerendpunkte liegen unter `/feed/v1/...` und verlangen den Schlüssel.

**Routen und Zugang**: Käufe und Auszahlungskonto unter `/api/v1/me/...`, Wiedergabe und Wettkonfiguration unter `/api/v1/public/...`, Auszahlungen für Veranstalter unter `/api/v1/promoter/...`, Stripe unter `/api/v1/webhooks/stripe`; Partner verbinden sich direkt mit dem API Host unter `/feed/v1/...` mit ihrem Schlüssel. `/api/v1/webhooks` und `/feed/v1` sind von Clerk und von der Zustimmungsprüfung ausgenommen (Spec 0009); alles andere folgt der Regel „standardmäßig nur Team“ aus Spec 0009. Die Partnerschnittstelle erreicht der Browser über die Weiterleitung `/api/betting/*` im Web.

**Sperren in der Datenbank**: Wer `bout.change_seq` und `bout.feed_seq` in einer Transaktion erhöht, erhöht erst `change_seq`, dann `feed_seq`; `feed_seq` steigt als letzte Anweisung vor dem Commit.

**Offizielles Ergebnis**: Abgerechnet wird nur auf eine Angabe der Stufe `official` (Spec 0002), nie auf unsere Erkennung.

**Jugend**: Feed und API liefern Jugendkämpfe mit Altersstatus ohne Sperre; auf unserer eigenen Plattform gibt es für sie nie einen Wettschein.

**Datenmodell (neu)**

| Tabelle | Teilspec |
|---|---|
| `event_offer`, `purchase` | Streaming |
| `feed_partner`, `feed_message`, `bout.feed_seq` | Datenfeed |
| `integrity_alert`, `bet_activity` | Integrität |
| `revenue_entry`, `payout_line`, `payout_account` | Erlöse |

**Wem welche Tabelle gehört (Ergänzung zu Spec 0002)**

| Spec | Tabellen |
|---|---|
| J (dieses Spec) | `event_offer`, `purchase`, `feed_partner`, `feed_message`, `integrity_alert`, `bet_activity`, `revenue_entry`, `payout_line`, `payout_account` |

**Konfiguration**: `STRIPE_SECRET_KEY`, `STRIPE_WEBHOOK_SECRET`, `CLOUDFLARE_STREAM_SIGNING_KEY_ID`, `CLOUDFLARE_STREAM_SIGNING_KEY_PEM`, `BETTING_PARTNER_ID`; `backend/config/revenue.toml` und `backend/config/integrity.toml` (eingecheckt).

**Änderungen an anderen Specs**

- **Spec 0002**: `bout.feed_seq`; Schreibwege für Ereignisse, Korrekturen und Ergebnisse rufen `feed::append` in ihrer Transaktion auf; Prüfpfadaktionen `purchase.refund`, `payout.approve`, `payout.transfer`, `integrity.review`, `feed_partner.key`.
- **Spec 0005**: `prediction.recompute` schreibt mit jeder neuen Prognose des angezeigten Modells einen `tick` in den Feed (vor dem Kampf).
- **Spec 0007**: Ticks und Sperren (auch Sperren von Hand in der API) rufen `feed::append` in ihrer Transaktion auf (Sperre vor Tick); Ticks aus Wiedergaben nie.
- **Spec 0009**: die Liste der Präfixe ohne Teamregel bekommt `/api/v1/webhooks`, `/feed/v1` und `/api/betting`; `/api/v1/webhooks` und `/feed/v1` sind auch von der Zustimmungsprüfung ausgenommen.
- **Spec 0008**: der Cloudflare Live Input wird mit `requireSignedURLs` angelegt, wenn das Event einen Preis hat.
- **design.md**: 12.25 mit Bezahlschranke und Wettschein; 12.29 bis 12.31 wie in den Teilspecs; 12.33 entworfen (Wallet, zwei Schritte, Sperrgrund).
- **Scope**: Das Wettsystem eurer Firma steht als eigenes Projekt in der Liste der zurückgestellten Themen.

## Decision

**Chosen option**: Option 1 aus [rationale.md](rationale.md): Stripe Checkout und Connect für Zahlungen und Auszahlungen, Feed als Ausgangsspeicher in Postgres mit WebSocket, feste Regeln für Integrität, Aufteilung nach Regeln mit Version und Wahl des Veranstalters, eigener Wettschein gegen eine von BoxingGPT festgelegte Partnerschnittstelle mit Wallet Unterschrift.

**Implementation skills**: `stripe-best-practices` · `connect-recommend` · `connect-required-verification-information` (`stripe/ai`, `~/.claude/skills/<name>/`) · `solana-dev` (`solana-foundation/solana-dev-skill`, `~/.claude/skills/solana-dev/`) · `axum-web-framework` (`manutej/luxor-claude-marketplace`, `~/.claude/skills/axum-web-framework/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`) · `postgres` (`timescale/pg-aiguide`, `~/.claude/skills/postgres/`) · `rust-concurrency` (`full-stack-skills/rust-skills`, `~/.claude/skills/rust-concurrency/`) · `nextjs-turbopack` (`affaan-m/ecc`, `~/.claude/skills/nextjs-turbopack/`)

## Build plan

Die Einzelschritte stehen in den Teilspecs.

Slice 8:
1. Streaming Schritte 1 bis 4 ([0010-streaming-bezahlung.md](0010-streaming-bezahlung.md)).

Slice 9:
2. Datenfeed Schritte 1 bis 4 ([0010-datenfeed.md](0010-datenfeed.md)).
3. Erlöse Schritte 1 bis 4 ([0010-erloese.md](0010-erloese.md)).
4. Wettschein Schritte 1 bis 3 ([0010-wetten-liveseite.md](0010-wetten-liveseite.md)), getestet gegen die Partner Attrappe und dann gegen das Projekt eurer Wettfirma.
5. Integrität Schritte 1 bis 3 ([0010-integritaet.md](0010-integritaet.md)).

## Consequences

**Positive**:
- Wetten, Guthaben und Prüfungen bleiben beim Partner; BoxingGPT bleibt Datenfirma.
- Der Feed ist lückenlos nachprüfbar, jede Sperre kommt vor der nächsten Quote.
- Jede ausgezahlte Zahl hat einen gespeicherten Rechenweg.
- Eine Schnittstelle bedient die eigene Wettfirma und spätere fremde Partner.

**Negative / tradeoffs**:
- Stripe nimmt Gebühren je Zahlung und Auszahlung; Steuer über Stripe Tax kostet zusätzlich.
- Datenlizenz wird vereinfacht gleich auf die Kämpfe des Monats verteilt.
- Ohne Meldungen des Partners zu Einsätzen bleibt die Regel zu Wettbewegungen stumm.
- Der Wettschein hängt an der Verfügbarkeit der Partnerschnittstelle.

**Neutral**:
- Neue Endpunkte unter `/feed/v1`, neue Konfigurationsdateien, Webhooks von Stripe.

## Follow-up

- [ ] Stripe MCP Server (`mcp.stripe.com`) beim Bauen verbinden (Testdaten, Produkte).
- [ ] Anschluss für Partner mit Spielerkonten statt Wallet (Kontoverknüpfung) in der Partnerschnittstelle, sobald ein solcher Partner kommt.
- [ ] Neue Skills (`stripe-best-practices`, `connect-recommend`, `connect-required-verification-information`, `solana-dev`) im passenden `AGENTS.md` eintragen (`/audit` oder `/sync`).

## Rationale

Begründung und verworfene Optionen: siehe [rationale.md](rationale.md).
