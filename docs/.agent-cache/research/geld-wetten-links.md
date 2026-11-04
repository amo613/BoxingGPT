2026-11-04 - Stripe / Cloudflare Stream / Solana link verification

Note: docs.stripe.com served German-localized pages; titles below are the German page titles, facts are paraphrased from them.
Budget used: 10 of 10 page fetches, 3 of 5 web searches.

1. Stripe Connect Express accounts
   URL: https://docs.stripe.com/connect/express-accounts
   Title: "Verwendung von verbundenen Express-Konten"
   Opened: yes
   Fact: Page is marked legacy for new platforms; new platforms and accounts-v2 integrations should use the Accounts v2 API / controller properties (see https://docs.stripe.com/connect/migrate-to-controller-properties and https://docs.stripe.com/connect/accounts-v2).

2. Stripe Connect separate charges and transfers
   URL: https://docs.stripe.com/connect/separate-charges-and-transfers
   Title: "Separate Zahlungen und Überweisungen erstellen"
   Opened: yes (index page, plus the PaymentIntent variant at ?platform=web&integration=custom&ui=elements&api-integration=paymentintents)
   Fact: Charge on the platform account, then send transfers to several connected accounts later; transfer_group (e.g. ORDER100) on the PaymentIntent is matched to transfers created later.

3. Stripe Checkout, one-time payments (mode=payment)
   URL: https://docs.stripe.com/payments/checkout
   Title: "Bezahlseite erstellen"
   Opened: yes
   Fact: Checkout Sessions API builds the payment page for one-time and subscription payments; the Checkout Session is the API object for both.

4. Stripe checkout.session.completed fulfillment
   URL: https://docs.stripe.com/checkout/fulfillment
   Title: "Bestellungen ausführen" (Fulfill orders)
   Opened: yes (index page only; the variant pages were not fetched)
   Fact: Fulfill from the webhook handling checkout.session.completed, not from the success page; make the handler idempotent for repeated delivery.
   Event reference: https://docs.stripe.com/api/events/types (listed in search results, not opened).

5. Stripe refunds and transfer reversal
   URL: https://docs.stripe.com/refunds
   Title: "Zahlungen zurückerstatten und stornieren"
   Opened: yes
   Fact: Refunds are created via the Refunds API; for separate charges and transfers (and destination charges) the platform is debited, so the related transfers must be reversed to recover money from connected accounts.
   Detail: the transfer-reversal section is in https://docs.stripe.com/connect/separate-charges-and-transfers (German variant, grep of saved page: "Stornieren Sie die ... Übertragungen" under the refunds section).

6. Stripe Tax overview
   URL: https://docs.stripe.com/tax
   Title: "Stripe Tax"
   Opened: yes
   Fact: Automatically calculates sales tax, VAT and GST worldwide based on product tax code, customer location and business location.

7. Cloudflare Stream signed URLs / tokens for live inputs
   URL (not opened): https://developers.cloudflare.com/stream/viewing-videos/securing-your-stream/
   Title (from search result): "Secure your Stream · Cloudflare Stream docs"
   Opened: no. The URL https://developers.cloudflare.com/stream/security/signed-urls/ returned HTTP 404 and was not retried.
   Fact (search snippet only): requireSignedURLs makes a video private; signing keys (/stream/keys) are recommended for high-volume token generation, including Live WebRTC; a live input can carry its own requireSignedURLs that applies to its recordings. Verify before relying on it, since a second Cloudflare reference seems stricter about signing keys.

8. Solana Wallet Adapter (anza-xyz)
   URL: https://github.com/anza-xyz/wallet-adapter
   Title: "GitHub - anza-xyz/wallet-adapter: Modular TypeScript wallet adapters and components for Solana applications."
   Opened: yes
   Fact: Repo is the official modular wallet adapter library; its README links to PACKAGES.md for the package list.
   React guide (not opened, from search snippet): https://github.com/anza-xyz/wallet-adapter/blob/master/APP.md - ConnectionProvider + WalletProvider + WalletModalProvider; useWallet() and useConnection() hooks; packages @solana/wallet-adapter-react, -react-ui, -wallets, -base.

9. Stripe MCP server / agent toolkit
   URL: https://docs.stripe.com/mcp
   Title: "Model Context Protocol (MCP)"
   Opened: yes
   Fact: Official server is https://mcp.stripe.com (OAuth or agent API key); refund creation requires human confirmation in the Dashboard; the page says agent API keys are required from 2026-12 for non-OAuth access, and MCP cannot use OAuth on behalf of connected accounts.
   Agent toolkit: not checked separately.
