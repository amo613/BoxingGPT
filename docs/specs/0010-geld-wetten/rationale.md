# 0010. Geld und Wetten: Begründung

## Context

BoxingGPT verdient Geld über Streaming, Datenlizenzen und Anteile an Wettgebühren; Veranstalter und Kämpfer sollen nachvollziehbar mitverdienen. Gewettet wird nicht bei BoxingGPT selbst, sondern beim Partner: zuerst beim eigenen Wettsystem der Firma des Projektinhabers, das als eigenes Projekt auf der Solana Blockchain mit USDC entsteht und Quoten sowie Vault oder Orderbuch auf die Daten von BoxingGPT stützt; später können lizenzierte Partner dazukommen.

Für Wetten zählen Reihenfolge und Vollständigkeit: Eine Quote nach einem Knockdown darf nie vor der Sperre ankommen, und ein Partner muss nach einem Verbindungsabbruch jede verpasste Nachricht nachholen können. Abgerechnet werden darf nur auf das offizielle Ergebnis. Zahlungen und Auszahlungen an viele Beteiligte brauchen einen Zahlungsdienst mit Aufteilung und eine Buchhaltung, die jede Zahl nachrechenbar macht.

Der Projektinhaber hat festgelegt: Stripe mit Connect; der Veranstalter wählt die Anteile seiner Kämpfer innerhalb vorgegebener Grenzen; ein eigener Wettschein direkt in der App über eine von BoxingGPT festgelegte Schnittstelle; das Wettsystem selbst ist ein eigenes Projekt.

## Options considered

### Option 1: Stripe Checkout und Connect, Feed als Ausgangsspeicher, eigener Wettschein gegen eigene Partnerschnittstelle (gewählt)

**Pros**: Zahlungen, Steuer und Auszahlungen aus einer Hand; lückenloser Feed mit einfacher Technik; Wettschein einheitlich in der App und passend zum Solana Projekt; BoxingGPT hält kein Guthaben.
**Cons**: Stripe Gebühren; der Wettschein hängt an der Partnerschnittstelle; mehr eigene Oberfläche als bei einem eingebetteten Wettschein.

### Option 2: Eingebetteter Wettschein des Partners und direkte Aufteilung bei jeder Zahlung

**Pros**: weniger eigene Arbeit; Aufteilung ohne monatliche Rechnung.
**Cons**: kein einheitliches Bild; Wettgebühren und Datenlizenz kommen nicht über Stripe und ließen sich so nicht aufteilen.

### Option 3: Wetten und Guthaben in BoxingGPT selbst

**Pros**: alles in einem System.
**Cons**: widerspricht der Trennung von Datenfirma und Wettfirma; sehr groß; der Projektinhaber will es als eigenes Projekt.

## Rationale

Option 1 hält die Trennung ein, die der Projektinhaber für die Firmen gewählt hat, und gibt der eigenen Wettfirma trotzdem eine nahtlose Oberfläche: Die Partnerschnittstelle kann direkt zum Solana System passen (Transaktion vom Partner gebaut, von der Wallet des Nutzers unterschrieben), und dieselbe Schnittstelle trägt später fremde Partner. Der Feed als Ausgangsspeicher in derselben Transaktion wie die Ursache ist der einfachste Weg zu lückenloser Reihenfolge; für wenige Partner reicht die API mit WebSocket. Stripe Checkout und Connect decken Zahlung, Steuer, Prüfung der Empfänger und Auszahlung ab; die monatliche Rechnung mit Rechenweg macht die variable Aufteilung nachvollziehbar und schließt Wettgebühren und Datenlizenz ein. Die Integritätsregeln sind bewusst einfach und erklärbar, solange es keine bekannten Fälle gibt.

## Evidence

**Stand am 04.11.2026** (Prüfung im Web, Einzelheiten in `docs/.agent-cache/research/geld-wetten-links.md`):
- Stripe: Express Konten gelten für neue Plattformen als veraltet, empfohlen sind Accounts v2 mit Controller Eigenschaften; getrennte Zahlungen und Überweisungen mit `transfer_group`; Erfüllung über den Webhook `checkout.session.completed`, nicht über die Erfolgsseite, wiederholbar; bei Erstattungen wird die Plattform belastet, ausgezahlte Beträge holt eine Rückübertragung zurück; Stripe Tax berechnet Umsatzsteuer automatisch; offizieller MCP Server unter `mcp.stripe.com`.
- Cloudflare Stream: signierte Adressen über `requireSignedURLs` und Signaturschlüssel, auch für Live Inputs (nur über die Suche bestätigt).
- Solana: offizieller Wallet Adapter von Anza; der Skill `solana-dev` empfiehlt `@solana/react` mit `@solana/kit-plugin-wallet`.
- Eine Seite der Stripe Dokumentation enthielt Text an KI Agenten; er wurde als Inhalt behandelt, nicht befolgt.

**Gegenprüfung durch ein zweites Modell** (04.11.2026, nur lesend): 25 Hinweise, alle übernommen, ohne neue Tabelle. Die wichtigsten:
- Routen passend zur Teamregel aus Spec 0009 (Kauf, Wiedergabe, Webhook, Auszahlungen), Webhook und Feed ohne Zustimmungsprüfung.
- Auszahlungen: Differenzzeilen aus kumulierten Sollbeträgen (auch negativ), feste Aufteilung mit Restcents an die Plattform, Sperre der Zeilen und Stripe Schlüssel gegen doppelte Zahlung, Nettobetrag aus der Stripe Buchung, Erstattung nur über den Webhook gebucht, verlorene Gebühr trägt die Plattform.
- Feed: `feed_seq` als letzte Anweisung vor dem Commit, feste Reihenfolge der Sperren, Sender überspringt keine Lücke, Stand in einer Transaktion, langsame Partner werden getrennt, Ticks vor dem Kampf aus der Prognose, nie aus Wiedergaben, Schlüsselformat und Drehen mit Übergang.
- Wettschein: Quote mit `seq` und Ablauf des Ticks, Partner lehnt nach einer Sperre ab, Transaktion vor der Unterschrift entschlüsselt und gegen erlaubte Programme, USDC und Einsatz geprüft, Partnerschnittstelle über eine Weiterleitung im Web.
- Integrität: Mindestmengen für Korpus und Minuten, keine Funde aus Runden ohne Daten, Neuprüfung nach Korrekturen.

## References

**Project sources**
- [Konzept](../../concept/boxinggpt-konzept.md), Abschnitte 2, 8.3, 12, 17
- [Spec 0002 Domäne und Datenmodell](../0002-domaene-datenmodell/index.md): Ergebnis, Vertrauensstufen, Prüfpfad
- [Spec 0007 Liveprognose](../0007-liveprognose/index.md): Ticks, Sperren, `valid_until`
- [Spec 0008 Livebetrieb](../0008-livebetrieb/index.md): Cloudflare Live Input
- [Spec 0009 Plattform](../0009-plattform/index.md): Konten, Ansprüche, öffentliche API
- TikTok Projekt: `packages/domain/src/solana`, `vault`, `pricing/cpmm.ts` (Vorarbeit für das Wettsystem)
- Installierte Skills: `stripe-best-practices`, `connect-recommend`, `connect-required-verification-information`, `solana-dev`

**Practices and standards**
- Ausgangsspeicher in derselben Transaktion (transactional outbox) für lückenlose Reihenfolge
- Wiederholbare Webhooks über eindeutige Kennungen
- Buchungen nur anhängen, Auszahlung erst nach Freigabe
- Wallet unterschreibt nur auf dem Gerät des Nutzers

**Links** (am 04.11.2026 im Web geprüft)
- [Stripe: getrennte Zahlungen und Überweisungen](https://docs.stripe.com/connect/separate-charges-and-transfers)
- [Stripe: Checkout](https://docs.stripe.com/payments/checkout)
- [Stripe: Bestellungen ausführen (Webhook)](https://docs.stripe.com/checkout/fulfillment)
- [Stripe: Rückerstattungen](https://docs.stripe.com/refunds)
- [Stripe Tax](https://docs.stripe.com/tax)
- [Stripe: MCP](https://docs.stripe.com/mcp)
- [Solana Wallet Adapter (Anza)](https://github.com/anza-xyz/wallet-adapter)
